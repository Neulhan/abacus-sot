// Shared error type. Every fallible report/command function returns `Out<T>`.
use crate::expr;

/// A failure carries the complete stderr text, already formatted (ends with '\n').
/// main prints it verbatim and exits with status 1.
pub enum Failure {
    Msg(String),
}

pub type Out<T> = Result<T, Failure>;

/// "Error: <m>\n"
pub fn fail_msg<T>(m: &str) -> Out<T> {
    Err(Failure::Msg(format!("Error: {}\n", m)))
}

/// Raw text (already contains "While ...:\n" context lines and "Error: ...\n").
pub fn fail_raw<T>(text: String) -> Out<T> {
    Err(Failure::Msg(text))
}

pub fn fail_expr<T>(e: expr::ExprError) -> Out<T> {
    Err(Failure::Msg(e.render() + "\n"))
}

/// Body not written yet. Use this instead of panic!/todo!/unimplemented!.
/// Prints "Error: 아직 안 됨: <what>" and exits 1.
pub fn not_yet<T>(what: &str) -> Out<T> {
    Err(Failure::Msg(format!("Error: 아직 안 됨: {}\n", what)))
}
