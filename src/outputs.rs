use crate::naming;
use crate::spec::Spec;
use std::path::{Path, PathBuf};

pub fn plan(spec: &Spec, out: &Path, force: bool) -> Result<Vec<PathBuf>, String> {
    let names: Vec<String> = spec
        .situations
        .iter()
        .map(|situation| naming::file_name(spec, &situation.slug))
        .collect();
    reject_duplicates(spec, &names)?;
    let paths: Vec<PathBuf> = names.iter().map(|name| out.join(name)).collect();
    reject_existing(&paths, force)?;
    Ok(paths)
}

fn reject_duplicates(spec: &Spec, names: &[String]) -> Result<(), String> {
    let clash = names.iter().enumerate().find_map(|(later, name)| {
        names[..later]
            .iter()
            .position(|earlier| earlier == name)
            .map(|earlier| (earlier, later))
    });
    match clash {
        Some((earlier, later)) => Err(format!(
            "situations '{}' and '{}' would both write {}; give them different slugs",
            spec.situations[earlier].slug, spec.situations[later].slug, names[later]
        )),
        None => Ok(()),
    }
}

fn reject_existing(paths: &[PathBuf], force: bool) -> Result<(), String> {
    let existing: Vec<String> = paths
        .iter()
        .filter(|path| path.exists())
        .map(|path| path.display().to_string())
        .collect();
    match (existing.is_empty(), force) {
        (false, false) => Err(format!(
            "{} output file(s) already exist, refusing to overwrite: {}; use --force to replace them",
            existing.len(),
            existing.join(", ")
        )),
        _ => Ok(()),
    }
}
