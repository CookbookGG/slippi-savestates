mod hitstun;
mod items;
mod stage;

use crate::job::Job;
use slp_parser::Game;

pub fn collect(game: &Game, job: &Job, start: usize) -> Vec<String> {
    [
        hitstun::check(game, job, start),
        stage::check(game).into_iter().collect(),
        items::check(game, job, start).into_iter().collect(),
    ]
    .concat()
}
