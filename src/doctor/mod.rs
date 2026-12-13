mod checks;
mod render;
mod types;

use crate::replays;
use crate::spec::{self, Spec};
use std::path::PathBuf;
use std::process::ExitCode;
use types::Report;

pub struct Input {
    pub replay_flags: Vec<String>,
    pub spec: Option<PathBuf>,
    pub out: PathBuf,
    pub json: bool,
}

pub fn run(input: &Input) -> ExitCode {
    let loaded = input.spec.as_deref().map(spec::load);
    let spec = loaded.as_ref().and_then(|result| result.as_ref().ok());
    let roots = replays::roots(&input.replay_flags, spec);
    let report = Report::from_checks(
        [
            checks::runtime::check(),
            checks::replays::check(&roots),
            checks::output::check(&input.out),
            spec_checks(input, loaded.as_ref(), &roots),
        ]
        .into_iter()
        .flatten()
        .collect(),
    );
    println!("{}", if input.json { render::json(&report) } else { render::text(&report) });
    if report.ok { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

fn spec_checks(input: &Input, loaded: Option<&Result<Spec, String>>, roots: &[PathBuf]) -> Vec<types::Check> {
    match (&input.spec, loaded) {
        (Some(path), Some(result)) => checks::spec::check(path, result, roots),
        _ => vec![],
    }
}
