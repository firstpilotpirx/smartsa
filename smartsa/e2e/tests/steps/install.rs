//! Steps of the install scenarios: the system under test is the repository's
//! `install.sh`, run as a child process against a stub release server.

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use cucumber::{given, then, when};

use super::stub_releases::StubReleases;
use super::world::{E2eWorld, RunOutput};

/// The archive name every release carries.
pub const ASSET: &str = "smartsa-aarch64-apple-darwin.tar.gz";
const SYSTEM_PATH: &str = "/usr/bin:/bin:/usr/sbin:/sbin";

/// What an install scenario sets up before it runs the script.
#[derive(Debug, Default)]
pub struct InstallState {
    /// The stub release server, started by the first release a scenario adds.
    pub server: Option<StubReleases>,
    /// The (`uname -s`, `uname -m`) the fake `uname` reports; macOS arm64 when unset.
    pub platform: Option<(String, String)>,
    /// Variables the scenario adds to the script's environment.
    pub env: BTreeMap<String, String>,
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn home(world: &E2eWorld) -> PathBuf {
    world.path().join("home")
}

/// The default install folder: the local bin folder in the scenario's home.
pub fn default_dir(world: &E2eWorld) -> PathBuf {
    home(world).join(".local/bin")
}

fn server(world: &mut E2eWorld) -> &StubReleases {
    world.install.server.get_or_insert_with(StubReleases::start)
}

fn write_executable(path: &Path, text: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("folder for the executable");
    }
    fs::write(path, text).expect("write the executable");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("make it executable");
}

