// format.cc: `--format` strings: "%-20(account) %(amount)\n" etc.
use crate::err::*;
use crate::expr::Scope;

/// A parsed format string. Parse once, render many times.
#[derive(Default, Debug, Clone)]
pub struct Format {
    pub text: String,
    // the owner of format.rs adds parsed elements here
}

impl Format {
    /// Parse `text`. Errors are the original's format errors ("Error: ..." text without prefix).
    pub fn parse(_text: &str) -> Out<Format> {
        not_yet("format::Format::parse")
    }

    /// Render once against `scope` (which answers the %(...) expressions).
    pub fn calc(&self, _scope: &dyn Scope) -> Out<String> {
        not_yet("format::Format::calc")
    }

    /// The text before the first %(…) (used by `--prepend-format` width logic).
    pub fn literal_prefix(&self) -> String {
        String::new()
    }
}
