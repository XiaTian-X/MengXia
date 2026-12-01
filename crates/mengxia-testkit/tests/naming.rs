mod support;

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use support::{cargo_metadata, parse_packages, workspace_root};

const EXPECTED_PACKAGES: &[&str] = &[
    "mengxia",
    "mengxia-app",
    "mengxia-core-proto",
    "mengxia-domain",
    "mengxia-events",
    "mengxia-framing",
    "mengxia-platform-fs",
    "mengxia-platform-sandbox",
    "mengxia-plugin-host",
    "mengxia-plugin-package",
    "mengxia-plugin-proto",
    "mengxia-plugin-security",
    "mengxia-ports",
    "mengxia-storage-local",
    "mengxia-store-sqlite",
    "mengxia-testkit",
    "mengxia-types",
    "mengxiad",
];

#[test]
fn package_and_binary_inventory_is_canonical() {
    let root = workspace_root();
    let output = cargo_metadata(&root.join("Cargo.toml"), true);
    assert!(
        output.status.success(),
        "locked metadata failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let packages = parse_packages(&String::from_utf8(output.stdout).expect("metadata is UTF-8"))
        .expect("metadata package JSON is valid");
    let actual: BTreeSet<&str> = packages
        .iter()
        .map(|package| package.name.as_str())
        .collect();
    let expected: BTreeSet<&str> = EXPECTED_PACKAGES.iter().copied().collect();
    assert_eq!(actual, expected, "workspace package inventory drifted");
}

#[test]
fn repository_candidate_inventory_has_no_environment_or_generated_files() {
    let root = workspace_root();
    let inventory = repository_candidate_inventory(&root);
    let forbidden = inventory.lines().filter(|path| is_unintended(path));
    let forbidden: Vec<_> = forbidden.collect();
    assert!(
        forbidden.is_empty(),
        "unintended generated/environment files: {forbidden:?}"
    );
    for private in [".yunxia/state.json", "docs/.yunxia/answers.json"] {
        assert!(
            is_unintended(private),
            "private state must be rejected even if force-added"
        );
    }
}

#[test]
fn repository_candidate_inventory_uses_only_approved_project_paths() {
    let root = workspace_root();
    let inventory = repository_candidate_inventory(&root);
    let unexpected: Vec<_> = inventory
        .lines()
        .filter(|path| !is_approved_project_path(path))
        .collect();
    assert!(
        unexpected.is_empty(),
        "candidate inventory contains files outside code/document/config paths: {unexpected:?}"
    );

    for allowed in [
        "Cargo.toml",
        "README.md",
        "LICENSE.md",
        "PROJECT-RIGHTS.md",
        "THIRD-PARTY.md",
        "THIRD-PARTY-NOTICES.md",
        "DEPENDENCY-LICENSES.md",
        "licenses/dependencies/manifest.json",
        "licenses/dependencies/rustix-1.1.6/LICENSE-Apache-2.0_WITH_LLVM-exception",
        "licenses/dependencies/r-efi-6.0.0/AUTHORS",
        "licenses/dependencies/regex-syntax-0.8.11/src/unicode_tables/LICENSE-UNICODE",
        "licenses/dependencies/petgraph-0.8.3/assets/images/LICENSE.md",
        "docs/spec/example.md",
        "crates/example/src/lib.rs",
        "third_party/libsqlite3-sys-0.38.2/sqlite3/sqlite3.c",
        "proto/core/v1/service.proto",
        ".github/workflows/ci.yml",
    ] {
        assert!(is_approved_project_path(allowed), "must allow {allowed}");
    }
    for rejected in [
        "local-notes.txt",
        "screenshot.png",
        "downloads/archive.zip",
        "third_party/another-crate/src/lib.rs",
        "third_party/libsqlite3-sys-0.38.3/src/lib.rs",
        "licenses/private/notes.txt",
        "licenses/dependencies/secret.json",
        "licenses/dependencies/tool-1.0.0/src/main.rs",
        "licenses/dependencies/tool-1.0.0/LICENSE.sh",
        "licenses/dependencies/tool-1.0.0/bin/LICENSE",
        "licenses/dependencies/tool-1.0.0/../LICENSE",
        "licenses/dependencies/../LICENSE",
        "licenses/dependencies//LICENSE",
        "licenses/dependencies/.yunxia/LICENSE",
        ".yunxia/state.json",
    ] {
        assert!(
            !is_approved_project_path(rejected),
            "must reject unrelated candidate path {rejected}"
        );
    }
}

#[test]
fn ignore_rules_cover_common_generated_environment_and_editor_files() {
    let root = workspace_root();
    let paths = [
        "target/debug/mengxia",
        "crates/example/target/debug/example",
        "crates/example/macos_acl_shim.o",
        "crates/example/mengxia_acl_shim.a",
        "crates/example/libmengxia_acl_shim.dylib",
        "crates/example/mengxia_acl_shim.dSYM/Contents/Info.plist",
        ".DS_Store",
        "docs/.DS_Store",
        ".idea/workspace.xml",
        ".vscode/settings.json",
        ".fleet/settings.json",
        "debug.log",
        "coverage/lcov.info",
        ".env.local",
        ".direnv/allow",
        ".cache/tool/state",
        "scratch.tmp",
        "src/lib.rs.bk",
        "node_modules/tool/index.js",
        ".venv/bin/python",
        "__pycache__/tool.cpython-398.pyc",
        ".yunxia/state.json",
    ];
    for ignored_path in paths {
        let output = Command::new("git")
            .args(["check-ignore", "--no-index", "--quiet", "--", ignored_path])
            .current_dir(&root)
            .output()
            .expect("git check-ignore must start");
        assert!(
            output.status.success(),
            "required path is not ignored: {ignored_path}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    for allowed_example in [".env.example", ".env.test.example"] {
        let output = Command::new("git")
            .args([
                "check-ignore",
                "--no-index",
                "--quiet",
                "--",
                allowed_example,
            ])
            .current_dir(&root)
            .output()
            .expect("git check-ignore must start");
        assert_eq!(
            output.status.code(),
            Some(1),
            "documented environment example must remain committable: {allowed_example}"
        );
    }
}

fn is_unintended(path: &str) -> bool {
    let file_name = path.rsplit('/').next().unwrap_or(path);
    let has_component = |component: &str| path.split('/').any(|part| part == component);
    [
        "target",
        ".idea",
        ".vscode",
        ".fleet",
        ".direnv",
        ".cache",
        "coverage",
        "test-results",
        "tmp",
        "temp",
        "node_modules",
        ".venv",
        "venv",
        "__pycache__",
        ".yunxia",
        ".pytest_cache",
        ".mypy_cache",
        ".ruff_cache",
    ]
    .iter()
    .any(|component| has_component(component))
        || file_name == ".DS_Store"
        || file_name == "Thumbs.db"
        || file_name == "Desktop.ini"
        || file_name.starts_with("._")
        || ((file_name == ".env" || file_name.starts_with(".env."))
            && !file_name.ends_with(".example"))
        || file_name == ".envrc"
        || file_name == "lcov.info"
        || file_name == "tarpaulin-report.html"
        || file_name == "junit.xml"
        || [
            ".log",
            ".swp",
            ".swo",
            ".tmp",
            ".temp",
            ".bak",
            ".orig",
            ".rej",
            ".pid",
            ".rs.bk",
            ".pyc",
            ".pyo",
            ".profraw",
            ".profdata",
        ]
        .iter()
        .any(|suffix| file_name.ends_with(suffix))
}

fn repository_candidate_inventory(root: &Path) -> String {
    let output = Command::new("git")
        .args(["ls-files", "--cached", "--others", "--exclude-standard"])
        .current_dir(root)
        .output()
        .expect("git ls-files must start");
    assert!(
        output.status.success(),
        "git inventory failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("Git paths are UTF-8")
}

fn is_approved_project_path(path: &str) -> bool {
    if let Some(notice) = path.strip_prefix("licenses/dependencies/") {
        if notice == "manifest.json" {
            return true;
        }
        let Some((package, file)) = notice.split_once('/') else {
            return false;
        };
        return !package.is_empty()
            && !package.starts_with('.')
            && package != "."
            && package != ".."
            && package
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.+".contains(&b))
            && matches!(
                file,
                "LICENSE"
                    | "LICENSE.md"
                    | "LICENSE.txt"
                    | "LICENSE-APACHE"
                    | "LICENSE-MIT"
                    | "LICENSE.Apache2"
                    | "LICENSE.MIT"
                    | "LICENSE-Apache"
                    | "LICENSE-Apache-2.0_WITH_LLVM-exception"
                    | "LICENSE-UNICODE"
                    | "LICENSE-BSD"
                    | "COPYRIGHT"
                    | "COPYING"
                    | "AUTHORS"
                    | "UNLICENSE"
                    | "license-apache-2.0"
                    | "license-mit"
                    | "src/unicode_tables/LICENSE-UNICODE"
                    | "assets/images/LICENSE.md"
            );
    }
    if path.starts_with("third_party/libsqlite3-sys-0.38.2/") {
        return true;
    }
    if let Some((top_level, _)) = path.split_once('/') {
        return [
            ".github",
            "bins",
            "crates",
            "docs",
            "integrations",
            "migrations",
            "plugins",
            "proto",
            "schemas",
            "scripts",
            "tests",
        ]
        .contains(&top_level);
    }

    matches!(
        path,
        ".editorconfig"
            | ".gitattributes"
            | ".gitignore"
            | ".mailmap"
            | "AGENTS.md"
            | "Cargo.lock"
            | "Cargo.toml"
            | "CHANGELOG.md"
            | "CODE_OF_CONDUCT.md"
            | "CONTRIBUTING.md"
            | "DEPENDENCY-LICENSES.md"
            | "LICENSE.md"
            | "PROJECT-RIGHTS.md"
            | "THIRD-PARTY.md"
            | "THIRD-PARTY-NOTICES.md"
            | "Makefile"
            | "README.md"
            | "SECURITY.md"
            | "clippy.toml"
            | "deny.toml"
            | "justfile"
            | "rust-toolchain.toml"
            | "rustfmt.toml"
    ) || path == "LICENSE"
        || path.starts_with("LICENSE-")
}
