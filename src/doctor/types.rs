use serde::Serialize;

#[derive(Serialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Pass,
    Warn,
    Fail,
}

#[derive(Serialize)]
pub struct Check {
    pub area: &'static str,
    pub name: String,
    pub status: Status,
    pub detail: String,
    pub fix: Option<String>,
}

#[derive(Serialize)]
pub struct Counts {
    pub pass: usize,
    pub warn: usize,
    pub fail: usize,
}

#[derive(Serialize)]
pub struct Report {
    pub ok: bool,
    pub counts: Counts,
    pub checks: Vec<Check>,
}

impl Check {
    pub fn pass(area: &'static str, name: &str, detail: String) -> Self {
        Self { area, name: name.into(), status: Status::Pass, detail, fix: None }
    }

    pub fn warn(area: &'static str, name: &str, detail: String, fix: &str) -> Self {
        Self { area, name: name.into(), status: Status::Warn, detail, fix: Some(fix.into()) }
    }

    pub fn fail(area: &'static str, name: &str, detail: String, fix: &str) -> Self {
        Self { area, name: name.into(), status: Status::Fail, detail, fix: Some(fix.into()) }
    }
}

impl Report {
    pub fn from_checks(checks: Vec<Check>) -> Self {
        let count = |status: Status| checks.iter().filter(|check| check.status == status).count();
        let counts = Counts { pass: count(Status::Pass), warn: count(Status::Warn), fail: count(Status::Fail) };
        Self { ok: counts.fail == 0, counts, checks }
    }
}
