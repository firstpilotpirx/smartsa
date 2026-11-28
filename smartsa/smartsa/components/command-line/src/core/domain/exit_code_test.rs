use super::ExitCode;

#[test]
fn passed_is_zero() {
    assert_eq!(ExitCode::Passed.code(), 0);
}

#[test]
fn findings_is_one() {
    assert_eq!(ExitCode::Findings.code(), 1);
}

#[test]
fn failed_is_two() {
    assert_eq!(ExitCode::Failed.code(), 2);
}
