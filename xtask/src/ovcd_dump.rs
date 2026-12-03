//! `cargo xtask ovcd-dump <file>`: prints an `.ovcd` file as text for reviews and diffs (WT-077).
//!
//! The text is stable: one field per line, `name [unit] = values`, arrays in rows of 16 values,
//! records indented under their list. Two dumps of different files diff line by line.

use std::fmt::Write as _;
use std::path::Path;

use rheo_sim::data::container::{FRONT_LEN, HASH_LEN};
use rheo_sim::data::kind::{Unit, Visit};
use rheo_sim::data::kinds::AnyKind;
use rheo_sim::hash::sha256;

/// Values per line of an array.
const ROW: usize = 16;

/// Prints `file` to stdout.
pub fn run(file: &Path) -> Result<(), String> {
    let bytes = std::fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let text = render(&bytes).map_err(|e| format!("{}: {e}", file.display()))?;
    print!("{text}");
    Ok(())
}

/// The text dump of a file's bytes.
pub fn render(bytes: &[u8]) -> Result<String, String> {
    let (parts, value) = AnyKind::read(bytes).map_err(|e| e.to_string())?;
    let mut p = Printer::default();
    let c = parts.container_version;
    let k = parts.kind_version;
    let _ = writeln!(p.out, "container_version = {}.{}", c.major, c.minor);
    let _ = writeln!(p.out, "kind = {}", value.kind().name());
    let _ = writeln!(p.out, "kind_version = {}.{}", k.major, k.minor);
    let _ = writeln!(p.out, "compression = {}", parts.compression.name());
    let _ = writeln!(p.out, "file_size = {} bytes", bytes.len());
    let _ = writeln!(
        p.out,
        "header_size = {} bytes, payload_size = {} bytes (stored), \
         front {FRONT_LEN} and hash {HASH_LEN}",
        parts.header.len(),
        parts.payload.len()
    );
    let _ = writeln!(p.out, "sha256 = {} (verified)", sha256::hex(&parts.hash));
    value.visit(&mut p);
    Ok(p.out)
}

/// Writes fields as indented text.
#[derive(Default)]
struct Printer {
    out: String,
    depth: usize,
    /// Per open list, the index of the next record.
    items: Vec<Option<usize>>,
}

impl Printer {
    fn indent(&self) -> String {
        "  ".repeat(self.depth)
    }
}

impl Visit for Printer {
    fn int(&mut self, name: &'static str, unit: Unit, value: i64) {
        let _ = writeln!(
            self.out,
            "{}{name} [{}] = {value}",
            self.indent(),
            unit.name()
        );
    }

    fn ints(&mut self, name: &'static str, unit: Unit, values: &mut dyn Iterator<Item = i64>) {
        let values: Vec<i64> = values.collect();
        let indent = self.indent();
        let _ = write!(
            self.out,
            "{indent}{name} [{}] ({}) =",
            unit.name(),
            values.len()
        );
        if values.len() <= ROW {
            for v in &values {
                let _ = write!(self.out, " {v}");
            }
            self.out.push('\n');
            return;
        }
        self.out.push('\n');
        for (i, row) in values.chunks(ROW).enumerate() {
            let _ = write!(self.out, "{indent}  {:>6}:", i * ROW);
            for v in row {
                let _ = write!(self.out, " {v}");
            }
            self.out.push('\n');
        }
    }

    fn bytes(&mut self, name: &'static str, value: &[u8]) {
        let _ = write!(self.out, "{}{name} = ", self.indent());
        for b in value {
            let _ = write!(self.out, "{b:02x}");
        }
        self.out.push('\n');
    }

    fn text(&mut self, name: &'static str, value: &str) {
        let _ = writeln!(self.out, "{}{name} = {value:?}", self.indent());
    }

    fn open(&mut self, name: &'static str) {
        let label = match self.items.last_mut() {
            Some(Some(next)) if name.is_empty() => {
                let label = format!("[{next}]");
                *next += 1;
                label
            }
            _ => name.to_owned(),
        };
        let _ = writeln!(self.out, "{}{label}:", self.indent());
        self.depth += 1;
        self.items.push(None);
    }

    fn open_list(&mut self, name: &'static str) {
        let _ = writeln!(self.out, "{}{name}:", self.indent());
        self.depth += 1;
        self.items.push(Some(0));
    }

    fn close(&mut self) {
        self.depth = self.depth.saturating_sub(1);
        self.items.pop();
    }
}

#[cfg(test)]
mod tests {
    use rheo_sim::data::compress::Compression;
    use rheo_sim::data::container;
    use rheo_sim::data::kinds::fcon::{Fcon, ForceCone};
    use rheo_sim::units::{Mm, Q16};

    use super::render;

    #[test]
    fn dumps_a_file_with_units_and_records() {
        let fcon = Fcon {
            cones: vec![ForceCone {
                id: 5,
                length: Mm(3000),
                strength: (0..20).map(|i| (Mm(i * 100), Q16::ONE)).collect(),
                ..ForceCone::default()
            }],
            ..Fcon::default()
        };
        let bytes = container::write(&fcon, Compression::Zstd).unwrap_or_default();
        let text = render(&bytes).unwrap_or_else(|e| e);
        for line in [
            "kind = FCON",
            "compression = zstd",
            "  date [count] = 20000101",
            "cones:",
            "  [0]:",
            "    length [mm] = 3000",
            "    axis [q14] (3) = 0 16384 0",
            "    strength_distance [mm] (20) =",
            "          16: 1600 1700 1800 1900",
        ] {
            assert!(
                text.lines().any(|l| l == line),
                "missing `{line}` in\n{text}"
            );
        }
        assert!(render(&bytes[..40]).is_err());
    }
}
