use crate::utils::strings;

pub fn assign(labels: &[Option<&str>], budget: usize) -> Vec<String> {
    labels
        .iter()
        .enumerate()
        .fold(Vec::new(), |taken, (index, label)| {
            let slug = unique(&base(*label, index), &taken, budget);
            [taken, vec![slug]].concat()
        })
}

fn base(label: Option<&str>, index: usize) -> String {
    label
        .map(strings::kebab_case)
        .filter(|slug| !slug.is_empty())
        .unwrap_or_else(|| format!("clip-{}", index + 1))
}

fn unique(base: &str, taken: &[String], budget: usize) -> String {
    (1..)
        .map(|attempt| candidate(base, attempt, budget))
        .find(|slug| !taken.contains(slug))
        .expect("an unused suffix always exists")
}

fn candidate(base: &str, attempt: usize, budget: usize) -> String {
    let suffix = if attempt == 1 { String::new() } else { format!("-{attempt}") };
    let room = budget.saturating_sub(suffix.len()).max(1);
    let shortened: String = base.chars().take(room).collect();
    format!("{}{suffix}", shortened.trim_end_matches('-'))
}
