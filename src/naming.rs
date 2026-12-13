use crate::spec::Spec;
use crate::utils::strings;

const TITLE_LIMIT: usize = 31;

pub fn file_name(spec: &Spec, slug: &str) -> String {
    let parts: Vec<&str> = [spec.matchup.player.as_str()]
        .into_iter()
        .chain(spec.tags.iter().map(String::as_str))
        .chain([slug])
        .collect();
    format!("{}.gci", parts.join("-"))
}

pub fn slug_budget(spec: &Spec) -> usize {
    TITLE_LIMIT.saturating_sub(compose_title(spec, "").len())
}

pub fn title(spec: &Spec, slug: &str) -> Result<String, String> {
    let title = compose_title(spec, slug);
    let supported = title.chars().all(tm_replay::valid_filename_char);
    match (supported, title.len() <= TITLE_LIMIT) {
        (false, _) => Err(format!("title '{title}' has characters Training Mode cannot show")),
        (_, false) => Err(format!(
            "title '{title}' is {} characters, limit {TITLE_LIMIT}; shorten the slug or tags",
            title.len()
        )),
        _ => Ok(title),
    }
}

fn compose_title(spec: &Spec, slug: &str) -> String {
    let matchup = format!(
        "{}v{}",
        strings::acronym(&spec.matchup.player),
        strings::acronym(&spec.matchup.opponent)
    );
    let topics = spec
        .tags
        .iter()
        .filter(|tag| **tag != spec.matchup.opponent)
        .map(|tag| strings::abbreviated(tag));
    let words: Vec<String> = std::iter::once(matchup)
        .chain(topics)
        .chain([strings::spaced(slug)])
        .collect();
    words.join(" ")
}
