use crate::spec::{Situation, Spec};
use crate::utils::files;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const ENV_VAR: &str = "SLSS_REPLAYS";

enum Lookup {
    Found(PathBuf),
    Missing(String),
    Ambiguous(String, Vec<PathBuf>),
}

pub fn roots(from_flags: &[String], spec: Option<&Spec>) -> Vec<PathBuf> {
    let configured = match from_flags.is_empty() {
        true => from_environment(),
        false => from_flags.iter().map(PathBuf::from).collect(),
    };
    configured
        .into_iter()
        .chain(spec.filter(|spec| spec.replay_dir.is_some()).map(Spec::replay_folder))
        .fold(Vec::new(), |roots, root| match roots.contains(&root) {
            true => roots,
            false => [roots, vec![root]].concat(),
        })
}

pub fn resolve(spec: &Spec, roots: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
    let lookups = lookups(spec, roots);
    let missing = names_of(&lookups, |lookup| match lookup {
        Lookup::Missing(name) => Some(name.clone()),
        _ => None,
    });
    let ambiguous = names_of(&lookups, |lookup| match lookup {
        Lookup::Ambiguous(name, found) => Some(format!("{name} ({})", display_all(found))),
        _ => None,
    });
    match (missing.is_empty(), ambiguous.is_empty()) {
        (false, _) => Err(format!(
            "{} replay file(s) not found: {}; pass --replays <folders> or set {ENV_VAR}",
            missing.len(),
            missing.join(", ")
        )),
        (_, false) => Err(format!(
            "ambiguous replay name, give a path instead: {}",
            ambiguous.join(", ")
        )),
        _ => Ok(lookups
            .into_iter()
            .filter_map(|lookup| match lookup {
                Lookup::Found(path) => Some(path),
                _ => None,
            })
            .collect()),
    }
}

fn from_environment() -> Vec<PathBuf> {
    std::env::var_os(ENV_VAR)
        .map(|paths| std::env::split_paths(&paths).filter(|path| !path.as_os_str().is_empty()).collect())
        .unwrap_or_default()
}

fn lookups(spec: &Spec, roots: &[PathBuf]) -> Vec<Lookup> {
    let needs_index = spec
        .situations
        .iter()
        .any(|situation| is_bare_name(situation) && !spec.replay_path(situation).exists());
    let index = if needs_index { index(roots) } else { BTreeMap::new() };
    spec.situations.iter().map(|situation| lookup(spec, situation, &index)).collect()
}

fn lookup(spec: &Spec, situation: &Situation, index: &BTreeMap<String, Vec<PathBuf>>) -> Lookup {
    let direct = spec.replay_path(situation);
    let name = situation.replay.display().to_string();
    match (direct.exists(), is_bare_name(situation)) {
        (true, _) => Lookup::Found(direct),
        (false, false) => Lookup::Missing(name),
        (false, true) => match index.get(&name.to_lowercase()).map(Vec::as_slice) {
            Some([only]) => Lookup::Found(only.clone()),
            Some(several) => Lookup::Ambiguous(name, several.to_vec()),
            None => Lookup::Missing(name),
        },
    }
}

fn is_bare_name(situation: &Situation) -> bool {
    situation.replay.is_relative() && situation.replay.components().count() == 1
}

fn index(roots: &[PathBuf]) -> BTreeMap<String, Vec<PathBuf>> {
    let mut named: Vec<(String, PathBuf)> = roots
        .iter()
        .flat_map(|root| files::walk(root))
        .filter(|path| files::is_replay(path))
        .filter_map(|path| files::lowercase_name(&path).map(|name| (name, path)))
        .collect();
    named.sort();
    named.dedup();
    named
        .chunk_by(|left, right| left.0 == right.0)
        .map(|group| (group[0].0.clone(), group.iter().map(|(_, path)| path.clone()).collect()))
        .collect()
}

fn names_of(lookups: &[Lookup], pick: impl Fn(&Lookup) -> Option<String>) -> Vec<String> {
    lookups.iter().filter_map(pick).collect()
}

fn display_all(paths: &[PathBuf]) -> String {
    paths.iter().map(|path| display(path)).collect::<Vec<_>>().join(" | ")
}

fn display(path: &Path) -> String {
    path.display().to_string()
}
