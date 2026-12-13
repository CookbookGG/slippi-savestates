use crate::utils::{characters, strings};
use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spec {
    pub matchup: Matchup,
    pub tags: Vec<String>,
    pub replay_dir: Option<PathBuf>,
    pub situations: Vec<Situation>,
    #[serde(skip)]
    pub base_dir: PathBuf,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Matchup {
    pub player: String,
    pub opponent: String,
    pub player_code: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Situation {
    pub slug: String,
    pub replay: PathBuf,
    pub preferred_start_frame: Option<i32>,
    pub interaction_frame: i32,
    pub end_frame: i32,
    pub player_port: Option<u8>,
    pub save_id: Option<String>,
}

impl Spec {
    pub fn replay_path(&self, situation: &Situation) -> PathBuf {
        self.replay_folder().join(&situation.replay)
    }

    pub fn replay_folder(&self) -> PathBuf {
        let replay_dir = self.replay_dir.as_deref().unwrap_or(Path::new(""));
        self.base_dir.join(replay_dir)
    }
}

pub fn load(path: &Path) -> Result<Spec, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let spec: Spec = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    validate(&spec)?;
    Ok(Spec {
        base_dir: path.parent().map(Path::to_path_buf).unwrap_or_default(),
        ..spec
    })
}

pub fn validate(spec: &Spec) -> Result<(), String> {
    characters::parse(&spec.matchup.player)?;
    characters::parse(&spec.matchup.opponent)?;
    let slugs: Vec<&String> = spec.situations.iter().map(|situation| &situation.slug).collect();
    validate_names(spec.tags.iter().chain(slugs.iter().copied()))?;
    let duplicate = slugs.iter().enumerate().find(|(i, slug)| slugs[..*i].contains(slug));
    match duplicate {
        Some((_, slug)) => Err(format!("duplicate slug '{slug}'")),
        None => spec.situations.iter().try_for_each(validate_save_id),
    }
}

fn validate_names<'a>(mut names: impl Iterator<Item = &'a String>) -> Result<(), String> {
    match names.find(|name| !strings::is_kebab_case(name)) {
        Some(name) => Err(format!("'{name}' must use only a-z, 0-9 and '-'")),
        None => Ok(()),
    }
}

fn validate_save_id(situation: &Situation) -> Result<(), String> {
    match &situation.save_id {
        Some(id) if !strings::is_hex(id, 8) => {
            Err(format!("{}: save_id must be 8 hex digits", situation.slug))
        }
        _ => Ok(()),
    }
}
