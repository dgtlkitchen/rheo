//! Integration tests of `.ovcd` loading through `FileAccess` and `RheoData` (WT-077, RQ-55).
//!
//! Each test writes a file with `rheo_sim`'s writer into `user://`, loads it through the
//! `RheoData` class by name, as GDScript would, and checks what comes back.

use godot::builtin::{GString, PackedByteArray, VarArray, VarDictionary, Variant, VariantType};
use godot::classes::file_access::ModeFlags;
use godot::classes::{ClassDb, DirAccess, FileAccess, RefCounted};
use godot::meta::ToGodot;
use godot::obj::{Gd, Singleton};
use godot::prelude::StringName;
use rheo_sim::data::compress::Compression;
use rheo_sim::data::container;
use rheo_sim::data::kinds::spot::Spot;
use rheo_sim::data::provenance::{Provenance, ymd};
use rheo_sim::units::{Mm, Q16, Tick, WorldMs};

use crate::runner::Test;

/// The tests of this file, by name.
pub const TESTS: [Test; 3] = [
    ("data_load_reads_integers_only", || {
        cleaned(data_load_reads_integers_only)
    }),
    ("data_load_names_file_and_field", || {
        cleaned(data_load_names_file_and_field)
    }),
    ("data_load_stays_in_its_folder", || {
        cleaned(data_load_stays_in_its_folder)
    }),
];

/// Runs `test`, then removes every file the tests wrote, whether it passed or not.
fn cleaned(test: fn() -> Result<(), String>) -> Result<(), String> {
    let result = test();
    for name in ["a.ovcd", "b.ovcd", "broken.ovcd"] {
        DirAccess::remove_absolute(&format!("{FOLDER}spots/{name}"));
    }
    DirAccess::remove_absolute(&format!("{FOLDER}spots"));
    DirAccess::remove_absolute(FOLDER);
    result
}

const FOLDER: &str = "user://rheo_itest_data/";

fn spot() -> Spot {
    Spot {
        provenance: Provenance {
            tool_version: [0, 1, 0],
            param_hash: [3; 32],
            date: ymd(2026, 12, 3),
            device: "itest".to_owned(),
        },
        spot_id: 42,
        time_of_day: WorldMs(3_600_000),
        water_levels: vec![(1, Mm(-250)), (2, Mm(100))],
        valves: vec![(4, Q16(32_768))],
        cycles: vec![(9, Tick(60))],
        burning_nodes: vec![3_000_000_000],
        ..Spot::default()
    }
}

/// Writes `bytes` to `FOLDER/name`.
fn put(name: &str, bytes: &[u8]) -> Result<(), String> {
    let dir = format!("{FOLDER}spots");
    DirAccess::make_dir_recursive_absolute(&dir);
    let path = format!("{dir}/{name}");
    let mut file = FileAccess::open(&path, ModeFlags::WRITE)
        .ok_or_else(|| format!("cannot write {path}: {:?}", FileAccess::get_open_error()))?;
    file.store_buffer(&PackedByteArray::from(bytes));
    file.close();
    Ok(())
}

fn rheo_data() -> Result<Gd<RefCounted>, String> {
    ClassDb::singleton()
        .instantiate(&StringName::from("RheoData"))
        .try_to::<Gd<RefCounted>>()
        .map_err(|e| format!("RheoData is not a RefCounted: {e}"))
}

fn load(data: &mut Gd<RefCounted>, file: &str) -> Result<VarDictionary, String> {
    data.call("load", &[FOLDER.to_variant(), file.to_variant()])
        .try_to::<VarDictionary>()
        .map_err(|e| format!("load did not return a Dictionary: {e}"))
}

fn last_error(data: &mut Gd<RefCounted>) -> String {
    data.call("last_error", &[])
        .try_to::<GString>()
        .map_or_else(|_| String::new(), |s| s.to_string())
}

fn get(d: &VarDictionary, key: &str) -> Result<Variant, String> {
    d.get(&key.to_variant())
        .ok_or_else(|| format!("no key `{key}`"))
}

/// Walks a value and fails on anything that is not an integer type, text or a container of them.
fn integers_only(v: &Variant, at: &str) -> Result<(), String> {
    match v.get_type() {
        VariantType::INT
        | VariantType::STRING
        | VariantType::PACKED_BYTE_ARRAY
        | VariantType::PACKED_INT32_ARRAY
        | VariantType::PACKED_INT64_ARRAY => Ok(()),
        VariantType::DICTIONARY => {
            let d = v.try_to::<VarDictionary>().map_err(|e| e.to_string())?;
            d.iter_shared()
                .try_for_each(|(k, v)| integers_only(&v, &format!("{at}.{k}")))
        }
        VariantType::ARRAY => {
            let a = v.try_to::<VarArray>().map_err(|e| e.to_string())?;
            a.iter_shared()
                .enumerate()
                .try_for_each(|(i, v)| integers_only(&v, &format!("{at}[{i}]")))
        }
        other => Err(format!("{at} is a {other:?}")),
    }
}

