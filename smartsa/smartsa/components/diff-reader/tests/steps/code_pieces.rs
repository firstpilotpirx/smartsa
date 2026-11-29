//! Steps of the code-pieces capability for the diff reader. Every name of a
//! path, key or field lives here, never in the `.feature` files.

use cucumber::{given, then, when};

use diff_reader::DiffModeSpec;

use super::world::DiffWorld;

/// The file of the other changed method.
const OTHER: &str = "src/app/service.go";
/// The deleted Java file.
const DELETED: &str = "src/app/Gone.java";

// ---- Given: the repository and its last commit ----

#[given(expr = "a git repository whose settings exclude the folder {word}")]
fn settings_exclude(world: &mut DiffWorld, folder: String) {
    world.exclude_folder(&folder);
}

#[given(
    expr = "a commit that changes a method in a file under {word} and a method in another file"
)]
fn changes_excluded_and_other(world: &mut DiffWorld, folder: String) {
    let excluded = format!("src/{folder}/model.go");
    world.change(&excluded);
    world.dropped = Some(excluded);
    world.change(OTHER);
    world.other = Some(OTHER.to_owned());
}

#[given("a git repository whose last commit deletes a Java file")]
fn deletes_java_file(world: &mut DiffWorld) {
    world.delete(DELETED);
    world.dropped = Some(DELETED.to_owned());
}

#[given("the same commit changes a method in another file")]
fn also_changes_other(world: &mut DiffWorld) {
    world.change(OTHER);
    world.other = Some(OTHER.to_owned());
}

#[given(expr = "an untracked Go file under {word} and an untracked Go file outside it")]
fn untracked_excluded_and_other(world: &mut DiffWorld, folder: String) {
    let excluded = format!("src/{folder}/model.go");
    world.untracked(&excluded);
    world.dropped = Some(excluded);
    world.untracked(OTHER);
    world.other = Some(OTHER.to_owned());
}

// ---- When: the dry run ----

#[when("the user asks for a dry run of the last commit")]
fn dry_run_last_commit(world: &mut DiffWorld) {
    world.read(DiffModeSpec::LastCommit);
}

#[when("the user asks for a dry run of the uncommitted changes")]
fn dry_run_uncommitted(world: &mut DiffWorld) {
    world.read(DiffModeSpec::Uncommitted);
}

// ---- Then: what the output lists ----

#[then("the output lists only the method in the other file")]
fn lists_only_other(world: &mut DiffWorld) {
    let other = world.other.clone().expect("another file was changed");
    assert_eq!(world.listed(), [other]);
}

#[then("the output lists the method in the other file")]
fn lists_other(world: &mut DiffWorld) {
    let other = world.other.clone().expect("another file was changed");
    assert!(world.listed().contains(&other), "{:?}", world.listed());
}

#[then(expr = "the output lists only the function of the file outside {word}")]
fn lists_only_outside(world: &mut DiffWorld, folder: String) {
    let other = world.other.clone().expect("another file is untracked");
    assert!(
        !other.contains(&format!("/{folder}/")),
        "{other} is outside {folder}"
    );
    assert_eq!(world.listed(), [other]);
}

#[then("the output lists no piece of that file")]
fn lists_nothing_of_dropped(world: &mut DiffWorld) {
    let dropped = world.dropped.clone().expect("a file to drop");
    assert!(!world.listed().contains(&dropped), "{:?}", world.listed());
}
