//! Steps of the report capability on the command line: a check run over
//! fake changed code whose fake model finds nothing.

use cucumber::{given, then, when};

use super::code_pieces::LONE_TEST;
use super::world::CliWorld;

#[given("a stub model server")]
fn stub_model_server(_world: &mut CliWorld) {
    // The slice's fake check stands in for the model server.
}

#[when("smartsa checks every file")]
fn check_every_file(world: &mut CliWorld) {
    world.run(&["--all"]);
}

#[then("the error output holds no note about the test")]
fn no_note_about_the_test(world: &mut CliWorld) {
    let (path, name, _) = LONE_TEST;
    let notes: Vec<&str> = world
        .stderr
        .lines()
        .filter(|line| line.starts_with("note:"))
        .filter(|line| line.contains(path) || line.contains(name))
        .collect();
    assert_eq!(notes, Vec::<&str>::new(), "{}", world.stderr);
    assert_eq!(world.code, Some(0), "stderr: {}", world.stderr);
}
