use super::ExcludePaths;

fn compile(globs: &[&str]) -> ExcludePaths {
    let globs: Vec<String> = globs.iter().map(|g| (*g).to_owned()).collect();
    ExcludePaths::compile(&globs).expect("the globs compile")
}

#[test]
fn a_double_star_glob_matches_a_folder_at_any_depth() {
    let paths = compile(&["**/generated/**"]);
    assert!(paths.matches("generated/model.go"));
    assert!(paths.matches("app/generated/model.go"));
    assert!(!paths.matches("app/model.go"));
}

#[test]
fn a_single_star_stays_in_one_folder() {
    let paths = compile(&["*.go"]);
    assert!(paths.matches("main.go"));
    assert!(!paths.matches("cmd/main.go"));
}

#[test]
fn no_globs_match_nothing() {
    assert!(!compile(&[]).matches("main.go"));
}

#[test]
fn a_bad_glob_names_its_key() {
    let globs = vec!["**/build/**".to_owned(), "src/[".to_owned()];
    let failure = ExcludePaths::compile(&globs).expect_err("the glob is bad");
    assert!(
        failure.text.contains("settings.exclude_paths[1]"),
        "{failure:?}"
    );
}
