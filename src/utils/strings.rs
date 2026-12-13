pub fn acronym(hyphenated: &str) -> String {
    hyphenated.split('-').map(initial).collect()
}

pub fn abbreviated(hyphenated: &str) -> String {
    match hyphenated.contains('-') {
        true => acronym(hyphenated),
        false => hyphenated.into(),
    }
}

pub fn spaced(hyphenated: &str) -> String {
    hyphenated.replace('-', " ")
}

pub fn is_kebab_case(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

pub fn is_hex(text: &str, length: usize) -> bool {
    text.len() == length && text.chars().all(|c| c.is_ascii_hexdigit())
}

fn initial(word: &str) -> String {
    word.chars().take(1).flat_map(char::to_uppercase).collect()
}

pub fn kebab_case(text: &str) -> String {
    text.to_ascii_lowercase()
        .split(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit()))
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}
