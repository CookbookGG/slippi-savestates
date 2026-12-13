use super::types::{Check, Report, Status};

pub fn text(report: &Report) -> String {
    let areas = unique_areas(&report.checks);
    let sections = areas.iter().flat_map(|area| {
        std::iter::once(area.to_string()).chain(
            report
                .checks
                .iter()
                .filter(|check| check.area == *area)
                .flat_map(lines_of),
        )
    });
    sections
        .chain([
            String::new(),
            format!(
                "{} ok, {} warnings, {} failed",
                report.counts.pass, report.counts.warn, report.counts.fail
            ),
        ])
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn json(report: &Report) -> String {
    serde_json::to_string_pretty(report).unwrap_or_default()
}

fn unique_areas(checks: &[Check]) -> Vec<&'static str> {
    checks.iter().fold(Vec::new(), |areas, check| {
        if areas.contains(&check.area) {
            areas
        } else {
            [areas, vec![check.area]].concat()
        }
    })
}

fn lines_of(check: &Check) -> Vec<String> {
    let headline = format!("  [{}] {}: {}", mark(check.status), check.name, check.detail);
    match (&check.fix, check.status) {
        (Some(fix), Status::Warn | Status::Fail) => vec![headline, format!("         fix: {fix}")],
        _ => vec![headline],
    }
}

fn mark(status: Status) -> &'static str {
    match status {
        Status::Pass => "ok  ",
        Status::Warn => "warn",
        Status::Fail => "FAIL",
    }
}
