use crate::doctor::types::Check;
use std::path::Path;

pub fn check(out: &Path) -> Vec<Check> {
    let name = out.display().to_string();
    vec![match nearest_existing(out) {
        None => Check::fail("output", &name, "no existing parent folder".into(), "choose an output folder inside an existing folder"),
        Some(existing) if is_writable(existing) => Check::pass("output", &name, writable_detail(out, existing)),
        Some(existing) => Check::fail(
            "output",
            &name,
            format!("{} is not writable", existing.display()),
            "choose another output folder or fix its permissions",
        ),
    }]
}

fn writable_detail(out: &Path, existing: &Path) -> String {
    match out == existing {
        true => "writable".into(),
        false => "does not exist yet, will be created".into(),
    }
}

fn nearest_existing(path: &Path) -> Option<&Path> {
    path.ancestors()
        .map(|candidate| if candidate.as_os_str().is_empty() { Path::new(".") } else { candidate })
        .find(|candidate| candidate.is_dir())
}

fn is_writable(dir: &Path) -> bool {
    let probe = dir.join(format!(".slss-doctor-{}", std::process::id()));
    std::fs::write(&probe, b"").and_then(|()| std::fs::remove_file(&probe)).is_ok()
}
