use super::package_from_path;
use crate::core::domain::language::Language;

fn package(language: Language, path: &str) -> Option<String> {
    package_from_path(language, path)
}

#[test]
fn a_rust_package_is_the_module_path_below_src() {
    let cases = [
        ("src/billing/order.rs", "billing::order"),
        ("src/lib.rs", "crate"),
        ("src/main.rs", "crate"),
        ("src/billing/mod.rs", "billing"),
        ("crates/shop/src/billing/order.rs", "billing::order"),
        ("tools/gen.rs", "tools::gen"),
    ];
    for (path, expected) in cases {
        assert_eq!(
            package(Language::Rust, path).as_deref(),
            Some(expected),
            "{path}"
        );
    }
}

#[test]
fn a_python_package_is_the_module_below_a_leading_src() {
    let cases = [
        ("src/acme/billing/order.py", "acme.billing.order"),
        ("acme/billing/__init__.py", "acme.billing"),
        ("app/shop.py", "app.shop"),
    ];
    for (path, expected) in cases {
        assert_eq!(
            package(Language::Python, path).as_deref(),
            Some(expected),
            "{path}"
        );
    }
}

#[test]
fn a_typescript_package_is_the_path_without_its_extension() {
    assert_eq!(
        package(Language::TypeScript, "src/billing/order.ts").as_deref(),
        Some("src/billing/order")
    );
    assert_eq!(
        package(Language::Tsx, "web/View.tsx").as_deref(),
        Some("web/View")
    );
}

#[test]
fn java_and_go_take_their_package_from_the_text() {
    assert_eq!(package(Language::Java, "src/Order.java"), None);
    assert_eq!(package(Language::Go, "billing/order.go"), None);
}

#[test]
fn a_config_file_has_no_package() {
    assert_eq!(package(Language::Toml, "Cargo.toml").as_deref(), Some(""));
    assert_eq!(
        package(Language::Dockerfile, "deploy/Dockerfile").as_deref(),
        Some("")
    );
}
