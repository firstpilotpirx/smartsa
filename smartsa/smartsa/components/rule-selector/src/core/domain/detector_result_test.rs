use super::DetectorResult;

#[test]
fn each_result_has_its_stats_name() {
    let names: Vec<&str> = [
        DetectorResult::Asked,
        DetectorResult::Message,
        DetectorResult::Paths,
        DetectorResult::Size,
        DetectorResult::NameRegex,
        DetectorResult::BodyRegex,
        DetectorResult::SkipIfRegex,
    ]
    .iter()
    .map(|result| result.as_str())
    .collect();
    assert_eq!(
        names,
        [
            "asked",
            "message",
            "paths",
            "size",
            "name_regex",
            "body_regex",
            "skip_if_regex"
        ]
    );
}
