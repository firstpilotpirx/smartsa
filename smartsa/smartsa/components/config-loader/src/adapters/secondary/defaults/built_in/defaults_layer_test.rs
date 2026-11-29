use super::BUILT_IN_TEMPLATE;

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
