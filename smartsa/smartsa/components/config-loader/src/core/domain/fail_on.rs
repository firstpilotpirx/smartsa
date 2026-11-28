use super::text_enum::text_enum;

text_enum! {
    /// The lowest severity at which a run exits 1.
    FailOn { Error => "error", Warning => "warning", Hint => "hint", Never => "never" }
}

#[cfg(test)]
#[path = "fail_on_test.rs"]
mod fail_on_test;
