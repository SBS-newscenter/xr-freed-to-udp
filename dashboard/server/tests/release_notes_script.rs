//! A release's text, printed by `scripts/release-notes.sh` from a changelog
//! the test writes, and the two refusals that end a release before anything
//! is built.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const CHANGELOG: &str = "\
# Changelog

What the file is.

## v0.3.0 — 2027-01-05

The second version.

- its item (PR #3)

## v0.2.1 — 2026-11-29

- the first version's item (PR #1)
";

/// A changelog holding `text`, in a folder of the test's own.
fn changelog(test: &str, text: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("release-notes-{test}"));
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join("CHANGELOG.md");
    fs::write(&path, text).unwrap();
    path
}

fn release_notes(tag: &str, version: &str, changelog: &Path) -> Output {
    Command::new(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/release-notes.sh"))
        .args([tag, version])
        .arg(changelog)
        .output()
        .unwrap()
}

#[test]
fn release_notes_are_the_tags_section_alone() {
    // Red when the section is read past the next heading, or another's is.
    let path = changelog("printed", CHANGELOG);
    let newest = release_notes("v0.3.0", "0.3.0", &path);
    assert_eq!(newest.status.code(), Some(0), "{newest:?}");
    assert_eq!(
        String::from_utf8_lossy(&newest.stdout),
        "\nThe second version.\n\n- its item (PR #3)\n\n"
    );
    let oldest = release_notes("v0.2.1", "0.2.1", &path);
    assert_eq!(oldest.status.code(), Some(0), "{oldest:?}");
    assert_eq!(
        String::from_utf8_lossy(&oldest.stdout),
        "\n- the first version's item (PR #1)\n"
    );
}

#[test]
fn release_notes_refuse_a_tag_that_is_not_v_and_the_version() {
    // Red when the tag's check is dropped: the changelog that is not there
    // would then be refused with status 2.
    let nowhere = Path::new("/nonexistent/CHANGELOG.md");
    for (tag, version) in [("v0.3.0", "0.2.1"), ("0.2.1", "0.2.1"), ("v0.2.1", "")] {
        let output = release_notes(tag, version, nowhere);
        assert_eq!(output.status.code(), Some(1), "{tag} {version}: {output:?}");
        assert!(output.stdout.is_empty(), "{tag} {version} printed text");
    }
}

#[test]
fn release_notes_refuse_a_changelog_with_no_text_for_the_tag() {
    // Red when a release is published with an empty text.
    let empty = CHANGELOG.replace("## v0.3.0", "## v0.4.0 — 2027-02-01\n\n## v0.3.0");
    for (test, text) in [("absent", CHANGELOG), ("empty", empty.as_str())] {
        let output = release_notes("v0.4.0", "0.4.0", &changelog(test, text));
        assert_eq!(output.status.code(), Some(1), "{test}: {output:?}");
        assert!(output.stdout.is_empty(), "{test} printed text");
        let said = String::from_utf8_lossy(&output.stderr).into_owned();
        assert!(said.contains("has no section for v0.4.0"), "{test}: {said}");
    }
}
