const HINTS: [(&str, &str); 5] = [
    ("No such file", "check the path, or run `slippi-savestates doctor`"),
    ("File does not exist", "check the replay path, or pass --replays <folder>"),
    ("no seating matches", "check player/opponent characters, player_port and player_code"),
    ("must lie within", "pick frames inside the replay"),
    ("already exist", "rerun with --force to overwrite, or choose another output folder"),
];

pub fn explain(problem: &str) -> String {
    match HINTS.iter().find(|(pattern, _)| problem.contains(pattern)) {
        Some((_, fix)) => format!("error: {problem}\n  fix: {fix}"),
        None => format!("error: {problem}"),
    }
}