fn checked(command: &mut Command, what: &str) -> Vec<u8> {
    let output = command.output().unwrap_or_else(|e| panic!("run {what}: {e}"));
    assert!(
        output.status.success(),
        "{what} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    output.stdout
}

/// Builds the archive of a fake `bin/smartsa` that prints `smartsa <version>`
/// and returns (archive bytes, checksum file text), as `kit release` packs them.
pub fn build_release(world: &E2eWorld, version: &str) -> (Vec<u8>, String) {
    let dir = world.path().join("releases").join(version);
    write_executable(
        &dir.join("bin/smartsa"),
        &format!("#!/bin/sh\necho \"smartsa {version}\"\n"),
    );
    let archive = dir.join(ASSET);
    checked(
        Command::new("tar")
            .arg("-czf")
            .arg(&archive)
            .arg("-C")
            .arg(&dir)
            .arg("bin/smartsa"),
        "tar",
    );
    let sum_out = checked(
        Command::new("shasum").arg("-a").arg("256").arg(&archive),
        "shasum",
    );
    let sum_text = String::from_utf8_lossy(&sum_out);
    let sum = sum_text
        .split_whitespace()
        .next()
        .expect("shasum prints a sum");
    let bytes = fs::read(&archive).expect("read the archive");
    (bytes, format!("{sum}  {ASSET}\n"))
}

/// Adds release `version` (tag `v<version>`) with its archive and checksum.
pub fn publish(world: &mut E2eWorld, version: &str) {
    let (archive, sum) = build_release(world, version);
    let tag = format!("v{version}");
    let server = server(world);
    server.add_asset(&tag, ASSET, archive);
    server.add_asset(&tag, &format!("{ASSET}.sha256"), sum.into_bytes());
}

/// Runs `sh install.sh <args>` in the scenario folder with a fresh home,
/// a fake `uname` first on `PATH` and the stub's URL.
pub fn run_install(world: &mut E2eWorld, args: &[&str]) {
    let url = server(world).url();
    let fakebin = world.path().join("fakebin");
    let (os, cpu) = world
        .install
        .platform
        .clone()
        .unwrap_or_else(|| ("Darwin".to_owned(), "arm64".to_owned()));
    write_executable(
        &fakebin.join("uname"),
        &format!("#!/bin/sh\ncase \"$1\" in\n  -m) echo {cpu} ;;\n  *) echo {os} ;;\nesac\n"),
    );
    let home = home(world);
    fs::create_dir_all(&home).expect("the scenario's home");
    let output = Command::new("/bin/sh")
        .arg(repo_root().join("install.sh"))
        .args(args)
        .current_dir(world.path())
        .env_clear()
        .env("HOME", &home)
        .env("PATH", format!("{}:{SYSTEM_PATH}", fakebin.display()))
        .env("SMARTSA_RELEASES_URL", url)
        .envs(&world.install.env)
        .output()
        .expect("start install.sh");
    world.last = Some(RunOutput {
        code: output.status.code(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    });
}

/// Asserts `dir` holds an executable smartsa that prints `smartsa <version>`.
pub fn assert_installed(world: &E2eWorld, dir: &Path, version: &str) {
    let out = world.output();
    let bin = dir.join("smartsa");
    let meta = fs::metadata(&bin).unwrap_or_else(|e| {
        panic!(
            "no smartsa at {}: {e}\nstdout:\n{}\nstderr:\n{}",
            bin.display(),
            out.stdout,
            out.stderr
        )
    });
    assert!(
        meta.permissions().mode() & 0o111 != 0,
        "{} is not executable",
        bin.display()
    );
    let printed = checked(Command::new(&bin).arg("--version"), "the installed smartsa");
    assert_eq!(
        String::from_utf8_lossy(&printed).trim(),
        format!("smartsa {version}")
    );
}

#[given(expr = "a release server whose latest release holds version {word}")]
fn latest_release(world: &mut E2eWorld, version: String) {
    publish(world, &version);
    server(world).set_latest(&format!("v{version}"));
}

#[when("the user runs the install script with no version")]
fn run_no_version(world: &mut E2eWorld) {
    run_install(world, &[]);
}

#[then(expr = "the install folder holds an executable smartsa that prints version {word}")]
fn installed_version(world: &mut E2eWorld, version: String) {
    assert_installed(world, &default_dir(world), &version);
}

#[given(expr = "a release server with releases {word} and {word}, the latest being {word}")]
fn two_releases(world: &mut E2eWorld, first: String, second: String, latest: String) {
    publish(world, &first);
    publish(world, &second);
    server(world).set_latest(&format!("v{latest}"));
}

#[given(expr = "a release server with release {word}")]
fn one_release(world: &mut E2eWorld, version: String) {
    publish(world, &version);
}

#[given(expr = "a release server with no release {word}")]
fn no_such_release(world: &mut E2eWorld, _version: String) {
    publish(world, "0.18.0");
    server(world).set_latest("v0.18.0");
}

#[given(expr = "the environment asks for version {word}")]
fn env_version(world: &mut E2eWorld, version: String) {
    world
        .install
        .env
        .insert("SMARTSA_VERSION".to_owned(), version);
}

#[when(expr = "the user runs the install script asking for version {word}")]
fn run_with_version(world: &mut E2eWorld, version: String) {
    run_install(world, &["--version", &version]);
}

#[when(expr = "the user runs the install script asking for version {word} written without the leading v")]
fn run_with_bare_version(world: &mut E2eWorld, version: String) {
    assert!(!version.starts_with('v'), "{version} starts with v");
    run_install(world, &["--version", &version]);
}

#[when("the user runs the install script with no version option")]
fn run_no_version_option(world: &mut E2eWorld) {
    run_install(world, &[]);
}

#[then("the script exits with a non-zero code")]
fn exits_non_zero(world: &mut E2eWorld) {
    let out = world.output();
    assert!(
        matches!(out.code, Some(code) if code != 0),
        "exit code {:?}\nstdout:\n{}\nstderr:\n{}",
        out.code,
        out.stdout,
        out.stderr
    );
}

#[then(expr = "the error names version {word} and says no binary was found for it")]
fn error_no_binary(world: &mut E2eWorld, version: String) {
    let err = &world.output().stderr;
    assert!(
        err.contains(&version) && err.contains("no smartsa binary found"),
        "stderr does not name {version} with no smartsa binary found:\n{err}"
    );
}

#[then("the install folder holds no smartsa")]
fn no_smartsa(world: &mut E2eWorld) {
    let bin = default_dir(world).join("smartsa");
    assert!(!bin.exists(), "{} exists", bin.display());
}

/// The version of the smartsa an install folder holds before a scenario runs.
const OLDER_VERSION: &str = "0.17.0";

#[given("a release server whose latest archive does not match its checksum file")]
fn damaged_latest(world: &mut E2eWorld) {
    publish(world, "0.18.0");
    let server = server(world);
    server.add_asset(
        "v0.18.0",
        &format!("{ASSET}.sha256"),
        format!("{}  {ASSET}\n", "0".repeat(64)).into_bytes(),
    );
    server.set_latest("v0.18.0");
}

#[given("an install folder that already holds an older smartsa")]
fn older_installed(world: &mut E2eWorld) {
    write_executable(
        &default_dir(world).join("smartsa"),
        &format!("#!/bin/sh\necho \"smartsa {OLDER_VERSION}\"\n"),
    );
}

#[when("the user runs the install script")]
fn run_plain(world: &mut E2eWorld) {
    run_install(world, &[]);
}

#[then("the error says the checksum does not match")]
fn error_checksum(world: &mut E2eWorld) {
    let err = &world.output().stderr;
    assert!(
        err.contains("checksum mismatch"),
        "stderr does not say checksum mismatch:\n{err}"
    );
}

#[then("the install folder still holds the older smartsa")]
fn older_still_installed(world: &mut E2eWorld) {
    assert_installed(world, &default_dir(world), OLDER_VERSION);
}

#[given(expr = "a machine that reports {word} on {word}")]
fn machine_reports(world: &mut E2eWorld, os: String, cpu: String) {
    // A release a download would find, so only the platform check can stop the script.
    publish(world, "0.18.0");
    server(world).set_latest("v0.18.0");
    world.install.platform = Some((os, cpu));
}

#[then(expr = "the error names the platform {word} {word} and says how to build smartsa from source")]
fn error_platform(world: &mut E2eWorld, os: String, cpu: String) {
    let err = &world.output().stderr;
    assert!(
        err.contains(&format!("{os} {cpu}"))
            && err.contains("cargo install --git https://github.com/firstpilotpirx/smartsa smartsa"),
        "stderr does not name {os} {cpu} with the build-from-source hint:\n{err}"
    );
}

#[then("the release server got no request")]
fn no_request(world: &mut E2eWorld) {
    let requests = server(world).requests();
    assert!(requests.is_empty(), "the release server got {requests:?}");
}

#[then(expr = "the script prints that smartsa {word} is installed and where")]
fn prints_installed(world: &mut E2eWorld, version: String) {
    let out = world.output();
    assert_eq!(out.code, Some(0), "stderr:\n{}", out.stderr);
    let path = default_dir(world).join("smartsa");
    let path = path.to_string_lossy();
    let line = out
        .stdout
        .lines()
        .find(|line| line.contains("installed"))
        .unwrap_or_else(|| panic!("no installed line:\n{}", out.stdout));
    assert!(
        line.contains(&format!("smartsa {version}")) && line.contains(path.as_ref()),
        "installed line {line:?} does not name smartsa {version} and {path}"
    );
}
