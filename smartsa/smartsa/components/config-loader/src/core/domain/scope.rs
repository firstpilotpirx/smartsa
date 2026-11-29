use super::text_enum::text_enum;

text_enum! {
    /// Which piece of code the model gets for a rule.
    Scope {
        Method => "method",
        Class => "class",
        File => "file",
        Diff => "diff",
        Change => "change",
        ClassChange => "class_change",
        Package => "package",
    }
}

#[cfg(test)]
#[path = "scope_test.rs"]
mod scope_test;
