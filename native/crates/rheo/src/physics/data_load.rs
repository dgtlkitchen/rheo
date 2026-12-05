//! `.ovcd` files through `FileAccess` into integers: the `RheoData` class (spec §4, RQ-55).
//!
//! `RheoData` reads no setting. `rig` reads `rheo/data/folder` (default `res://rheo_data/`) and
//! hands the folder to whoever loads (RQ-36); GDScript passes it to every call. The result holds
//! integers, `PackedInt32Array` (fields stored in 32 bits or fewer), `PackedInt64Array` (fields
//! stored as `u32`, such as id lists, whatever their values), `PackedByteArray`, `String` (the
//! kind's four letters and the device name) and nested `Dictionary`/`Array` records, never a
//! float, a `Resource` or a `Node` (physics §6.1 rule 1), so simulation code can use it
//! as data constants.

use godot::builtin::{
    GString, PackedByteArray, PackedInt32Array, PackedInt64Array, VarArray, VarDictionary, Variant,
};
use godot::classes::FileAccess;
use godot::meta::ToGodot;
use godot::prelude::{GodotClass, godot_api, godot_error};
use rheo_sim::data::kind::{Unit, Visit};
use rheo_sim::data::kinds::AnyKind;
use rheo_sim::rules::step::Refused;

use super::RheoPhysics;

/// Loads `.ovcd` files. Create one with `RheoData.new()`.
///
/// ```gdscript
/// var data := RheoData.new()
/// var spot := data.load(folder, "spots/harbour/env.ovcd")
/// if spot.is_empty():
///     push_error(data.last_error())
/// ```
#[derive(GodotClass)]
#[class(init, base = RefCounted)]
pub struct RheoData {
    last_error: GString,
}

#[godot_api]
impl RheoData {
    /// Loads `file` from `folder` and returns its fields, or an empty `Dictionary` with
    /// [`last_error`](Self::last_error) set. `file` is relative to `folder` and may not leave it
    /// (`..`). Keys: `kind` (four letters), `kind_major`, `kind_minor`, `hash` (the SHA-256
    /// trailer, the file's content hash) and the kind's fields as `rheo_sim::data::kinds`
    /// documents them, with `provenance` as a nested record.
    #[func]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "#[func] parameters are values, never references"
    )]
    fn load(&mut self, folder: GString, file: GString) -> VarDictionary {
        match read_file(&folder.to_string(), &file.to_string()) {
            Ok((path, bytes)) => self.decode(&path, bytes.as_slice()),
            Err(message) => self.fail(&message),
        }
    }

    /// Decodes a file already in memory; `name` is used in errors only.
    #[func]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "#[func] parameters are values, never references"
    )]
    fn load_bytes(&mut self, bytes: PackedByteArray, name: GString) -> VarDictionary {
        self.decode(&name.to_string(), bytes.as_slice())
    }

    /// The error of the last failed call, naming the file and the field; empty after a success.
    #[func]
    fn last_error(&self) -> GString {
        self.last_error.clone()
    }
}

impl RheoData {
    fn decode(&mut self, path: &str, bytes: &[u8]) -> VarDictionary {
        match AnyKind::read(bytes) {
            Ok((parts, value)) => {
                self.last_error = GString::new();
                let mut b = Builder::default();
                b.set("kind", &value.kind().name().to_variant());
                b.set(
                    "kind_major",
                    &i64::from(parts.kind_version.major).to_variant(),
                );
                b.set(
                    "kind_minor",
                    &i64::from(parts.kind_version.minor).to_variant(),
                );
                b.set("hash", &PackedByteArray::from(&parts.hash[..]).to_variant());
                value.visit(&mut b);
                b.finish()
            }
            Err(e) => self.fail(&format!("{path}: {e}")),
        }
    }

    fn fail(&mut self, message: &str) -> VarDictionary {
        godot_error!("RheoData: {message}");
        self.last_error = GString::from(message);
        VarDictionary::new()
    }
}

/// Joins `folder` and `file` and reads the bytes. Refuses an empty folder, and a `file` with a
/// scheme, a leading `/`, a backslash (Godot reads `\` as `/`) or a `..` segment, so a caller
/// cannot read outside the data folder by accident.
pub(crate) fn read_file(folder: &str, file: &str) -> Result<(String, PackedByteArray), String> {
    if folder.is_empty() {
        return Err(format!("{file}: the data folder is empty"));
    }
    let outside = file.contains("://")
        || file.contains('\\')
        || file.starts_with('/')
        || file.split('/').any(|s| s == "..");
    if outside {
        return Err(format!("{file}: not a path inside the data folder"));
    }
    let sep = if folder.ends_with('/') { "" } else { "/" };
    let path = format!("{folder}{sep}{file}");
    if !FileAccess::file_exists(&path) {
        return Err(format!("{path}: no such file"));
    }
    let bytes = FileAccess::get_file_as_bytes(&path);
    if bytes.is_empty() {
        return Err(format!(
            "{path}: cannot read ({:?})",
            FileAccess::get_open_error()
        ));
    }
    Ok((path, bytes))
}

