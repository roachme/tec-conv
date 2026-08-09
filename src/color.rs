//! Minimal ANSI SGR colorizer, mirroring tec's own convention (see
//! tec/cli/aux/color.c): color only when stdout is a terminal, plain text
//! otherwise (redirected/piped output, or `NO_COLOR` set - see
//! https://no-color.org).

use std::env;
use std::io::{self, IsTerminal};

pub const BOLD_BLUE: &str = "1;34";
pub const BOLD_GREEN: &str = "1;32";

pub struct Palette {
    enabled: bool,
}

impl Palette {
    pub fn detect() -> Palette {
        Palette {
            enabled: io::stdout().is_terminal() && env::var_os("NO_COLOR").is_none(),
        }
    }

    pub fn paint(&self, code: &str, text: &str) -> String {
        if self.enabled {
            format!("\x1b[{}m{}\x1b[0m", code, text)
        } else {
            text.to_string()
        }
    }
}
