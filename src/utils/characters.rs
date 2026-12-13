use slp_parser::Character;

const NAMES: [(&str, Character); 26] = [
    ("bowser", Character::Bowser),
    ("captain-falcon", Character::CaptainFalcon),
    ("donkey-kong", Character::DonkeyKong),
    ("dr-mario", Character::DrMario),
    ("falco", Character::Falco),
    ("fox", Character::Fox),
    ("ganondorf", Character::Ganondorf),
    ("ice-climbers", Character::Popo),
    ("jigglypuff", Character::Jigglypuff),
    ("kirby", Character::Kirby),
    ("link", Character::Link),
    ("luigi", Character::Luigi),
    ("mario", Character::Mario),
    ("marth", Character::Marth),
    ("mewtwo", Character::Mewtwo),
    ("mr-game-and-watch", Character::MrGameAndWatch),
    ("ness", Character::Ness),
    ("peach", Character::Peach),
    ("pichu", Character::Pichu),
    ("pikachu", Character::Pikachu),
    ("roy", Character::Roy),
    ("samus", Character::Samus),
    ("sheik", Character::Sheik),
    ("yoshi", Character::Yoshi),
    ("young-link", Character::YoungLink),
    ("zelda", Character::Zelda),
];

pub fn parse(name: &str) -> Result<Character, String> {
    NAMES
        .iter()
        .find(|(known, _)| *known == name)
        .map(|&(_, character)| character)
        .ok_or_else(|| {
            let known: Vec<&str> = NAMES.iter().map(|(known, _)| *known).collect();
            format!("unknown character '{name}', expected one of: {}", known.join(", "))
        })
}

pub fn jump_count(character: Character) -> u8 {
    match character {
        Character::Jigglypuff | Character::Kirby => 6,
        _ => 2,
    }
}
