mod support;

use std::fs;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt, symlink};
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};
use support::workspace_root;

fn classify(paths: &[&str]) -> String {
    let root = workspace_root();
    let output = Command::new(root.join("scripts/classify-ci-change.sh"))
        .arg("--paths")
        .args(paths)
        .current_dir(&root)
        .output()
        .expect("CI classifier must start");
    assert!(
        output.status.success(),
        "classifier failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

#[test]
fn documentation_classification_is_exact_and_fail_closed() {
    assert_eq!(classify(&["README.md", "AGENTS.md"]), "docs");
    assert_eq!(classify(&["docs/proposals/流程.md"]), "docs");
    assert_eq!(classify(&["docs/spec/IMPLEMENTATION_SPEC.md"]), "docs");
    assert_eq!(
        classify(&["docs/proposals/TASK-007-GATE-PROPOSAL.md"]),
        "docs"
    );
    assert_eq!(
        classify(&["AGENTS.md", "docs/spec/adr/ADR-0010.md"]),
        "docs"
    );

    for paths in [
        vec![],
        vec!["docs"],
        vec!["nested/README.md"],
        vec!["README.md", "PROJECT-RIGHTS.md"],
        vec!["PROJECT-RIGHTS.md"],
        vec!["docs/spec/.."],
        vec!["docs/spec//x.md"],
        vec!["docs/spec/.git/x"],
        vec!["docs/proposals/x.md\nCargo.toml"],
        vec![".github/workflows/ci.yml"],
        vec!["scripts/verify-repository.sh"],
        vec!["docs/provenance/macos-acl-ffi-toolchain-v1.toml"],
        vec!["docs/future-subtree/file.md"],
        vec!["docs/spec/IMPLEMENTATION_SPEC.md", "Cargo.toml"],
        vec!["docs/../Cargo.toml"],
    ] {
        assert_eq!(classify(&paths), "code", "must fail closed for {paths:?}");
    }

    let root = workspace_root();
    let output = Command::new(root.join("scripts/classify-ci-change.sh"))
        .args(["definitely-not-a-commit", "also-not-a-commit"])
        .current_dir(&root)
        .output()
        .expect("CI classifier must start");
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap().trim(), "code");
}

struct ClassificationRepo(PathBuf);

impl ClassificationRepo {
    fn new() -> Self {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("mengxia-ci-{}-{stamp}", std::process::id()));
        fs::DirBuilder::new().mode(0o700).create(&path).unwrap();
        let repo = Self(path);
        fs::create_dir(repo.0.join("scripts")).unwrap();
        for name in [
            "scripts/classify-ci-change.sh",
            "scripts/classify-ci-change.py",
        ] {
            fs::copy(workspace_root().join(name), repo.0.join(name)).unwrap();
        }
        repo.run("git", &["init", "-q", "--template="]);
        repo
    }

    fn output(&self, command: &str, args: &[&str]) -> std::process::Output {
        // Do not inherit GIT_DIR, an outer index, filters, hooks or user identity.
        Command::new(command)
            .current_dir(&self.0)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap())
            .env("HOME", &self.0)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .args(args)
            .output()
            .unwrap()
    }

    fn run(&self, command: &str, args: &[&str]) -> String {
        let result = self.output(command, args);
        assert!(result.status.success(), "{command} {args:?}: {result:?}");
        String::from_utf8(result.stdout).unwrap().trim().to_owned()
    }

    fn snapshot(&self, readme: &str, rights: &str) -> String {
        fs::write(self.0.join("README.md"), readme).unwrap();
        fs::write(self.0.join("PROJECT-RIGHTS.md"), rights).unwrap();
        self.run("git", &["add", "--all"]);
        let tree = self.run("git", &["write-tree"]);
        self.run(
            "git",
            &[
                "-c",
                "user.name=fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "commit-tree",
                &tree,
                "-m",
                "fixture",
            ],
        )
    }

    fn scope(&self, base: &str, head: &str) -> String {
        self.run("./scripts/classify-ci-change.sh", &[base, head])
    }
}

