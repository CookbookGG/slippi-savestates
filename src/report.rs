use crate::job::Job;
use crate::utils::{slp, stage};
use slp_parser::Game;
use std::path::Path;

pub fn print(path: &Path, game: &Game, job: &Job, start: usize, warnings: &[String]) {
    let lead = job.interaction_frame - slp::replay_frame(start);
    println!(
        "{}: title '{}', human port {}, stage {:?}, starts at replay frame {}, interaction {}, lead {:.2}s, items on screen {}, {}",
        path.display(),
        job.title,
        job.seats.human + 1,
        game.info.stage,
        slp::replay_frame(start),
        job.interaction_frame,
        lead as f32 / 60.0,
        game.items_on_frame(start).len(),
        stage::describe_unreproduced(game, start),
    );
    warnings.iter().for_each(|warning| println!("  warning: {warning}"));
}
