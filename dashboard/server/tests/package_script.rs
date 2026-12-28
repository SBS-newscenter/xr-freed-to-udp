//! The release's package, made by `scripts/package.sh` of stand-ins for the
//! server and the page, so nothing is built in release mode. The server's
//! stand-in is a real program, compiled here with `cc`, since the script
//! reads which versions of the C library it asks for. The archive is read as
//! `tar` lists it.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const TOP: &str = "XR-FreeD_to_UDP-v1.2.3-linux-x86_64";

/// The version of the C library a program's start asks for as `cc` links it.
const AS_COMPILED: &str = "2.34";

/// Asks for `pipe2` of `GLIBC_2.9`, older than 2.41 though its name sorts
/// after it as text.
const PROGRAM: &str = "\
#define _GNU_SOURCE
#include <fcntl.h>
#include <unistd.h>
int main(void) { int ends[2]; return pipe2(ends, O_CLOEXEC); }
";

/// What a package is made of, in a folder of the test's own.
struct Built {
    program: PathBuf,
    page: PathBuf,
    out: PathBuf,
}

/// The stand-ins, the server asking for `GLIBC_{newest}` where `cc` made it
/// ask for `GLIBC_2.34`. No file is executable, so that a mode in the package
/// is the script's doing.
fn built(test: &str, newest: &str) -> Built {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("package-{test}"));
    let _ = fs::remove_dir_all(&folder);
    let page = folder.join("dist");
    fs::create_dir_all(page.join("assets")).unwrap();
    fs::write(page.join("index.html"), "<p>the page</p>").unwrap();
    fs::write(page.join("assets/index.js"), "0").unwrap();

    let source = folder.join("program.c");
    let program = folder.join("program");
    fs::write(&source, PROGRAM).unwrap();
    let compiled = Command::new("cc")
        .arg("-o")
        .args([&program, &source])
        .status()
        .unwrap();
    assert!(compiled.success());
    let mut bytes = fs::read(&program).unwrap();
    let asked = format!("GLIBC_{AS_COMPILED}\0");
    let instead = format!("GLIBC_{newest}\0");
    assert_eq!(asked.len(), instead.len());
    let at = bytes
        .windows(asked.len())
        .position(|window| window == asked.as_bytes())
        .expect("the stand-in asks for the version cc links a start with");
    bytes[at..at + instead.len()].copy_from_slice(instead.as_bytes());
    fs::write(&program, bytes).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o644)).unwrap();
    Built {
        program,
        page,
        out: folder.join("out"),
    }
}

/// The script run under the umask 077, so that a mode the package gives is
/// not the builder's.
fn package(tag: &str, built: &Built) -> Output {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/package.sh");
    Command::new("sh")
        .args(["-c", "umask 077 && exec \"$0\" \"$@\""])
        .arg(script)
        .arg(tag)
        .args([&built.program, &built.page, &built.out])
        .output()
        .unwrap()
}

fn tar(arguments: &[&str], archive: &Path) -> String {
    let output = Command::new("tar")
        .args(arguments)
        .arg("--file")
        .arg(archive)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn package_holds_the_service_under_one_folder_and_nothing_else() {
    // Red when the file is named otherwise than the repository and the tag,
    // or an entry is added, dropped, moved, or given another mode or owner.
    let built = built("entries", AS_COMPILED);
    let output = package("v1.2.3", &built);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let archive = built.out.join(format!("{TOP}.tar.gz"));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim_end(),
        archive.to_str().unwrap()
    );
    let left: Vec<_> = fs::read_dir(&built.out).unwrap().collect();
    assert_eq!(left.len(), 1, "the package alone is left: {left:?}");

    let listed = tar(&["--list", "--verbose", "--numeric-owner"], &archive);
    let entries: Vec<String> = listed
        .lines()
        .map(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            format!("{} {} {}", fields[0], fields[1], fields[5])
        })
        .collect();
    let expected = [
        ("drwxr-xr-x", ""),
        ("-rw-r--r--", "CHANGELOG.md"),
        ("-rw-r--r--", "README.md"),
        ("-rw-r--r--", "VERSION"),
        ("drwxr-xr-x", "dashboard/"),
        ("drwxr-xr-x", "dashboard/frontend/"),
        ("drwxr-xr-x", "dashboard/frontend/dist/"),
        ("drwxr-xr-x", "dashboard/frontend/dist/assets/"),
        ("-rw-r--r--", "dashboard/frontend/dist/assets/index.js"),
        ("-rw-r--r--", "dashboard/frontend/dist/index.html"),
        ("drwxr-xr-x", "dashboard/setup/"),
        ("-rwxr-xr-x", "dashboard/setup/firewall.sh"),
        ("-rwxr-xr-x", "dashboard/setup/run.sh"),
        ("-rw-r--r--", "server.toml"),
        ("-rwxr-xr-x", "xrfd-dashboard"),
    ]
    .map(|(mode, path)| format!("{mode} 0/0 {TOP}/{path}"));
    assert_eq!(entries, expected);

    let version = format!("{TOP}/VERSION");
    assert_eq!(
        tar(&["--extract", "--to-stdout", &version], &archive),
        "v1.2.3\n"
    );
}

#[test]
fn package_refuses_a_tag_of_another_shape() {
    // Red when a package is made under a name no host asks for.
    let built = built("tags", AS_COMPILED);
    for tag in ["1.2.3", "v1.2", "v1.2.3-rc1", "v1.2.3/..", "latest", ""] {
        let output = package(tag, &built);
        assert_eq!(output.status.code(), Some(2), "{tag}: {output:?}");
        assert!(!built.out.exists(), "{tag} wrote {}", built.out.display());
    }
}

#[test]
fn package_refuses_a_page_that_is_not_built() {
    // Red when a release would answer every browser with "frontend not built".
    let built = built("no-page", AS_COMPILED);
    fs::remove_file(built.page.join("index.html")).unwrap();
    assert_eq!(package("v1.2.3", &built).status.code(), Some(2));
    assert!(!built.out.exists());
}

#[test]
fn package_refuses_a_program_the_host_cannot_start() {
    // Red when the ceiling is dropped, or versions are compared as text.
    let at_the_ceiling = built("glibc-2.41", "2.41");
    let output = package("v1.2.3", &at_the_ceiling);
    assert_eq!(output.status.code(), Some(0), "{output:?}");

    let newer = built("glibc-2.42", "2.42");
    let output = package("v1.2.3", &newer);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("GLIBC_2.42"));
    assert!(!newer.out.exists());
}
