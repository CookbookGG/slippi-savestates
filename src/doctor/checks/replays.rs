use crate::doctor::types::Check;
use crate::replays::ENV_VAR;
use crate::utils::files;
use std::path::{Path, PathBuf};

pub fn check(roots: &[PathBuf]) -> Vec<Check> {
    match roots {
        [] => vec![Check::warn(
            "replays",
            "folders",
            "no replay folders configured".into(),
            &format!("pass --replays <folders> or set {ENV_VAR} when a spec names replays by file name"),
        )],
        _ => roots.iter().map(|root| folder(root)).collect(),
    }
}

fn folder(root: &Path) -> Check {
    let name = root.display().to_string();
    match root.is_dir() {
        false => Check::fail(
            "replays",
            &name,
            "folder does not exist".into(),
            "create it, or correct the path in --replays, SLSS_REPLAYS or the spec's replay_dir",
        ),
        true => match files::walk(root).iter().filter(|path| files::is_replay(path)).count() {
            0 => Check::warn(
                "replays",
                &name,
                "no .slp files found".into(),
                "point at the folder that holds your Slippi replays",
            ),
            count => Check::pass("replays", &name, format!("{count} .slp files")),
        },
    }
}
