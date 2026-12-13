mod export;
mod inspect;
mod job;
mod naming;
mod report;
mod spec;
mod utils;
mod verify;

use std::path::Path;

const USAGE: &str = "usage: slippi-savestates generate <spec.json> <out dir> | inspect <gci>...";

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.split_first() {
        Some((command, [spec, out])) if command == "generate" => {
            generate_all(Path::new(spec), Path::new(out))
        }
        Some((command, files)) if command == "inspect" => {
            files.iter().try_for_each(|file| inspect::print_summary(Path::new(file)))
        }
        _ => Err(USAGE.into()),
    }
}

fn generate_all(spec_path: &Path, out: &Path) -> Result<(), String> {
    let spec = spec::load(spec_path)?;
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    spec.situations.iter().try_for_each(|situation| generate(&spec, situation, out))
}

fn generate(spec: &spec::Spec, situation: &spec::Situation, out: &Path) -> Result<(), String> {
    let game = utils::slp::read(&spec.replay_path(situation))?;
    let job = job::prepare(spec, situation, &game)?;
    let gci = export::build(&game, &job)?;
    let path = out.join(&job.file_name);
    std::fs::write(&path, &gci).map_err(|e| e.to_string())?;
    let start = verify::check(&path, &game, &job)?;
    report::print(&path, &game, &job, start);
    Ok(())
}
