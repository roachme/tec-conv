//! Loads the user's custom workflow (an ordered list of stage names) from a
//! config file, falling back to a built-in default if none is found.
//!
//! Config file format, one stage per line, in order (first stage is where
//! untriaged tasks start, last stage is "done"):
//!
//!     # ~/.config/tec/conv.cfg
//!     stage : blog
//!     stage : curr
//!     stage : review
//!     stage : done
//!
//! Lines starting with '#' or ';' are comments; a bare stage name (no
//! "stage :" prefix) is also accepted for brevity.

use std::env;
use std::fs;
use std::path::PathBuf;

const DEFAULT_STAGES: &[&str] = &["blog", "curr", "review", "done"];

pub struct Workflow {
    pub stages: Vec<String>,
    /// Path the stages were loaded from, or None for the built-in default.
    pub source: Option<PathBuf>,
}

impl Workflow {
    pub fn load() -> Workflow {
        if let Some(path) = Self::config_path() {
            match fs::read_to_string(&path) {
                Ok(text) => {
                    let stages = Self::parse(&text);
                    if !stages.is_empty() {
                        return Workflow {
                            stages,
                            source: Some(path),
                        };
                    }
                    eprintln!(
                        "conv: warning: '{}' has no stages, using built-in default",
                        path.display()
                    );
                }
                Err(e) => {
                    eprintln!(
                        "conv: warning: cannot read '{}': {}, using built-in default",
                        path.display(),
                        e
                    );
                }
            }
        }

        Workflow {
            stages: DEFAULT_STAGES.iter().map(|s| s.to_string()).collect(),
            source: None,
        }
    }

    fn parse(text: &str) -> Vec<String> {
        let mut stages = Vec::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                continue;
            }
            let value = match line.split_once(':') {
                Some((key, val)) if key.trim() == "stage" => val.trim(),
                Some(_) => continue,
                None => line,
            };
            if !value.is_empty() && !stages.iter().any(|s: &String| s == value) {
                stages.push(value.to_string());
            }
        }
        stages
    }

    /// Search order: $TEC_CONV_CONFIG (explicit override, need not exist yet
    /// for the warning above to fire), then $XDG_CONFIG_HOME/tec/conv.cfg or
    /// ~/.config/tec/conv.cfg, then ~/.tec/conv.cfg (mirroring tec's own
    /// tec.cfg search order in tec/cli/aux/config.c).
    fn config_path() -> Option<PathBuf> {
        if let Ok(p) = env::var("TEC_CONV_CONFIG") {
            return Some(PathBuf::from(p));
        }

        let home = env::var("HOME").ok()?;

        let xdg_base = env::var("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from(&home).join(".config"));
        let candidate = xdg_base.join("tec/conv.cfg");
        if candidate.is_file() {
            return Some(candidate);
        }

        let candidate = PathBuf::from(&home).join(".tec/conv.cfg");
        if candidate.is_file() {
            return Some(candidate);
        }

        None
    }

    pub fn index_of(&self, stage: &str) -> Option<usize> {
        self.stages.iter().position(|s| s == stage)
    }
}
