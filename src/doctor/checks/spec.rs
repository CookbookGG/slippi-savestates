use crate::doctor::types::Check;
use crate::naming;
use crate::replays;
use crate::spec::Spec;
use std::path::{Path, PathBuf};

const AREA: &str = "spec";

pub fn check(path: &Path, loaded: &Result<Spec, String>, roots: &[PathBuf]) -> Vec<Check> {
    let name = path.display().to_string();
    match loaded {
        Err(problem) => vec![Check::fail(
            AREA,
            &name,
            problem.clone(),
            "fix the spec; the README describes the format and examples/example.json is a template",
        )],
        Ok(spec) => vec![
            Check::pass(AREA, &name, format!("{} situations", spec.situations.len())),
            titles(spec),
            replay_files(spec, roots),
        ],
    }
}

fn titles(spec: &Spec) -> Check {
    let problem = spec
        .situations
        .iter()
        .find_map(|situation| naming::title(spec, &situation.slug).err());
    match problem {
        Some(problem) => Check::fail(AREA, "titles", problem, "shorten the slug or tags"),
        None => Check::pass(AREA, "titles", "every title fits Training Mode".into()),
    }
}

fn replay_files(spec: &Spec, roots: &[PathBuf]) -> Check {
    match replays::resolve(spec, roots) {
        Ok(found) => Check::pass(AREA, "replay files", format!("all {} found", found.len())),
        Err(problem) => Check::fail(
            AREA,
            "replay files",
            problem,
            "fix the file names, or add the folder with --replays or SLSS_REPLAYS",
        ),
    }
}
