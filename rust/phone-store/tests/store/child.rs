//! Child processes: this same test program once more, with one test that does something else when it's asked to.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;

use crate::{full, killed, library, storage, versions};

const ROLE: &str = "STORE_TEST_ROLE";
const FOLDER: &str = "STORE_TEST_FOLDER";

/// Does nothing in an ordinary run. In a child, it plays the role that the parent has named.
#[test]
fn child() {
    let Ok(role) = std::env::var(ROLE) else {
        return;
    };
    let folder = PathBuf::from(std::env::var(FOLDER).unwrap());
    match role.as_str() {
        "killed" => killed::child(&folder),
        "storage" => storage::child(&folder),
        "full" => full::child(&folder),
        "library full" => library::full::child(&folder),
        "start over" => library::starting_over::child(&folder),
        "full at the start" => full::child_at_the_start(&folder),
        "checklist migration" => versions::interrupt_checklist_upgrade(&folder),
        "add write" => library::adding::write_in_child(&folder),
        "add migration" => library::adding::interrupt_migration(&folder),
        role => panic!("no such role: {role}"),
    }
}

/// A child that plays a role in a folder. What it prints comes through a pipe.
pub fn command(role: &str, folder: &Path) -> Command {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args(["--exact", "child::child", "--nocapture", "--test-threads=1"])
        .env(ROLE, role)
        .env(FOLDER, folder)
        .stdin(Stdio::null())
        .stdout(Stdio::piped());
    command
}

/// Runs a test in a child that doesn't wait for the storage, and says whether it has. In that child it says no, and the
/// test does its work there.
pub fn runs_faster(test: &str) -> bool {
    const FASTER: &str = "STORE_TEST_FASTER";
    if std::env::var_os(FASTER).is_some() {
        return false;
    }
    let mut child = Command::new(std::env::current_exe().unwrap());
    through_our_system(&mut child);
    let ran = (child.args(["--exact", test]).env(FASTER, "yes").output()).unwrap();
    let said = String::from_utf8_lossy(&ran.stdout);
    assert!(ran.status.success() && said.contains("1 passed"), "{said}");
    true
}

/// Puts `system.c` between a child and the system.
pub fn through_our_system(command: &mut Command) {
    static BUILT: OnceLock<PathBuf> = OnceLock::new();
    let library = BUILT.get_or_init(|| {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR"));
        // Another run of the tests may be building it, too, so each builds one of its own and then puts it in place.
        let own = folder.join(format!("system-{}.so", std::process::id()));
        let compiler = std::env::var_os("CC").unwrap_or_else(|| "cc".into());
        let built = Command::new(compiler)
            .args(["-shared", "-fPIC", "-O1", "-Wall", "-o"])
            .arg(&own)
            .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/store/system.c"))
            .args(cfg!(target_os = "linux").then_some("-ldl"))
            .status()
            .expect("the C compiler that has built SQLite");
        assert!(built.success());
        let library = folder.join("system.so");
        fs::rename(own, &library).unwrap();
        library
    });
    let variable = if cfg!(target_os = "macos") {
        "DYLD_INSERT_LIBRARIES"
    } else {
        "LD_PRELOAD"
    };
    command.env(variable, library);
}
