use slp_parser::TimeFields;
use tm_replay::RecordingTime;

const FRAMES_PER_SECOND: i32 = 60;
const SECONDS_PER_DAY: u32 = 24 * 60 * 60;

pub fn at_frame(game_start: TimeFields, frame: i32) -> RecordingTime {
    let start_of_day = game_start.hour as u32 * 3600 + game_start.minute as u32 * 60 + game_start.second as u32;
    let seconds = (start_of_day + (frame / FRAMES_PER_SECOND) as u32) % SECONDS_PER_DAY;
    RecordingTime {
        year: game_start.year,
        month: game_start.month,
        day: game_start.day,
        hour: (seconds / 3600) as u8,
        minute: (seconds / 60 % 60) as u8,
        second: (seconds % 60) as u8,
    }
}
