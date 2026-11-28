//! Steps of the report capability. Every name of a severity or level lives
//! here, never in the `.feature` files.

use cucumber::{given, then, when};
use report_writer::{FailOn, ReportGateway, Severity};

use super::world::ReportWorld;

fn severity_of(name: &str) -> Severity {
    match name {
        "error" => Severity::Error,
        "warning" => Severity::Warning,
        "hint" => Severity::Hint,
        other => panic!("no severity is known for {other:?}"),
    }
}

fn level_of(name: &str) -> FailOn {
    match name {
        "error" => FailOn::Error,
        "warning" => FailOn::Warning,
        "hint" => FailOn::Hint,
        "never" => FailOn::Never,
        other => panic!("no failure level is known for {other:?}"),
    }
}

// ---- Given ----

#[given(regex = r"^a finished check with one (error|warning|hint) and the failure level (error|warning|hint|never)$")]
fn one_finding_and_level(world: &mut ReportWorld, severity: String, level: String) {
    world.add_finding(severity_of(&severity));
    world.fail_on = level_of(&level);
}

// ---- When ----

#[when("the exit code is decided")]
fn exit_decided(world: &mut ReportWorld) {
    world.exit = Some(ReportGateway::exit(&world.findings, world.fail_on));
}

// ---- Then ----

#[then(regex = r"^the exit code is (\d+)$")]
fn exit_code_is(world: &mut ReportWorld, code: i32) {
    let exit = world.exit.expect("the exit code was decided");
    assert_eq!(exit.code(), code, "the exit was {exit:?}");
}
