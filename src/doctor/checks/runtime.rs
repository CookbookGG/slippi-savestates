use crate::doctor::types::Check;

pub fn check() -> Vec<Check> {
    vec![Check::pass(
        "runtime",
        "version",
        format!("slippi-savestates {}", env!("CARGO_PKG_VERSION")),
    )]
}
