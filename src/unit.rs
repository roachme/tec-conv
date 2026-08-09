//! Flat `key : val` file format shared by tec's `.tec/units`, `.tec/column`
//! and `.tec/toggles` files (see tec/lib/unit.c for the C original).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Default, Clone)]
pub struct Unit {
    pairs: Vec<(String, String)>,
}

impl Unit {
    pub fn new() -> Self {
        Unit { pairs: Vec::new() }
    }

    /// Loads a unit file, ignoring lines that aren't valid `key : val` pairs.
    /// A missing file yields an empty (not an error) unit, since most
    /// `.tec/column` files are optional.
    pub fn load(path: &Path) -> Unit {
        let mut unit = Unit::new();
        if let Ok(text) = fs::read_to_string(path) {
            for line in text.lines() {
                unit.parse_line(line);
            }
        }
        unit
    }

    fn parse_line(&mut self, line: &str) {
        if let Some((key, val)) = line.split_once(':') {
            let key = key.trim();
            let val = val.trim();
            if !key.is_empty() && !val.is_empty() {
                self.pairs.push((key.to_string(), val.to_string()));
            }
        }
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.pairs
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    pub fn set(&mut self, key: &str, val: &str) {
        if let Some(pair) = self.pairs.iter_mut().find(|(k, _)| k == key) {
            pair.1 = val.to_string();
        } else {
            self.pairs.push((key.to_string(), val.to_string()));
        }
    }

    /// Writes to a temp file and renames it over `path`, so the target is
    /// never left half-written (mirrors unit_save() in tec/lib/unit.c).
    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let mut out = String::new();
        for (k, v) in &self.pairs {
            out.push_str(k);
            out.push_str(" : ");
            out.push_str(v);
            out.push('\n');
        }

        let tmp: PathBuf = PathBuf::from(format!("{}.tmp", path.display()));
        fs::write(&tmp, out)?;
        fs::rename(&tmp, path)
    }
}
