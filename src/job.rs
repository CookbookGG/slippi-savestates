use crate::naming;
use crate::spec::{Situation, Spec};
use crate::utils::players::{self, Seats};
use crate::utils::{characters, hash, slp};
use slp_parser::{Character, Game};

pub const MIN_LEAD_FRAMES: i32 = 120;

pub struct Job {
    pub slug: String,
    pub file_name: String,
    pub title: String,
    pub save_id: String,
    pub player: Character,
    pub seats: Seats,
    pub start_frame: i32,
    pub interaction_frame: i32,
    pub end_frame: i32,
}

pub fn prepare(spec: &Spec, situation: &Situation, game: &Game) -> Result<Job, String> {
    let slug = &situation.slug;
    let player = characters::parse(&spec.matchup.player)?;
    let opponent = characters::parse(&spec.matchup.opponent)?;
    let wanted = players::Wanted {
        player,
        opponent,
        port: situation.player_port,
        code: spec.matchup.player_code.as_deref(),
    };
    let seats = players::seat(game, &wanted).map_err(|e| format!("{slug}: {e}"))?;
    let start_frame = start_frame(situation);
    validate_frames(game, &seats, situation, start_frame).map_err(|e| format!("{slug}: {e}"))?;
    Ok(Job {
        slug: slug.clone(),
        file_name: naming::file_name(spec, slug),
        title: naming::title(spec, slug)?,
        save_id: save_id(situation, start_frame),
        player,
        seats,
        start_frame,
        interaction_frame: situation.interaction_frame,
        end_frame: situation.end_frame,
    })
}

fn start_frame(situation: &Situation) -> i32 {
    let latest = situation.interaction_frame - MIN_LEAD_FRAMES;
    situation.preferred_start_frame.map_or(latest, |preferred| preferred.min(latest))
}

fn save_id(situation: &Situation, start_frame: i32) -> String {
    situation.save_id.clone().unwrap_or_else(|| {
        let identity = format!("{}/{}/{start_frame}", situation.replay.display(), situation.slug);
        format!("{:08x}", hash::fnv1a(identity.as_bytes()))
    })
}

fn validate_frames(game: &Game, seats: &Seats, situation: &Situation, start_frame: i32) -> Result<(), String> {
    let last_frame = slp::replay_frame(slp::frames(game, seats.cpu).len()) - 1;
    let ordered = situation.interaction_frame <= situation.end_frame && start_frame < situation.end_frame;
    let in_replay = start_frame >= slp::replay_frame(0) && situation.interaction_frame <= last_frame;
    match (ordered, in_replay) {
        (false, _) => Err("frames must satisfy start < interaction <= end".into()),
        (_, false) => Err(format!(
            "start {start_frame} and interaction {} must lie within the replay ({} to {last_frame})",
            situation.interaction_frame,
            slp::replay_frame(0),
        )),
        _ => Ok(()),
    }
}
