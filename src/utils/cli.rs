use std::collections::BTreeMap;

const SWITCHES: [&str; 2] = ["force", "json"];
const LISTS: [&str; 1] = ["replays"];

#[derive(Default)]
pub struct Args {
    pub positional: Vec<String>,
    flags: BTreeMap<String, Vec<String>>,
}

impl Args {
    pub fn value(&self, name: &str) -> Option<&str> {
        self.flags.get(name).and_then(|values| values.first()).map(String::as_str)
    }

    pub fn list(&self, name: &str) -> Vec<String> {
        self.flags.get(name).cloned().unwrap_or_default()
    }

    pub fn switch(&self, name: &str) -> bool {
        self.flags.contains_key(name)
    }

    pub fn require(&self, name: &str) -> Result<&str, String> {
        self.value(name).ok_or_else(|| format!("missing --{name}"))
    }

    pub fn only(self, allowed: &[&str]) -> Result<Self, String> {
        match self.flags.keys().find(|name| !allowed.contains(&name.as_str())) {
            Some(name) => Err(format!("unknown option --{name}")),
            None => Ok(self),
        }
    }

    fn with_positional(self, token: &str) -> Self {
        Self { positional: [self.positional, vec![token.to_string()]].concat(), ..self }
    }

    fn with_flag(self, name: &str, values: Vec<String>) -> Self {
        let flags = self.flags.into_iter().chain([(name.to_string(), values)]).collect();
        Self { flags, ..self }
    }
}

pub fn parse(tokens: &[String]) -> Result<Args, String> {
    parse_from(tokens, Args::default())
}

fn parse_from(tokens: &[String], args: Args) -> Result<Args, String> {
    match tokens.split_first() {
        None => Ok(args),
        Some((token, rest)) => match token.strip_prefix("--") {
            None => parse_from(rest, args.with_positional(token)),
            Some(name) if SWITCHES.contains(&name) => parse_from(rest, args.with_flag(name, vec![])),
            Some(name) if LISTS.contains(&name) => {
                let (values, remaining) = split_values(rest);
                parse_from(remaining, args.with_flag(name, values.to_vec()))
            }
            Some(name) => match rest.split_first() {
                Some((value, remaining)) if !value.starts_with("--") => {
                    parse_from(remaining, args.with_flag(name, vec![value.clone()]))
                }
                _ => Err(format!("--{name} needs a value")),
            },
        },
    }
}

fn split_values(tokens: &[String]) -> (&[String], &[String]) {
    tokens.split_at(tokens.iter().take_while(|token| !token.starts_with("--")).count())
}
