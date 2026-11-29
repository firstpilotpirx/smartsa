use super::Language;

#[test]
fn each_extension_names_its_language() {
    let cases = [
        ("src/Shop.java", Language::Java),
        ("cmd/main.go", Language::Go),
        ("src/lib.rs", Language::Rust),
        ("app/shop.py", Language::Python),
        ("web/shop.ts", Language::TypeScript),
        ("web/shop.mts", Language::TypeScript),
        ("web/shop.cts", Language::TypeScript),
        ("web/View.tsx", Language::Tsx),
    ];
    for (path, language) in cases {
        assert_eq!(Language::from_path(path), Some(language), "{path}");
    }
}

#[test]
fn another_extension_names_no_language() {
    for path in [
        "src/Main.kt",
        "README.md",
        "Makefile",
        "web/shop.js",
        "src/java",
    ] {
        assert_eq!(Language::from_path(path), None, "{path}");
    }
}

#[test]
fn rust_joins_names_with_two_colons_and_the_rest_with_a_dot() {
    assert_eq!(Language::Rust.separator(), "::");
    for language in [
        Language::Java,
        Language::Go,
        Language::Python,
        Language::TypeScript,
        Language::Tsx,
    ] {
        assert_eq!(language.separator(), ".", "{language:?}");
    }
}

#[test]
fn each_language_has_its_settings_id() {
    let ids: Vec<&str> = [
        Language::Java,
        Language::Go,
        Language::Rust,
        Language::Python,
        Language::TypeScript,
        Language::Tsx,
    ]
    .into_iter()
    .map(Language::id)
    .collect();
    assert_eq!(
        ids,
        ["java", "go", "rust", "python", "typescript", "typescript"]
    );
}
