mod clips;
mod doctor;
mod export;
mod generate;
mod inspect;
mod job;
mod naming;
mod outputs;
mod replays;
mod report;
mod spec;
mod utils;
mod verify;
mod warn;

use std::path::Path;
use std::process::ExitCode;
use utils::cli::{self, Args};

const USAGE: &str = "usage: slippi-savestates generate | inspect <gci>... | doctor
  generate <spec.json> <out dir> [--replays <folders...>] [--force]
  generate <out dir> --from-clips <clips.json> --player <char> --opponent <char> --tags <a,b>
           [--player-code <code>] [--lead-frames <n>] [--replays <folders...>] [--force]
  doctor [--replays <folders...>] [--spec <spec.json>] [--out <dir>] [--json]";

const GENERATE_FLAGS: [&str; 8] = [
    "from-clips", "player", "opponent", "player-code", "tags", "lead-frames", "replays", "force",
];

fn main() -> ExitCode {
    let tokens: Vec<String> = std::env::args().skip(1).collect();
    match run(&tokens) {
        Ok(code) => code,
        Err(problem) => {
            eprintln!("{}", utils::errors::explain(&problem));
            ExitCode::FAILURE
        }
    }
}

fn run(tokens: &[String]) -> Result<ExitCode, String> {
    match tokens.split_first() {
        Some((command, rest)) if command == "generate" => {
            generate::run(cli::parse(rest)?.only(&GENERATE_FLAGS)?).map(|()| ExitCode::SUCCESS)
        }
        Some((command, files)) if command == "inspect" => files
            .iter()
            .try_for_each(|file| inspect::print_summary(Path::new(file)))
            .map(|()| ExitCode::SUCCESS),
        Some((command, rest)) if command == "doctor" => {
            Ok(doctor::run(&doctor_input(cli::parse(rest)?.only(&["replays", "spec", "out", "json"])?)))
        }
        _ => Err(USAGE.into()),
    }
}

fn doctor_input(args: Args) -> doctor::Input {
    doctor::Input {
        replay_flags: args.list("replays"),
        spec: args.value("spec").map(Into::into),
        out: args.value("out").unwrap_or("out").into(),
        json: args.switch("json"),
    }
}
