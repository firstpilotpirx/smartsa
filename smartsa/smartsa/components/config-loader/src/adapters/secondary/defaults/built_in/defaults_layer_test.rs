use super::{BUILT_IN_CHANGE_TEMPLATE, BUILT_IN_PAIR_TEMPLATE, BUILT_IN_TEMPLATE};

#[test]
fn the_built_in_template_asks_for_the_reason_first() {
    assert!(
        BUILT_IN_TEMPLATE.contains(
            "\n{\"reason\": \"...\", \"violation\": true|false, \"line\": number, \"quote\": \"...\"}\n"
        ),
        "{BUILT_IN_TEMPLATE}"
    );
    assert!(
        BUILT_IN_TEMPLATE.contains(
            "- reason: write it first: one or two short sentences checking the code against the rule; then set violation from it.\n"
        ),
        "{BUILT_IN_TEMPLATE}"
    );
    assert!(
        BUILT_IN_TEMPLATE.contains("return {\"violation\": false}."),
        "{BUILT_IN_TEMPLATE}"
    );
}

const REASON_FIRST: &str = "- reason: write it first: one or two short sentences checking the code against the rule; then set violation from it.\n";

#[test]
fn the_built_in_change_template_asks_for_the_reason_first() {
    let template = BUILT_IN_CHANGE_TEMPLATE;
    assert!(
        template.contains(
            "\n{\"reason\": \"...\", \"violation\": true|false, \"line\": number, \"quote\": \"...\"}\n"
        ),
        "{template}"
    );
    assert!(template.contains(REASON_FIRST), "{template}");
    assert!(
        template.contains("return {\"violation\": false}."),
        "{template}"
    );
}

#[test]
fn the_built_in_pair_template_asks_for_the_reason_first() {
    let template = BUILT_IN_PAIR_TEMPLATE;
    assert!(
        template.contains(
            "\n{\"reason\": \"...\", \"violation\": true|false, \"piece\": 1|2, \"line\": number, \"quote\": \"...\"}\n"
        ),
        "{template}"
    );
    assert!(template.contains(REASON_FIRST), "{template}");
    assert!(
        template.contains("return {\"violation\": false}."),
        "{template}"
    );
}
