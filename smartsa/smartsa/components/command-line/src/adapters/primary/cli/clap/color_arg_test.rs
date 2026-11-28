use clap::ValueEnum;
use config_loader::ColorChoice;

use super::ColorArg;

#[test]
fn each_value_maps_to_the_same_settings_value() {
    let cases = [
        (ColorArg::Auto, ColorChoice::Auto),
        (ColorArg::Always, ColorChoice::Always),
        (ColorArg::Never, ColorChoice::Never),
    ];
    for (arg, value) in cases {
        assert_eq!(arg.to_color_choice(), value, "{arg:?}");
    }
}

#[test]
fn the_option_values_are_the_settings_texts() {
    let names: Vec<String> = ColorArg::value_variants()
        .iter()
        .filter_map(ValueEnum::to_possible_value)
        .map(|value| value.get_name().to_owned())
        .collect();
    assert_eq!(names, ColorChoice::allowed());
}
