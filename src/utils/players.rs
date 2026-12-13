use slp_parser::{Character, Game};
use tm_replay::HumanPort;

const FULL_WIDTH_HASH: [u8; 2] = [0x81, 0x94];

pub struct Wanted<'a> {
    pub player: Character,
    pub opponent: Character,
    pub port: Option<u8>,
    pub code: Option<&'a str>,
}

#[derive(Clone, Copy)]
pub struct Seats {
    pub human: usize,
    pub cpu: usize,
    pub human_side: HumanPort,
}

pub fn seat(game: &Game, wanted: &Wanted) -> Result<Seats, String> {
    let (low, high) = game.info.low_high_ports().ok_or("replay is not a 1v1")?;
    let candidates: Vec<Seats> = [
        Seats { human: low, cpu: high, human_side: HumanPort::HumanLowPort },
        Seats { human: high, cpu: low, human_side: HumanPort::HumanHighPort },
    ]
    .into_iter()
    .filter(|seats| matches(game, seats, wanted))
    .collect();
    match candidates.as_slice() {
        [only] => Ok(*only),
        [] => Err(format!("no seating matches the spec; replay has {}", describe(game, [low, high]))),
        _ => Err(format!(
            "ambiguous human player, set player_port or player_code; replay has {}",
            describe(game, [low, high])
        )),
    }
}

fn matches(game: &Game, seats: &Seats, wanted: &Wanted) -> bool {
    character(game, seats.human) == Some(wanted.player)
        && character(game, seats.cpu) == Some(wanted.opponent)
        && wanted.port.is_none_or(|port| port as usize == seats.human + 1)
        && wanted.code.is_none_or(|code| code.eq_ignore_ascii_case(&connect_code(game, seats.human)))
}

fn character(game: &Game, port: usize) -> Option<Character> {
    game.info.starting_character_colours[port].map(|colour| colour.character())
}

fn connect_code(game: &Game, port: usize) -> String {
    let raw = &game.info.connect_codes[port];
    let text: Vec<u8> = raw.iter().copied().take_while(|&byte| byte != 0).collect();
    let ascii = text
        .windows(2)
        .position(|pair| pair == FULL_WIDTH_HASH)
        .map(|at| [&text[..at], b"#", &text[at + 2..]].concat())
        .unwrap_or(text);
    String::from_utf8_lossy(&ascii).into_owned()
}

fn describe(game: &Game, ports: [usize; 2]) -> String {
    ports
        .map(|port| {
            format!(
                "port {} {:?} '{}'",
                port + 1,
                character(game, port),
                connect_code(game, port)
            )
        })
        .join(", ")
}
