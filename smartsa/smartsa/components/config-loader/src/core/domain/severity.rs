use super::text_enum::text_enum;

text_enum! {
    /// How serious a finding of a rule is.
    Severity { Error => "error", Warning => "warning", Hint => "hint" }
}

#[cfg(test)]
#[path = "severity_test.rs"]
mod severity_test;
