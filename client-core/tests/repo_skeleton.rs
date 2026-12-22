// Integration test for the FF-1/1a repo skeleton.
//
// Cargo runs integration tests with the package root as the
// working directory, so `..` reaches the repo root from here.
// No absolute paths, no environment variables, no network.

use std::fs;
use std::path::Path;

const REPO: &str = "..";

fn repo_root() -> &'static Path {
    Path::new(REPO)
}

#[test]
fn licences_present() {
    let base = repo_root();
    let mit = fs::read_to_string(base.join("LICENSE-MIT"))
        .expect("LICENSE-MIT should exist");
    assert!(
        mit.contains("MIT License"),
        "LICENSE-MIT should mention MIT License"
    );
    let apache = fs::read_to_string(base.join("LICENSE-APACHE"))
        .expect("LICENSE-APACHE should exist");
    assert!(
        apache.contains("Apache License"),
        "LICENSE-APACHE should mention Apache License"
    );
    assert!(
        apache.contains("Version 2.0"),
        "LICENSE-APACHE should mention Version 2.0"
    );
}

#[test]
fn glossary_has_terms() {
    let text = fs::read_to_string(repo_root().join("CONTEXT.md"))
        .expect("CONTEXT.md should exist");
    for term in &[
        "Session",
        "client-core",
        "bridge",
        "take-over",
        "thinking",
        "ready",
    ] {
        assert!(
            text.contains(term),
            "CONTEXT.md should define {term}"
        );
    }
}

#[test]
fn adr_records_three_layers() {
    let text = fs::read_to_string(
        repo_root().join("docs/adr/0001-engine-agnostic-layering.md"),
    )
    .expect("ADR 0001 should exist");
    for needle in &[
        "client-core",
        "godot-bridge",
        "godot-rust",
        "GDExtension",
        "godot/",
    ] {
        assert!(
            text.contains(needle),
            "ADR should mention {needle}"
        );
    }
}

#[test]
fn workspace_layout() {
    assert!(
        repo_root().join("godot").is_dir(),
        "godot/ should be a directory"
    );
    assert!(
        repo_root().join("godot-bridge/Cargo.toml").is_file(),
        "godot-bridge/Cargo.toml should exist"
    );
    let workspace = fs::read_to_string(repo_root().join("Cargo.toml"))
        .expect("root Cargo.toml should exist");
    assert!(
        workspace.contains("\"client-core\""),
        "workspace should list client-core"
    );
    assert!(
        workspace.contains("\"godot-bridge\""),
        "workspace should list godot-bridge"
    );
}
