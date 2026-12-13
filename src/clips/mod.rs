mod slugs;

use crate::naming;
use crate::spec::{self, Matchup, Situation, Spec};
use crate::utils::characters;
use serde::Deserialize;
use std::path::{Path, PathBuf};

const SUPPORTED_VERSION: u64 = 2;

pub struct Request {
    pub player: String,
    pub opponent: String,
    pub player_code: Option<String>,
    pub tags: Vec<String>,
    pub lead_frames: i32,
}

pub struct Imported {
    pub spec: Spec,
    pub assumed_interactions: usize,
    pub truncated: bool,
}

#[derive(Deserialize)]
struct ClipList {
    #[serde(default)]
    truncated: bool,
    clips: Vec<Clip>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Clip {
    file: String,
    start_frame: i32,
    end_frame: i32,
    label: Option<String>,
    interaction_frame: Option<i32>,
}

pub fn load(path: &Path, request: &Request) -> Result<Imported, String> {
    let list = read(path)?;
    let spec = build_spec(path, request, &list)?;
    spec::validate(&spec)?;
    Ok(Imported {
        assumed_interactions: list.clips.iter().filter(|clip| clip.interaction_frame.is_none()).count(),
        truncated: list.truncated,
        spec,
    })
}

fn read(path: &Path) -> Result<ClipList, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let value: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    check_version(path, &value)?;
    serde_json::from_value(value).map_err(|e| format!("{}: {e}", path.display()))
}

fn check_version(path: &Path, value: &serde_json::Value) -> Result<(), String> {
    match value.get("version").and_then(serde_json::Value::as_u64) {
        Some(SUPPORTED_VERSION) => Ok(()),
        found => Err(format!(
            "{}: clip list version {} is not supported, only version {SUPPORTED_VERSION}; export it again with a current slpq",
            path.display(),
            found.map_or("missing".to_string(), |version| version.to_string())
        )),
    }
}

fn build_spec(path: &Path, request: &Request, list: &ClipList) -> Result<Spec, String> {
    characters::parse(&request.player)?;
    characters::parse(&request.opponent)?;
    let bare = Spec {
        matchup: Matchup {
            player: request.player.clone(),
            opponent: request.opponent.clone(),
            player_code: request.player_code.clone(),
        },
        tags: request.tags.clone(),
        replay_dir: None,
        situations: vec![],
        base_dir: path.parent().map(Path::to_path_buf).unwrap_or_default(),
    };
    let labels: Vec<Option<&str>> = list.clips.iter().map(|clip| clip.label.as_deref()).collect();
    let slugs = slugs::assign(&labels, naming::slug_budget(&bare));
    let situations = list
        .clips
        .iter()
        .zip(slugs)
        .map(|(clip, slug)| situation(clip, slug, request.lead_frames))
        .collect();
    Ok(Spec { situations, ..bare })
}

fn situation(clip: &Clip, slug: String, lead_frames: i32) -> Situation {
    Situation {
        slug,
        replay: PathBuf::from(&clip.file),
        preferred_start_frame: Some(clip.start_frame),
        interaction_frame: clip.interaction_frame.unwrap_or(clip.start_frame + lead_frames),
        end_frame: clip.end_frame,
        player_port: None,
        save_id: None,
    }
}
