use super::text_enum::text_enum;

text_enum! {
    /// When the output is coloured.
    ColorChoice { Auto => "auto", Always => "always", Never => "never" }
}

#[cfg(test)]
#[path = "color_choice_test.rs"]
mod color_choice_test;
