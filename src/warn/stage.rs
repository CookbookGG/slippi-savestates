use slp_parser::{Game, Stage};

pub fn check(game: &Game) -> Option<String> {
    hazard(game.info.stage).map(|reason| format!("stage {:?}: {reason}", game.info.stage))
}

fn hazard(stage: Stage) -> Option<&'static str> {
    match stage {
        Stage::FountainOfDreams => Some("platform heights are not stored in the savestate"),
        Stage::PokemonStadium => Some("the transformation is not stored in the savestate"),
        Stage::PrincessPeachsCastle
        | Stage::KongoJungle
        | Stage::Brinstar
        | Stage::Corneria
        | Stage::Onett
        | Stage::MuteCity
        | Stage::RainbowCruise
        | Stage::JungleJapes
        | Stage::GreatBay
        | Stage::BrinstarDepths
        | Stage::GreenGreens
        | Stage::Fourside
        | Stage::Venom
        | Stage::PokeFloats
        | Stage::BigBlue
        | Stage::IcicleMountain
        | Stage::FlatZone
        | Stage::KongoJungleN64 => Some("moving platforms or hazards are not stored in the savestate"),
        _ => None,
    }
}