/// A SPOT file, uncompressed and zstd, loads into integers only, with the documented keys.
fn data_load_reads_integers_only() -> Result<(), String> {
    let spot = spot();
    for (name, compression) in [("a.ovcd", Compression::None), ("b.ovcd", Compression::Zstd)] {
        put(
            name,
            &container::write(&spot, compression).map_err(|e| e.to_string())?,
        )?;
    }
    let mut data = rheo_data()?;
    let a = load(&mut data, "spots/a.ovcd")?;
    let b = load(&mut data, "spots/b.ovcd")?;
    if a.is_empty() || b.is_empty() {
        return Err(format!("load failed: {}", last_error(&mut data)));
    }
    integers_only(&a.to_variant(), "a")?;
    let kind = get(&a, "kind")?
        .try_to::<GString>()
        .map_err(|e| e.to_string())?;
    let id = get(&a, "spot_id")?
        .try_to::<i64>()
        .map_err(|e| e.to_string())?;
    let hash = get(&a, "hash")?
        .try_to::<PackedByteArray>()
        .map_err(|e| e.to_string())?;
    let levels = get(&a, "water_levels")?.to_string();
    // Id lists are stored as u32, so they always come back as 64-bit integers (here one id,
    // 3 000 000 000, would not even fit 32 bits).
    let nodes_type = get(&a, "burning_nodes")?.get_type();
    if kind != "SPOT" || id != 42 || hash.len() != 32 || levels != "[-250, 100]" {
        return Err(format!(
            "unexpected fields: {kind} {id} {} {levels}",
            hash.len()
        ));
    }
    let levels_type = get(&a, "water_levels")?.get_type();
    if levels_type != VariantType::PACKED_INT32_ARRAY {
        return Err(format!("water_levels is a {levels_type:?}"));
    }
    // A folder without its trailing slash joins the same way.
    let same = data
        .call(
            "load",
            &[
                FOLDER.trim_end_matches('/').to_variant(),
                "spots/a.ovcd".to_variant(),
            ],
        )
        .try_to::<VarDictionary>()
        .map_err(|e| e.to_string())?;
    if same != a {
        return Err(format!("folder without `/`: {}", last_error(&mut data)));
    }
    if nodes_type != VariantType::PACKED_INT64_ARRAY {
        return Err(format!("burning_nodes is a {nodes_type:?}"));
    }
    // zstd reads back the same fields; only the content hash differs.
    a.iter_shared().try_for_each(|(k, v)| {
        let other = b.get(&k).unwrap_or_default();
        if k.to_string() == "hash" || other == v {
            Ok(())
        } else {
            Err(format!("zstd file differs at `{k}`"))
        }
    })
}

/// A flipped bit fails with an error that names the file and the field.
fn data_load_names_file_and_field() -> Result<(), String> {
    let mut bytes = container::write(&spot(), Compression::None).map_err(|e| e.to_string())?;
    if let Some(b) = bytes.get_mut(40) {
        *b ^= 1;
    }
    put("broken.ovcd", &bytes)?;
    let mut data = rheo_data()?;
    let d = load(&mut data, "spots/broken.ovcd")?;
    let error = last_error(&mut data);
    let wanted = "user://rheo_itest_data/spots/broken.ovcd: hash: SHA-256 mismatch";
    if d.is_empty() && error == wanted {
        Ok(())
    } else {
        Err(format!("got {} keys and error `{error}`", d.len()))
    }
}

/// `..` and absolute paths are refused.
fn data_load_stays_in_its_folder() -> Result<(), String> {
    // `spots/a.ovcd` exists, so a refusal can only come from the guard, never from a missing
    // file; each case must fail with the guard's own message.
    put(
        "a.ovcd",
        &container::write(&spot(), Compression::None).map_err(|e| e.to_string())?,
    )?;
    let mut data = rheo_data()?;
    let outside = "not a path inside the data folder";
    for file in [
        "../x.ovcd",
        "res://project.godot",
        "/etc/hosts",
        "..\\..\\x.ovcd",
        "spots\\a.ovcd",
    ] {
        let d = load(&mut data, file)?;
        let error = last_error(&mut data);
        if !d.is_empty() || error != format!("{file}: {outside}") {
            return Err(format!("{file}: got {} keys and error `{error}`", d.len()));
        }
    }
    if load(&mut data, "spots/a.ovcd")?.is_empty() {
        return Err(format!(
            "spots/a.ovcd did not load: {}",
            last_error(&mut data)
        ));
    }
    let empty_folder = data
        .call("load", &["".to_variant(), "spots/a.ovcd".to_variant()])
        .try_to::<VarDictionary>()
        .map_err(|e| e.to_string())?;
    let error = last_error(&mut data);
    if !empty_folder.is_empty() || error != "spots/a.ovcd: the data folder is empty" {
        return Err(format!("an empty folder gave error `{error}`"));
    }
    Ok(())
}