impl Drop for ClassificationRepo {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn classifier_propagates_git_failures_after_resolving_revisions() {
    let repo = ClassificationRepo::new();
    let base = repo.snapshot("old", "notice");
    let head = repo.snapshot("new", "notice");
    assert_eq!(repo.scope(&base, &head), "docs");
    // Simulate a missing tree in this isolated fixture, leaving both commits intact.
    let tree = repo.run("git", &["rev-parse", &format!("{head}^{{tree}}")]);
    fs::remove_file(
        repo.0
            .join(".git/objects")
            .join(&tree[..2])
            .join(&tree[2..]),
    )
    .unwrap();
    let result = repo.output("./scripts/classify-ci-change.sh", &[&base, &head]);
    assert!(!result.status.success());
    assert!(result.stdout.is_empty());
}

#[test]
fn rights_sync_requires_exact_old_and_new_document_blobs() {
    let repo = ClassificationRepo::new();
    let row = |name: &str, body: &str| {
        let hash: String = Sha256::digest(body)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        format!("| {name} | {hash} | 所选协议范围<br>公开说明：保留例外 |\n")
    };
    let rights = |date: &str, body: &str| {
        format!(
            "采用日期：{date}\n\n| 文件 | 内容 SHA-256 | 范围 |\n|---|---|---|\n{}{}\n原声明\n",
            row("README.md", body),
            row("AGENTS.md", "guide")
        )
    };
    fs::write(repo.0.join("AGENTS.md"), "guide").unwrap();
    let old = rights("2026-12-14", "old");
    let new = rights("2026-12-15", "new");
    let base = repo.snapshot("old", &old);
    let head = repo.snapshot("new", &new);
    let stale = repo.snapshot("old", &rights("2026-12-14", "wrong"));
    assert_eq!(repo.scope(&base, &base), "code");
    assert_eq!(repo.scope(&base, &head), "docs"); // Working copy now differs.
    assert_eq!(repo.scope(&stale, &head), "code");
    assert_eq!(repo.scope(&base, &repo.snapshot("new", &old)), "docs");
    assert_eq!(
        repo.scope(&base, &repo.snapshot("new", &rights("2026-12-14", "new"))),
        "docs"
    );
    assert_eq!(repo.scope(&base, &repo.snapshot("old", &new)), "code");
    for invalid in [
        rights("2026-12-15", "wrong"),
        rights("2026-12-15", "old"),
        rights("2026-02-30", "new"),
        rights("2026-12-13", "new"),
        new.replace("保留例外", "修改例外"),
        new.replace("原声明", "新声明"),
        new.replace(&row("AGENTS.md", "guide"), ""),
        new.replace(&row("AGENTS.md", "guide"), &row("AGENTS.md", "other")),
        new.replace(
            "\n原声明",
            &format!("{}\n原声明", row("docs/spec/x.md", "x")),
        ),
    ] {
        assert_eq!(repo.scope(&base, &repo.snapshot("new", &invalid)), "code");
    }
    // A pre-existing duplicate makes the table ambiguous, even outside the changed rows.
    let entry = row("AGENTS.md", "guide");
    let duplicate = entry.repeat(2);
    let before = repo.snapshot("old", &old.replace(&entry, &duplicate));
    let after = repo.snapshot("new", &new.replace(&entry, &duplicate));
    assert_eq!(repo.scope(&before, &after), "code");
    let missing = repo.snapshot("old", &old.replace(&entry, ""));
    fs::write(repo.0.join("AGENTS.md"), "changed").unwrap();
    let incomplete = repo.snapshot("new", &new.replace(&entry, ""));
    assert_eq!(repo.scope(&missing, &incomplete), "code");
    assert_eq!(repo.scope(&base, &repo.snapshot("new", &new)), "code");
    let both = new.replace(&row("AGENTS.md", "guide"), &row("AGENTS.md", "changed"));
    assert_eq!(repo.scope(&base, &repo.snapshot("new", &both)), "docs");
    let file = repo.0.join("AGENTS.md");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(repo.scope(&base, &repo.snapshot("new", &both)), "code");
    fs::remove_file(&file).unwrap();
    symlink("changed", &file).unwrap();
    assert_eq!(repo.scope(&base, &repo.snapshot("new", &both)), "code");
    fs::remove_file(&file).unwrap();
    fs::write(&file, "guide").unwrap();
    fs::write(repo.0.join("Cargo.toml"), "mixed").unwrap();
    assert_eq!(repo.scope(&base, &repo.snapshot("new", &new)), "code");
}

#[test]
fn workflow_trigger_and_evidence_matrix_is_layered() {
    let root = workspace_root();
    let workflow = fs::read_to_string(root.join(".github/workflows/ci.yml")).unwrap();

    for required in [
        "name: Layered TASK-001 through TASK-011 repository gates",
        "pull_request:",
        "push:\n    branches:\n      - main",
        "workflow_dispatch:",
        "schedule:",
        "cron: '17 3 * * 1'",
        "github.event.pull_request.number || github.sha",
        "cancel-in-progress: true",
        "scripts/classify-ci-change.sh",
        "schedule) scope=code",
        "/bin/sh scripts/verify-macos-acl-toolchain.sh --select-attested",
        "run: scripts/verify-repository.sh docs",
        "run: scripts/verify-ci-fast.sh",
        "run: scripts/verify-repository.sh formal-native",
        "task-003-second-uid:",
        "run: scripts/verify-task-003-formal-second-uid.sh component",
        "dependency-review:",
        "uses: actions/dependency-review-action@a1d282b36b6f3519aa1f3fc636f609c47dddb294",
        "uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1",
        "merge-gate:",
        "name: Merge gate",
        "if: always()",
        "MENGXIA_ACL_BUILD_CLASS: attested",
        "runs-on: macos-26",
    ] {
        assert!(
            workflow.contains(required),
            "workflow is missing {required}"
        );
    }
    assert_eq!(
        workflow
            .matches("scripts/verify-repository.sh formal-native")
            .count(),
        1
    );
    assert_eq!(
        workflow
            .matches("scripts/dev-toolchain.sh prepare --network")
            .count(),
        1
    );
    assert!(!workflow.contains("cargo install cargo-deny"));
    assert!(workflow.contains("run: scripts/verify-ci-supply.sh"));
    assert!(workflow.contains(
        "scripts/check-ci-merge-gate.sh --self-test\n          scripts/check-ci-merge-gate.sh"
    ));
    assert!(workflow.contains("SUPPLY_RESULT: ${{ needs.supply-chain.result }}"));
    assert!(workflow.contains("runs-on: ubuntu-24.04"));
    assert_eq!(
        workflow
            .matches("actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1")
            .count(),
        6
    );
    assert!(!workflow.contains("actions/checkout@11bd71901"));
    assert_eq!(
        workflow
            .matches("scripts/verify-macos-acl-toolchain.sh --select-attested")
            .count(),
        3
    );
    assert!(!workflow.contains("xcode-select --switch /Applications/"));
    assert!(!workflow.contains("run: scripts/verify-task-007.sh formal"));
    assert!(!workflow.contains("pull_request_target"));
    assert!(workflow.contains("permissions:\n  contents: read"));
    assert!(workflow.contains("FORMAL_RESULT: ${{ needs.repository-gates.result }}"));
    assert!(workflow.contains("SECOND_UID_RESULT: ${{ needs.task-003-second-uid.result }}"));
    assert!(workflow.contains("DEPENDENCY_RESULT: ${{ needs.dependency-review.result }}"));
    assert!(workflow.contains("PR_VALIDATION_RESULT: ${{ needs.pull-request-validation.result }}"));
}

#[test]
fn public_repository_review_files_are_bounded_and_review_only() {
    let root = workspace_root();
    let dependabot = fs::read_to_string(root.join(".github/dependabot.yml")).unwrap();
    for exact in [
        "package-ecosystem: \"cargo\"",
        "package-ecosystem: \"github-actions\"",
        "interval: \"monthly\"",
        "applies-to: security-updates",
        "open-pull-requests-limit: 2",
    ] {
        assert!(
            dependabot.contains(exact),
            "dependabot config lacks {exact}"
        );
    }
    for forbidden in ["automerge", "target-branch:"] {
        assert!(!dependabot.contains(forbidden));
    }

    let owners = fs::read_to_string(root.join(".github/CODEOWNERS")).unwrap();
    for protected in [
        "/.github/",
        "/docs/provenance/",
        "/migrations/",
        "/proto/",
        "/third_party/",
        "/crates/mengxia-platform-fs/",
    ] {
        assert!(owners.lines().any(|line| line.starts_with(protected)));
    }
    assert!(
        owners.lines().all(|line| {
            line.is_empty() || line.starts_with('#') || line.ends_with(" @XiaTian-X")
        })
    );

    let security = fs::read_to_string(root.join("SECURITY.md")).unwrap();
    assert!(security.contains("security/advisories/new"));
    assert!(security.contains("Do not open a public issue"));
}

#[test]
fn maintenance_evidence_ids_have_one_executable_mapping() {
    let root = workspace_root();
    let driver = fs::read_to_string(root.join("scripts/verify-maint-001.sh")).unwrap();
    for test_id in [
        "TEST-MAINT-CI-001",
        "TEST-MAINT-TOOLCHAIN-001",
        "TEST-MAINT-SUPPLY-001",
        "TEST-MAINT-DOC-001",
    ] {
        assert_eq!(
            driver.matches(test_id).count(),
            1,
            "maintenance mapping for {test_id} must be unique"
        );
    }
    assert_eq!(
        driver.matches("TEST-MAINT-PROTO-001").count(),
        2,
        "proto evidence must have exactly one developer and one formal mapping"
    );
    assert!(driver.contains("maint_run TEST-MAINT-PROTO-001 ./scripts/verify-proto-artifacts.sh"));
    assert!(driver.contains(
        "maint_run TEST-MAINT-PROTO-001 cargo test --locked --offline -p mengxia-testkit --test task_003_foundation descriptor_and_offline_generator_inputs_are_source_pinned"
    ));
}

#[test]
fn repository_driver_has_one_baseline_and_one_component_per_task() {
    let root = workspace_root();
    let driver = fs::read_to_string(root.join("scripts/verify-repository.sh")).unwrap();
    for exact in [
        "scripts/verify-task-001.sh --native-component",
        "scripts/verify-task-002.sh --native-component",
        "scripts/verify-task-004.sh --native-component",
        "scripts/verify-task-003.sh --native-component",
        "scripts/verify-task-005.sh \"$mode\" native-component",
        "scripts/verify-task-006.sh \"$mode\" native-component",
        "scripts/verify-task-007.sh \"$mode\" native-component",
        "scripts/verify-task-008.sh \"$mode\" native-component",
        "scripts/verify-task-009.sh \"$mode\" native-component",
        "scripts/verify-task-010.sh \"$mode\" native-component",
        "scripts/verify-task-011.sh \"$mode\" native-component",
        "scripts/verify-maint-001.sh \"$mode\" native-component",
    ] {
        assert_eq!(driver.matches(exact).count(), 1, "driver mapping {exact}");
    }
    assert!(!driver.contains("verify-repository.sh \"$mode\""));

    let task_003 = fs::read_to_string(root.join("scripts/verify-task-003.sh")).unwrap();
    let task_004 = fs::read_to_string(root.join("scripts/verify-task-004.sh")).unwrap();
    let task_005 = fs::read_to_string(root.join("scripts/verify-task-005.sh")).unwrap();
    let task_006 = fs::read_to_string(root.join("scripts/verify-task-006.sh")).unwrap();
    let task_007 = fs::read_to_string(root.join("scripts/verify-task-007.sh")).unwrap();
    let task_008 = fs::read_to_string(root.join("scripts/verify-task-008.sh")).unwrap();
    let task_009 = fs::read_to_string(root.join("scripts/verify-task-009.sh")).unwrap();
    let task_010 = fs::read_to_string(root.join("scripts/verify-task-010.sh")).unwrap();
    let task_011 = fs::read_to_string(root.join("scripts/verify-task-011.sh")).unwrap();
    for script in [
        &task_003, &task_004, &task_005, &task_006, &task_007, &task_008, &task_009, &task_010,
        &task_011,
    ] {
        assert!(script.contains("component=0"));
        assert!(script.contains("[ \"$component\" -eq 0 ]"));
    }

    for retained_formal in [
        "task_005_generated_scaling_evidence",
        "asset_migration_sigkill_before_and_after_commit_recovers_exactly",
        "MENGXIA_TASK007_STRESS_ITERATIONS=100",
    ] {
        assert!(
            format!("{task_005}\n{task_006}\n{task_007}\n{task_008}\n{task_009}\n{task_010}")
                .contains(retained_formal),
            "formal component lost {retained_formal}"
        );
    }
}
