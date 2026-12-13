use crate::job::Job;
use crate::utils::slp;
use slp_parser::Game;
use std::collections::BTreeSet;

pub fn check(game: &Game, job: &Job, start: usize) -> Option<String> {
    let spawned = spawn_ids(game, start, last_index(game, job));
    (!spawned.is_empty()).then(|| {
        format!(
            "{} item(s) or projectiles appear between the start and end frame; items are not stored, so they will be missing",
            spawned.len()
        )
    })
}

fn last_index(game: &Game, job: &Job) -> usize {
    slp::frame_index(job.end_frame).min(game.item_idx.len().saturating_sub(2))
}

fn spawn_ids(game: &Game, start: usize, last: usize) -> BTreeSet<u32> {
    (start..=last)
        .flat_map(|index| game.items_on_frame(index))
        .map(|item| item.spawn_id)
        .collect()
}
