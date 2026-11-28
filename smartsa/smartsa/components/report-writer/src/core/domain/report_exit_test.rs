use super::ReportExit;

#[test]
fn passed_is_code_0_and_findings_is_code_1() {
    assert_eq!(ReportExit::Passed.code(), 0);
    assert_eq!(ReportExit::Findings.code(), 1);
}
