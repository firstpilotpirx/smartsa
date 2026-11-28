use super::text_enum::text_enum;

text_enum! {
    /// What a rule example shows: a violation or clean code.
    Verdict { Violation => "violation", Ok => "ok" }
}

#[cfg(test)]
#[path = "verdict_test.rs"]
mod verdict_test;