/// One open record or list.
enum Frame {
    Record(&'static str, VarDictionary),
    List(&'static str, VarArray),
}

/// Builds nested dictionaries from a kind's fields.
struct Builder {
    stack: Vec<Frame>,
}

impl Default for Builder {
    fn default() -> Self {
        Self {
            stack: vec![Frame::Record("", VarDictionary::new())],
        }
    }
}

impl Builder {
    /// Puts `value` into the innermost record under `name`, or appends it to the innermost list.
    fn set(&mut self, name: &'static str, value: &Variant) {
        match self.stack.last_mut() {
            Some(Frame::Record(_, d)) => d.set(&name.to_variant(), value),
            Some(Frame::List(_, a)) => a.push(value),
            None => {}
        }
    }

    /// The root record. Unclosed frames, which a correct kind never leaves, are folded in.
    fn finish(mut self) -> VarDictionary {
        while self.stack.len() > 1 {
            self.close();
        }
        match self.stack.pop() {
            Some(Frame::Record(_, d)) => d,
            _ => VarDictionary::new(),
        }
    }
}

impl Visit for Builder {
    fn int(&mut self, name: &'static str, _: Unit, value: i64) {
        self.set(name, &value.to_variant());
    }

    fn ints(&mut self, name: &'static str, _: Unit, values: &mut dyn Iterator<Item = i64>) {
        // Stored in 32 bits or fewer, so every value fits. A value that did not would be a bug in
        // a kind's visitor: it is reported and read as 0, so the field keeps its type.
        let values: Vec<i32> = values
            .map(|v| {
                i32::try_from(v).unwrap_or_else(|_| {
                    godot_error!("RheoData: {name}: {v} does not fit 32 bits");
                    0
                })
            })
            .collect();
        self.set(
            name,
            &PackedInt32Array::from(values.as_slice()).to_variant(),
        );
    }

    fn wide_ints(&mut self, name: &'static str, _: Unit, values: &mut dyn Iterator<Item = i64>) {
        let values: Vec<i64> = values.collect();
        self.set(
            name,
            &PackedInt64Array::from(values.as_slice()).to_variant(),
        );
    }

    fn bytes(&mut self, name: &'static str, value: &[u8]) {
        self.set(name, &PackedByteArray::from(value).to_variant());
    }

    fn text(&mut self, name: &'static str, value: &str) {
        self.set(name, &GString::from(value).to_variant());
    }

    fn open(&mut self, name: &'static str) {
        self.stack.push(Frame::Record(name, VarDictionary::new()));
    }

    fn open_list(&mut self, name: &'static str) {
        self.stack.push(Frame::List(name, VarArray::new()));
    }

    fn close(&mut self) {
        if self.stack.len() < 2 {
            return;
        }
        let (name, value) = match self.stack.pop() {
            Some(Frame::Record(n, d)) => (n, d.to_variant()),
            Some(Frame::List(n, a)) => (n, a.to_variant()),
            None => return,
        };
        self.set(name, &value);
    }
}

#[godot_api(secondary)]
impl RheoPhysics {
    /// Loads `file` from `folder` (as `RheoData.load`) and hands its kind to the rule that uses
    /// it (RQ-79). Returns whether a rule took it; otherwise `last_error()` says why. Until
    /// WT-085 to WT-088 land, every kind is refused with the task that will use it.
    #[func]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "#[func] parameters are values, never references"
    )]
    fn load_data(&mut self, folder: GString, file: GString) -> bool {
        self.last_error = GString::new();
        let file = file.to_string();
        let result = read_file(&folder.to_string(), &file).and_then(|(path, bytes)| {
            AnyKind::read(bytes.as_slice())
                .map(|(_, kind)| kind)
                .map_err(|e| format!("{path}: {e}"))
        });
        let message = match result {
            Ok(kind) => match self.world.load(&kind) {
                Ok(()) => return true,
                Err(Refused::NotBuilt(rule)) => format!(
                    "{file}: {} data is used by the {} rule, which {} builds",
                    kind.kind().name(),
                    rule.id(),
                    rule.task()
                ),
                Err(Refused::NotARuleKind) => format!(
                    "{file}: no physics rule uses {} data; load it with RheoData",
                    kind.kind().name()
                ),
            },
            Err(message) => {
                // A missing, unreadable or broken file is an error, not a refusal.
                self.fail(&message);
                return false;
            }
        };
        self.refuse(&message);
        false
    }
}
