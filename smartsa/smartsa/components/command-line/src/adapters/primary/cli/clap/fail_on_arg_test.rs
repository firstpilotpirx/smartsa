use clap::ValueEnum;
use config_loader::FailOn;

use super::FailOnArg;

#[test]
fn each_value_maps_to_the_same_settings_value() {
    let cases = [
        (FailOnArg::Error, FailOn::Error),
        (FailOnArg::Warning, FailOn::Warning),
        (FailOnArg::Hint, FailOn::Hint),
        (FailOnArg::Never, FailOn::Never),
    ];
    for (arg, value) in cases {
        assert_eq!(arg.to_fail_on(), value, "{arg:?}");
    }
}

#[test]
fn the_option_values_are_the_settings_texts() {
    let names: Vec<String> = FailOnArg::value_variants()
        .iter()
        .filter_map(ValueEnum::to_possible_value)
        .map(|value| value.get_name().to_owned())
        .collect();
    assert_eq!(names, FailOn::allowed());
}
