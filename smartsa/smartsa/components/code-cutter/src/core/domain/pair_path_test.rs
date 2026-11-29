use super::pair_candidates;
use crate::core::domain::language::Language;

fn built_in(path: &str) -> Vec<String> {
    let language = Language::from_path(path).expect("a code language");
    pair_candidates(path, language, None)
}

fn with_patterns(path: &str, patterns: &[&str]) -> Vec<String> {
    let language = Language::from_path(path).expect("a code language");
    let patterns: Vec<String> = patterns.iter().map(|p| (*p).to_owned()).collect();
    pair_candidates(path, language, Some(&patterns))
}

#[test]
fn the_pair_file_is_found_in_each_language() {
    let cases: [(&str, &[&str]); 7] = [
        ("shop/OrderTest.java", &["shop/Order.java"]),
        ("shop/OrderTests.java", &["shop/Order.java"]),
        ("shop/OrderIT.java", &["shop/Order.java"]),
        ("billing/invoice_test.go", &["billing/invoice.go"]),
        ("app/test_shop.py", &["app/shop.py", "src/app/shop.py"]),
        ("web/shop.test.ts", &["web/shop.ts", "web/shop.tsx"]),
        ("src/order_test.rs", &["src/order.rs"]),
    ];
    for (path, expected) in cases {
        assert_eq!(built_in(path), expected, "{path}");
    }
}

#[test]
fn a_java_test_under_the_test_sources_finds_the_main_sources() {
    assert_eq!(
        built_in("src/test/java/shop/OrderTest.java"),
        [
            "src/test/java/shop/Order.java",
            "src/main/java/shop/Order.java"
        ]
    );
}

#[test]
fn a_python_test_in_a_tests_folder_finds_its_parent_folder() {
    assert_eq!(
        built_in("app/tests/shop_test.py"),
        ["app/tests/shop.py", "app/shop.py", "src/app/shop.py"]
    );
    assert_eq!(
        built_in("tests/test_shop.py"),
        ["tests/shop.py", "shop.py", "src/shop.py"]
    );
}

#[test]
fn a_typescript_test_in_a_tests_folder_finds_its_parent_folder() {
    assert_eq!(
        built_in("web/__tests__/shop.spec.tsx"),
        [
            "web/__tests__/shop.ts",
            "web/__tests__/shop.tsx",
            "web/shop.ts",
            "web/shop.tsx"
        ]
    );
}

#[test]
fn a_rust_test_in_a_tests_module_pairs_with_its_own_file() {
    assert_eq!(built_in("src/order.rs"), ["src/order.rs"]);
}

#[test]
fn a_file_without_the_test_form_has_no_candidate() {
    for path in [
        "shop/Order.java",
        "billing/invoice.go",
        "app/shop.py",
        "web/shop.ts",
    ] {
        assert_eq!(built_in(path), Vec::<String>::new(), "{path}");
    }
}

#[test]
fn a_projects_own_layout() {
    assert_eq!(
        with_patterns("spec/invoice_test.go", &["{dir}/../impl/{stem}.{ext}"]),
        ["impl/invoice.go"]
    );
}

#[test]
fn pair_paths_fold_dots_and_doubled_slashes() {
    assert_eq!(
        with_patterns("a/b_test.go", &["{dir}//./x/{stem}.{ext}"]),
        ["a/x/b.go"]
    );
}

#[test]
fn a_pair_path_above_the_root_is_dropped() {
    assert_eq!(
        with_patterns(
            "invoice_test.go",
            &["{dir}/../{stem}.{ext}", "{dir}/{stem}.{ext}"]
        ),
        ["invoice.go"]
    );
}

#[test]
fn pair_paths_give_no_candidate_for_a_file_without_the_test_form() {
    assert_eq!(
        with_patterns("spec/invoice.go", &["{dir}/{stem}.{ext}"]),
        Vec::<String>::new()
    );
}
