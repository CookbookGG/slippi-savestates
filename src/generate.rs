use crate::clips;
use crate::utils::cli::Args;
use crate::{export, job, outputs, replays, report, spec, utils, verify, warn};
use std::path::{Path, PathBuf};

const DEFAULT_LEAD_FRAMES: i32 = 90;

pub fn run(args: Args) -> Result<(), String> {
    let (spec, out) = match args.value("from-clips") {
        Some(clip_list) => (from_clips(&args, Path::new(clip_list))?, only_argument(&args)?),
        None => from_spec(&args)?,
    };
    generate_all(&spec, &out, &args.list("replays"), args.switch("force"))
}

fn from_spec(args: &Args) -> Result<(spec::Spec, PathBuf), String> {
    match args.positional.as_slice() {
        [spec_path, out] => Ok((spec::load(Path::new(spec_path))?, PathBuf::from(out))),
        _ => Err("usage: generate <spec.json> <out dir> | generate <out dir> --from-clips <clips.json> --player <char> --opponent <char> --tags <a,b>".into()),
    }
}

fn only_argument(args: &Args) -> Result<PathBuf, String> {
    match args.positional.as_slice() {
        [out] => Ok(PathBuf::from(out)),
        _ => Err("generate --from-clips takes exactly one output folder".into()),
    }
}

fn from_clips(args: &Args, clip_list: &Path) -> Result<spec::Spec, String> {
    let request = clips::Request {
        player: args.require("player")?.to_string(),
        opponent: args.require("opponent")?.to_string(),
        player_code: args.value("player-code").map(str::to_string),
        tags: args.require("tags")?.split(',').map(|tag| tag.trim().to_string()).collect(),
        lead_frames: lead_frames(args)?,
    };
    let imported = clips::load(clip_list, &request)?;
    announce(&imported, request.lead_frames);
    Ok(imported.spec)
}

fn lead_frames(args: &Args) -> Result<i32, String> {
    args.value("lead-frames").map_or(Ok(DEFAULT_LEAD_FRAMES), |text| {
        text.parse().map_err(|_| format!("--lead-frames '{text}' is not a whole number"))
    })
}

fn announce(imported: &clips::Imported, lead_frames: i32) {
    if imported.assumed_interactions > 0 {
        eprintln!(
            "warning: {} of {} clips have no interactionFrame; assumed start + {lead_frames} frames",
            imported.assumed_interactions,
            imported.spec.situations.len()
        );
    }
    if imported.truncated {
        eprintln!("warning: the clip list is truncated, more matches exist than it contains");
    }
}

fn generate_all(spec: &spec::Spec, out: &Path, replay_flags: &[String], force: bool) -> Result<(), String> {
    let outputs = outputs::plan(spec, out, force)?;
    let replay_paths = replays::resolve(spec, &replays::roots(replay_flags, Some(spec)))?;
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    spec.situations
        .iter()
        .zip(replay_paths.iter().zip(&outputs))
        .try_for_each(|(situation, (replay, output))| generate(spec, situation, replay, output))
}

fn generate(spec: &spec::Spec, situation: &spec::Situation, replay: &Path, output: &Path) -> Result<(), String> {
    let game = utils::slp::read(replay)?;
    let job = job::prepare(spec, situation, &game)?;
    let gci = export::build(&game, &job)?;
    std::fs::write(output, &gci).map_err(|e| format!("{}: {e}", output.display()))?;
    let start = verify::check(output, &game, &job)?;
    report::print(output, &game, &job, start, &warn::collect(&game, &job, start));
    Ok(())
}
