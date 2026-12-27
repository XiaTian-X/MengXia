#[path = "support/lifecycle.rs"]
mod lifecycle;
mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use support::workspace_root;

const NAMESPACES: &[&str] = &[
    "G", "FUNC", "REQ", "DATA", "API", "SEC", "REL", "PERF", "OPS", "CFG", "AC", "TEST", "TASK",
    "OQ", "DEC", "RISK", "SRC", "ADR", "BASE", "CONFLICT", "REVIEW", "BASELINE",
];

#[derive(Debug)]
struct Document {
    path: PathBuf,
    text: String,
}

#[test]
fn macos_completion_and_sandbox_qualification_have_no_bootstrap_dependency() {
    fn validate(specification: &str, proposal: &str) -> Result<(), &'static str> {
        let specification = specification
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        for contract in [
            "Current task-table statuses and their start/completion records cover the accepted macOS scope.",
            "A macOS task MAY become DONE and satisfy its macOS successors without Ubuntu implementation/evidence.",
            "Current macOS TASK-023 MAY complete on that basis.",
        ] {
            if !specification.contains(contract) {
                return Err("macOS completion must not depend on deferred Ubuntu support");
            }
        }
        for marker in [
            "TASK012_QUALIFICATION_BOOTSTRAP: TEST_ONLY_OBSERVATIONS",
            "TASK012_PRODUCT_EVIDENCE_CONSTRUCTION: REVIEWED_MANIFEST_AND_FINAL_VALIDATION",
            "TASK012_FULL_HOSTILE_SUITE_REQUIRED_AT: COMPLETION_NOT_IMPLEMENTATION_START",
        ] {
            if proposal.lines().filter(|line| *line == marker).count() != 1 {
                return Err("qualification must separate observations from product eligibility");
            }
        }
        Ok(())
    }

    let root = workspace_root();
    let specification = fs::read_to_string(root.join("docs/spec/IMPLEMENTATION_SPEC.md")).unwrap();
    let proposal =
        fs::read_to_string(root.join("docs/proposals/TASK-012-GATE-PROPOSAL.md")).unwrap();
    validate(&specification, &proposal).unwrap();
    let invalid_scope = specification.replace(
        "A macOS task MAY become DONE",
        "A macOS task MUST wait for Ubuntu before becoming DONE",
    );
    assert_ne!(invalid_scope, specification);
    assert!(validate(&invalid_scope, &proposal).is_err());
    for (accepted, invalid) in [
        ("TEST_ONLY_OBSERVATIONS", "PRODUCT_ENFORCED_BYPASS"),
        ("REVIEWED_MANIFEST_AND_FINAL_VALIDATION", "MANIFEST_ONLY"),
        (
            "COMPLETION_NOT_IMPLEMENTATION_START",
            "IMPLEMENTATION_START",
        ),
    ] {
        let invalid_proposal = proposal.replace(accepted, invalid);
        assert_ne!(invalid_proposal, proposal);
        assert!(validate(&specification, &invalid_proposal).is_err());
    }
    let duplicate =
        format!("{proposal}\nTASK012_QUALIFICATION_BOOTSTRAP: TEST_ONLY_OBSERVATIONS\n");
    assert!(validate(&specification, &duplicate).is_err());
}

#[test]
fn builtin_delivery_preserves_scoped_dependencies_and_denial_boundaries() {
    fn validate(specification: &str) -> Result<(), &'static str> {
        for marker in [
            "BUILTIN_DELIVERY_SCOPE: MACOS_BUILTINS_FIRST",
            "BUILTIN_THIRD_PARTY_NATIVE: DEFERRED_DISABLED",
            "BUILTIN_NATIVE_RESOURCE_RISK: NOT_ACCEPTED_BY_SCOPE_DECISION",
            "BUILTIN_SCOPED_COMPLETION: MACHINE_CHECKED_BEFORE_CONSUMPTION",
        ] {
            if specification.lines().filter(|line| *line == marker).count() != 1 {
                return Err(
                    "built-in scope must not implicitly grant execution or risk acceptance",
                );
            }
        }
        let section = specification
            .split_once("### 0.7 Built-in-first macOS delivery\n")
            .ok_or("missing built-in scope")?
            .1
            .split_once("## Executive Summary")
            .ok_or("missing scope boundary")?
            .0;
        let mut actual = BTreeMap::new();
        for line in section.lines().filter(|line| line.starts_with("| ")) {
            let columns: Vec<_> = line.split('|').map(str::trim).collect();
            if columns.len() != 6 {
                return Err("malformed scoped dependency row");
            }
            if columns[1] == "Scope" {
                continue;
            }
            let required_boundary = match columns[1] {
                "BROKER_FOUNDATION" => {
                    "no IO, migrations, persisted leases/audit or product authority"
                }
                "BUILTIN_EXECUTION" => "qualification only, no product admission",
                "BROKER_PERSISTENCE" => "live Run-bound issuance waits for RUN_INTEGRATION",
                "FFMPEG_INTEGRATION" => "product Run admission waits for RUN_INTEGRATION",
                "RUN_INTEGRATION" => "real caller/Run/lease/audit composition",
                _ => "",
            };
            if !columns[4].contains(required_boundary) {
                return Err("scope must retain its effect and product-admission boundary");
            }
            if actual
                .insert(columns[1], (columns[2], columns[3]))
                .is_some()
            {
                return Err("duplicate scope");
            }
        }
        let expected = BTreeMap::from([
            ("PLAN_FOUNDATION", ("TASK-015", "TASK-009")),
            (
                "BROKER_FOUNDATION",
                (
                    "TASK-013",
                    "TASK-007, TASK-008, TASK-009, TASK-010, TASK-011",
                ),
            ),
            (
                "BUILTIN_EXECUTION",
                ("TASK-012", "TASK-011, BROKER_FOUNDATION"),
            ),
            (
                "BROKER_PERSISTENCE",
                ("TASK-013", "BROKER_FOUNDATION, BUILTIN_EXECUTION"),
            ),
            (
                "FFMPEG_INTEGRATION",
                ("TASK-014", "BROKER_PERSISTENCE, BUILTIN_EXECUTION"),
            ),
            (
                "RUN_INTEGRATION",
                (
                    "TASK-015",
                    "TASK-009, PLAN_FOUNDATION, BROKER_PERSISTENCE, FFMPEG_INTEGRATION",
                ),
            ),
            (
                "PROVIDER_INTEGRATION",
                (
                    "TASK-016, TASK-017, TASK-018, TASK-019, TASK-020",
                    "BROKER_PERSISTENCE, RUN_INTEGRATION",
                ),
            ),
            (
                "RELEASE",
                (
                    "TASK-023",
                    "All enabled scopes and their transitive prerequisites",
                ),
            ),
        ]);
        if actual != expected {
            return Err("scope dependencies differ from the accepted built-in roadmap");
        }
        Ok(())
    }

    let specification =
        fs::read_to_string(workspace_root().join("docs/spec/IMPLEMENTATION_SPEC.md")).unwrap();
    validate(&specification).unwrap();
    for (accepted, invalid) in [
        (
            "BUILTIN_THIRD_PARTY_NATIVE: DEFERRED_DISABLED",
            "BUILTIN_THIRD_PARTY_NATIVE: ENABLED",
        ),
        (
            "BUILTIN_NATIVE_RESOURCE_RISK: NOT_ACCEPTED_BY_SCOPE_DECISION",
            "BUILTIN_NATIVE_RESOURCE_RISK: ACCEPTED",
        ),
        (
            "BUILTIN_SCOPED_COMPLETION: MACHINE_CHECKED_BEFORE_CONSUMPTION",
            "BUILTIN_SCOPED_COMPLETION: PROSE_ONLY",
        ),
        (
            "| PLAN_FOUNDATION | TASK-015 | TASK-009 |",
            "| PLAN_FOUNDATION | TASK-015 | TASK-009, TASK-012 |",
        ),
        (
            "| FFMPEG_INTEGRATION | TASK-014 | BROKER_PERSISTENCE, BUILTIN_EXECUTION |",
            "| FFMPEG_INTEGRATION | TASK-014 | BROKER_PERSISTENCE |",
        ),
        (
            "| PROVIDER_INTEGRATION | TASK-016, TASK-017, TASK-018, TASK-019, TASK-020 | BROKER_PERSISTENCE, RUN_INTEGRATION |",
            "| PROVIDER_INTEGRATION | TASK-016, TASK-017, TASK-018, TASK-019, TASK-020 | NONE |",
        ),
        (
            "| BUILTIN_EXECUTION | TASK-012 | TASK-011, BROKER_FOUNDATION |",
            "| BUILTIN_EXECUTION | TASK-012 | TASK-011, BROKER_PERSISTENCE |",
        ),
        (
            "| BROKER_PERSISTENCE | TASK-013 | BROKER_FOUNDATION, BUILTIN_EXECUTION |",
            "| BROKER_PERSISTENCE | TASK-013 | BROKER_FOUNDATION |",
        ),
        (
            "| FFMPEG_INTEGRATION | TASK-014 | BROKER_PERSISTENCE, BUILTIN_EXECUTION |",
            "| FFMPEG_INTEGRATION | TASK-014 | BROKER_FOUNDATION, BUILTIN_EXECUTION |",
        ),
        (
            "no IO, migrations, persisted leases/audit or product authority",
            "persisted leases and product authority allowed",
        ),
        (
            "qualification only, no product admission",
            "product admission allowed before persistence",
        ),
        (
            "live Run-bound issuance waits for RUN_INTEGRATION",
            "live Run-bound issuance accepts synthetic Run identities",
        ),
    ] {
        let mutated = specification.replace(accepted, invalid);
        assert_ne!(mutated, specification);
        assert!(validate(&mutated).is_err());
    }
    let duplicate = specification.replace(
        "| PLAN_FOUNDATION | TASK-015 | TASK-009 |",
        "| PLAN_FOUNDATION | TASK-015 | TASK-009 | duplicate |\n| PLAN_FOUNDATION | TASK-015 | TASK-009 |",
    );
    assert!(validate(&duplicate).is_err());
}

#[test]
fn builtin_start_accounting_and_migrations_do_not_require_future_completion() {
    const STAGES: [&str; 3] = [
        "Before the first scoped start, define the accounting contract, file scope and negative-test obligations; the accounting implementation need not exist.",
        "Implement and test the accounting during the first scoped implementation.",
        "Pass the accounting checks before recording or consuming any scoped completion.",
    ];
    fn validate_stages(document: &str) -> Result<(), &'static str> {
        for stage in STAGES {
            if document
                .lines()
                .filter(|line| line.strip_prefix("- ") == Some(stage))
                .count()
                != 1
            {
                return Err("scoped accounting must separate definition, implementation and proof");
            }
        }
        let normalized = document.split_whitespace().collect::<Vec<_>>().join(" ");
        if normalized.contains("machine-checked scoped completion before its implementation start")
        {
            return Err("accounting implementation must not be a bootstrap prerequisite");
        }
        Ok(())
    }
    fn validate_migrations(specification: &str) -> Result<(), &'static str> {
        for (migration, contract) in [
            (
                "0003_plugin_packages",
                "BROKER_PERSISTENCE after BUILTIN_EXECUTION proves managed executable custody",
            ),
            ("0004_plugin_security", "BROKER_PERSISTENCE after 0003"),
            ("0005_runtime", "RUN_INTEGRATION after 0004"),
        ] {
            let prefix = format!("| `{migration}` |");
            let rows: Vec<_> = specification
                .lines()
                .filter(|line| line.starts_with(&prefix))
                .collect();
            if rows.len() != 1 || !rows[0].contains(contract) {
                return Err("migration must consume its scoped prerequisite in order");
            }
        }
        let normalized = specification
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if !normalized.contains(
            "their effectful TASK-013 dependency must consume BROKER_PERSISTENCE and, where Run binding is used, RUN_INTEGRATION, not the pure BROKER_FOUNDATION.",
        ) {
            return Err("effectful consumers must not substitute pure Broker contracts");
        }
        Ok(())
    }

    let root = workspace_root();
    for path in [
        "docs/spec/IMPLEMENTATION_SPEC.md",
        "docs/spec/IMPLEMENTATION_PLAN.md",
        "docs/spec/adr/ADR-0020-builtin-first-macos-delivery.md",
    ] {
        let document = fs::read_to_string(root.join(path)).unwrap();
        validate_stages(&document).unwrap_or_else(|error| panic!("{path}: {error}"));
        for stage in STAGES {
            let removed = document.replace(stage, "");
            assert_ne!(removed, document);
            assert!(validate_stages(&removed).is_err());
            assert!(validate_stages(&format!("{document}\n- {stage}\n")).is_err());
        }
        let premature = document.replace(
            "during the first scoped implementation.",
            "before the first scoped start.",
        );
        assert_ne!(premature, document);
        assert!(validate_stages(&premature).is_err());
        assert!(
            validate_stages(&format!(
                "{document}\nmachine-checked scoped completion before its implementation start"
            ))
            .is_err()
        );
    }

    let specification = fs::read_to_string(root.join("docs/spec/IMPLEMENTATION_SPEC.md")).unwrap();
    validate_migrations(&specification).unwrap();
    for (accepted, invalid) in [
        (
            "BROKER_PERSISTENCE after BUILTIN_EXECUTION",
            "BROKER_PERSISTENCE after full TASK-012 DONE",
        ),
        (
            "BROKER_PERSISTENCE after 0003",
            "BROKER_PERSISTENCE before 0003",
        ),
        ("RUN_INTEGRATION after 0004", "RUN_INTEGRATION before 0004"),
        (
            "their effectful TASK-013 dependency must consume BROKER_PERSISTENCE",
            "their effectful TASK-013 dependency may consume BROKER_FOUNDATION",
        ),
    ] {
        let mutated = specification.replace(accepted, invalid);
        assert_ne!(mutated, specification);
        assert!(validate_migrations(&mutated).is_err());
    }
}

#[test]
fn guixia_entry_routes_eight_topics_and_preserves_release_checks() {
    let entry = fs::read_to_string(workspace_root().join("AGENTS.md")).unwrap();
    let routes = entry
        .split_once("## 按任务取用 规夏")
        .unwrap()
        .1
        .split_once("### 首次命中时核验")
        .unwrap()
        .0;
    let expected = [
        "project-readme",
        "project-naming",
        "personal-attribution",
        "project-versioning",
        "development-workflow",
        "agent-collaboration",
        "git-workflow",
        "project-standard",
    ];
    assert_eq!(
        routes.lines().filter(|line| line.starts_with("- ")).count(),
        expected.len()
    );
    for name in expected {
        let path = format!("`docs/{name}.md`");
        assert_eq!(routes.matches(&path).count(), 1, "{name}");
    }
    for marker in [
        "未命中时跳过清单和正文",
        "同一任务只读一次清单",
        "只补读新命中项",
        "https://raw.githubusercontent.com/XiaTian-X/GuiXia/main/latest/manifest.json",
        "https://raw.githubusercontent.com/XiaTian-X/GuiXia/{source_commit}/{path}",
        "SHA-256",
        "摘要不符",
        "暂停受影响的写入",
        "主版本 1",
        "docs/templates/change-brief.md",
    ] {
        assert!(entry.contains(marker), "missing adoption rule: {marker}");
    }
    assert!(!entry.contains("docs/skill-maintenance.md"));
    assert_eq!(
        entry.lines().filter(|line| *line == "## 当前状态").count(),
        1,
        "preserve the status anchor linked from the project homepage"
    );
    assert!(
        entry.len() <= 32 * 1024,
        "entry exceeds the verified loading budget"
    );
}

fn expected_action(status: &str, broker: Option<&str>) -> Result<&'static str, &'static str> {
    if let Some(broker) = broker {
        if status != "DONE" {
            return Err("Broker requires completed review foundation");
        }
        return match broker {
            "IN_PROGRESS" => Ok("CURRENT_PROJECT_NEXT_ACTION: COMPLETE_BROKER_FOUNDATION"),
            "DONE" => Ok("CURRENT_PROJECT_NEXT_ACTION: DRAFT_REVIEWED_EXECUTION_PROFILE_GATE"),
            _ => Err("unknown Broker lifecycle"),
        };
    }
    match status {
        "IN_PROGRESS" => Ok("CURRENT_PROJECT_NEXT_ACTION: COMPLETE_REVIEWED_NATIVE_FOUNDATION"),
        "DONE" => Ok("CURRENT_PROJECT_NEXT_ACTION: DRAFT_BROKER_FOUNDATION_GATE"),
        _ => Err("unknown foundation lifecycle cannot select a next action"),
    }
}
const PLAN_ACTION: &str = "CURRENT_PROJECT_NEXT_ACTION: COMPLETE_PLAN_FOUNDATION";

fn selected_action(
    records: &BTreeMap<String, String>,
) -> Result<Option<&'static str>, &'static str> {
    let status = |key: &str| records.get(key).map(String::as_str);
    // Resolve all existing dependencies first. Planning cannot legitimize a
    // broken legacy state.
    let previous = match (
        status("reviewed_native_foundation.status"),
        status("broker_foundation.status"),
    ) {
        (None, None) => None,
        (Some(review), broker) => Some(expected_action(review, broker)?),
        _ => return Err("missing reviewed foundation"),
    };
    match status("plan_foundation.status") {
        None | Some("DONE") => Ok(previous),
        Some("IN_PROGRESS") => Ok(Some(PLAN_ACTION)),
        _ => Err("invalid plan lifecycle"),
    }
}

fn validate_action(document: &str, action: &str) -> Result<(), &'static str> {
    let actions: Vec<_> = document
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with("CURRENT_PROJECT_NEXT_ACTION:"))
        .collect();
    if actions != [action] {
        return Err("route documents must name one consistent current bounded action");
    }
    if document.matches("<a id=\"current-action\"></a>").count() != 1 {
        return Err("expected a unique current-action target");
    }
    Ok(())
}

#[test]
fn current_next_action_is_consistent_across_route_documents() {
    const STALE_ROUTES: &[&str] = &[
        "TASK012_NEXT_ACTION: INDEPENDENT_REVIEW_AND_EXPLICIT_ACCEPTANCE",
        "这是当前重点",
        "Next work should resolve backend feasibility",
        "在新选择接受前",
        "否则先取得产品范围/替代架构",
        "接受此方向前须一次性确定",
        "## 20. Current next action",
        "当前行动是起草 TASK-015",
        "下一步是 TASK-015 的纯",
        "The immediate next action is drafting",
        "Next is drafting BROKER_FOUNDATION",
        "the next action is the non-executing BROKER_FOUNDATION",
        "当前应起草 TASK-015",
        "下一步起草 BROKER_FOUNDATION",
        "## 9. 当前下一步",
    ];
    fn validate_at(document: &str, status: &str, broker: Option<&str>) -> Result<(), &'static str> {
        validate_action(document, expected_action(status, broker)?)
    }

    fn validate_route(document: &str, link: Option<&str>) -> Result<(), &'static str> {
        if let Some(link) = link
            && (document.matches(link).count() != 1
                || document.matches("[当前行动](").count() != 1
                || document.contains("CURRENT_PROJECT_NEXT_ACTION:"))
        {
            return Err("expected one reference to the plan and no local action declaration");
        }
        for (document_identity, status_prefix, accepted_status) in [
            (
                "# ADR-0020: Built-in-first macOS delivery",
                "- Status:",
                "- Status: ACCEPTED",
            ),
            (
                "# ADR-0021: Reviewed native plugin admission",
                "- Status:",
                "- Status: ACCEPTED",
            ),
            (
                "title: \"TASK-012 macOS 后端可行性与开发路径分析\"",
                "status:",
                "status: \"NATIVE_CANDIDATE_DEFERRED_BUILTIN_DIRECTION_ACCEPTED\"",
            ),
        ] {
            if document.contains(document_identity) {
                let statuses: Vec<_> = document
                    .lines()
                    .map(str::trim)
                    .filter(|line| line.starts_with(status_prefix))
                    .collect();
                if statuses != [accepted_status] {
                    return Err("accepted built-in direction must not revert to a pending choice");
                }
            }
        }
        let normalized = document
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();
        if STALE_ROUTES
            .iter()
            .any(|stale| normalized.contains(&stale.to_lowercase()))
        {
            return Err(
                "stale routing or implicit product authorization must not override bounded research",
            );
        }
        Ok(())
    }

    let root = workspace_root();
    let records = lifecycle::parse(
        &fs::read_to_string(root.join("docs/spec/task-lifecycle-records.toml")).unwrap(),
    )
    .unwrap();
    let action = selected_action(&records).unwrap().expect("live action");
    let path = "docs/spec/IMPLEMENTATION_PLAN.md";
    let document = fs::read_to_string(root.join(path)).unwrap();
    let history = fs::read_to_string(root.join("docs/proposals/REVIEWED-EXECUTION-HISTORY.md"))
        .expect("retained qualification history");
    assert!(!history.contains("CURRENT_PROJECT_NEXT_ACTION:"));
    assert!(history.contains("Current scoped completion (2026-09-21)"));
    assert!(history.contains("Foundation completion (2026-09-20)"));
    let validate = |text: &str| validate_action(text, action);
    assert!(validate(&document.replace("id=\"current-action\"", "id=\"obsolete\"")).is_err());
    validate(&document).unwrap();
    assert!(validate(&document.replace(action, "")).is_err(), "{path}");
    assert!(
        validate(&format!("{document}\n{action}\n")).is_err(),
        "{path}"
    );
    for wrong_action in [
        "REVIEW_TASK012_NATIVE",
        "IMPLEMENT_TASK015_PRODUCTION",
        "CHOOSE_BUILTIN_DIRECTION",
        "DRAFT_TASK015_PLAN_FOUNDATION",
        "IMPLEMENT_TASK012_PRODUCTION",
        "EXECUTE_NATIVE_R0B_FEASIBILITY",
        "IMPLEMENT_BROKER_FOUNDATION",
        "IMPLEMENT_REVIEWED_NATIVE_EXECUTION",
    ] {
        let mutated = document.replace(
            action,
            &format!("CURRENT_PROJECT_NEXT_ACTION: {wrong_action}"),
        );
        assert_ne!(mutated, document);
        assert!(validate(&mutated).is_err(), "{path}: {wrong_action}");
    }
    for (state, other_state) in [("IN_PROGRESS", "DONE"), ("DONE", "IN_PROGRESS")] {
        let candidate = document.replace(action, expected_action(state, None).unwrap());
        validate_at(&candidate, state, None).unwrap();
        assert!(
            validate_at(&candidate, other_state, None).is_err(),
            "{path}"
        );
        assert!(validate_at(&candidate, "UNKNOWN", None).is_err(), "{path}");
        let candidate = document.replace(action, expected_action("DONE", Some(state)).unwrap());
        validate_at(&candidate, "DONE", Some(state)).unwrap();
        assert!(validate_at(&candidate, "DONE", Some(other_state)).is_err());
        assert!(validate_at(&candidate, "IN_PROGRESS", Some(state)).is_err());
        assert!(validate_at(&candidate, "DONE", Some("UNKNOWN")).is_err());
        assert!(validate_at(&candidate, "DONE", None).is_err());
    }

    for path in [
        "AGENTS.md",
        "docs/spec/IMPLEMENTATION_SPEC.md",
        "docs/spec/DECISIONS.md",
        "docs/spec/IMPLEMENTATION_REVIEW.md",
        "docs/spec/IMPLEMENTATION_PLAN.md",
        "docs/spec/PROJECT_INTAKE_REPORT.md",
        "docs/spec/adr/ADR-0020-builtin-first-macos-delivery.md",
        "docs/proposals/TASK-012-GATE-PROPOSAL.md",
        "docs/proposals/DUAL-EDITION-DEVELOPMENT-PLAN.md",
        "docs/proposals/TASK-012-MACOS-FEASIBILITY.md",
        "docs/proposals/MACOS-NATIVE-SUPPORT-DEVELOPMENT-PLAN.md",
        "docs/proposals/MACOS-NATIVE-R0-RESEARCH-DESIGN.md",
        "docs/proposals/MACOS-NATIVE-R0B-001.md",
        "docs/proposals/MACOS-NATIVE-R0B-002.md",
        "docs/proposals/MACOS-NATIVE-EXECUTION-BOUNDARY-COMPARISON.md",
        "docs/spec/adr/ADR-0021-reviewed-native-plugin-admission.md",
        "docs/proposals/REVIEWED-NATIVE-PLUGIN-DEVELOPMENT-PLAN.md",
    ] {
        let document = fs::read_to_string(root.join(path)).unwrap();
        assert!(document.contains("REVIEWED-EXECUTION-HISTORY.md"), "{path}");
        let link = match path {
            "docs/spec/IMPLEMENTATION_PLAN.md" => None,
            "AGENTS.md" => Some("[当前行动](docs/spec/IMPLEMENTATION_PLAN.md#current-action)"),
            p if p.starts_with("docs/spec/adr/") => {
                Some("[当前行动](../IMPLEMENTATION_PLAN.md#current-action)")
            }
            p if p.starts_with("docs/proposals/") => {
                Some("[当前行动](../spec/IMPLEMENTATION_PLAN.md#current-action)")
            }
            _ => Some("[当前行动](IMPLEMENTATION_PLAN.md#current-action)"),
        };
        let validate = |text: &str| validate_route(text, link);
        validate(&document).unwrap_or_else(|error| panic!("{path}: {error}"));
        if let Some(link) = link {
            assert!(validate(&document.replace(link, "")).is_err(), "{path}");
            assert!(
                validate(&document.replace("#current-action", "#stale")).is_err(),
                "{path}"
            );
            assert!(validate(&format!("{document}\n{link}")).is_err(), "{path}");
            assert!(
                validate(&format!("{document}\n{action}")).is_err(),
                "{path}"
            );
        }
        // Keep the correct top-level route and reintroduce each stale body
        // instruction: a header alone must not hide a conflicting next action.
        for stale in STALE_ROUTES {
            assert!(
                validate(&format!("{document}\n{stale}\n")).is_err(),
                "{path}: {stale}"
            );
        }
        for accepted_status in [
            "- Status: ACCEPTED",
            "status: \"NATIVE_CANDIDATE_DEFERRED_BUILTIN_DIRECTION_ACCEPTED\"",
        ] {
            if document.contains(accepted_status) {
                let pending = document.replace(accepted_status, "status: \"DIRECTION_PENDING\"");
                assert_ne!(pending, document);
                assert!(validate(&pending).is_err(), "{path}: pending direction");
                assert!(validate(&format!("{document}\n{accepted_status}\n")).is_err());
            }
        }
    }

    let proposal =
        fs::read_to_string(root.join("docs/proposals/TASK-012-GATE-PROPOSAL.md")).unwrap();
    assert_eq!(
        proposal
            .lines()
            .filter(|line| *line == "TASK012_NEXT_ACTION: DEFERRED_REOPEN_ONLY_WITH_NEW_EVIDENCE")
            .count(),
        1
    );
    let specification = fs::read_to_string(root.join("docs/spec/IMPLEMENTATION_SPEC.md")).unwrap();
    let normalized = specification
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(normalized.contains("The start gate MUST choose exactly one output contract: a non-runnable plan candidate, or a canonical ExecutionPlan resolved from an explicit typed catalog."));
    assert!(normalized.contains(
        "candidate-only output must be a distinct type, not a partially populated ExecutionPlan."
    ));
    assert!(normalized.contains("placeholders or invented digests are forbidden."));
}

fn validate_plan_scope(record: &str, specification: &str, plan: &str) -> Result<(), String> {
    let parsed = lifecycle::parse(record)?;
    if !parsed.contains_key("plan_foundation.status") {
        return Err("legacy records cannot claim the planning scope".into());
    }
    if let Some(action) = selected_action(&parsed)? {
        validate_action(plan, action)?;
    } else if plan.contains("CURRENT_PROJECT_NEXT_ACTION:") {
        return Err("no earlier action to resume".into());
    }
    // A DONE word in a dependency column or a historical paragraph is not a
    // completion record. The pure scope cannot complete the runtime task.
    let table = plan
        .split_once("## 5. Task traceability and order\n")
        .and_then(|(_, tail)| tail.split_once("\n### "))
        .ok_or("missing task table")?
        .0;
    for (task, state) in [("TASK-009", "DONE"), ("TASK-015", "PENDING")] {
        let prefix = format!("| `{task}` ");
        let mut rows = table.lines().filter(|line| line.starts_with(&prefix));
        let status = rows
            .next()
            .and_then(|line| line.split('|').nth(2))
            .map(str::trim);
        if status != Some(format!("`{state}`").as_str()) || rows.next().is_some() {
            return Err(format!("missing or inconsistent planning task {task}"));
        }
    }
    let prerequisite = specification
        .lines()
        .filter(|line| line.starts_with("TASK009_LIFECYCLE:"))
        .collect::<Vec<_>>();
    if prerequisite != ["TASK009_LIFECYCLE: DONE"]
        || !specification.contains("| PLAN_FOUNDATION | TASK-015 | TASK-009 |")
    {
        return Err("missing planning prerequisite".into());
    }
    let startup_row = |field: &str| {
        let mut rows = plan.lines().filter(|line| line.starts_with(field));
        let value = rows.next().ok_or("missing planning start record")?;
        if rows.next().is_some() {
            return Err("ambiguous planning start record");
        }
        Ok(value)
    };
    if startup_row("| 作用域与前置 |")?
        != "| 作用域与前置 | macOS，PLAN_FOUNDATION，TASK-015，TASK-009 DONE，PLAN_FOUNDATION_ONLY，产品权限 NONE |"
    {
        return Err("planning start authority changed".into());
    }
    let trace = extract_ids(startup_row("| 追踪 |")?);
    let tests = extract_ids(startup_row("| 必验 |")?);
    if trace
        != [
            "FUNC-005", "REQ-006", "SEC-017", "CFG-003", "AC-112", "AC-113", "AC-114",
        ]
        || tests.len() != 3
    {
        return Err("planning start IDs changed".into());
    }
    for (acceptance, key, package, target, name) in [
        (
            "AC-112",
            "test_input",
            "mengxia-domain",
            "plan_candidate",
            "validate_inputs",
        ),
        (
            "AC-113",
            "test_graph",
            "mengxia-domain",
            "plan_candidate",
            "deterministic_graph",
        ),
        (
            "AC-114",
            "accounting_test",
            "mengxia-testkit",
            "document_traceability",
            "plan_foundation_accounting_is_closed",
        ),
    ] {
        let id = &parsed[&format!("plan_foundation.{key}")];
        let command = format!(
            "`cargo test --locked --offline -p {package} --test {target} {name} -- --exact`"
        );
        let prefix = format!("| `{id}` | {acceptance},");
        if specification
            .lines()
            .filter(|line| *line == acceptance)
            .count()
            != 1
            || specification
                .lines()
                .filter(|line| line.starts_with(&prefix) && line.contains(&command))
                .count()
                != 1
            || !tests.contains(id)
        {
            return Err(format!("missing planning obligation {id}"));
        }
    }
    Ok(())
}

#[test]
fn plan_foundation_accounting_is_closed() {
    const HEADER: &str = "[plan_foundation]\n";
    let root = workspace_root();
    let read = |path: &str| fs::read_to_string(root.join(path)).unwrap();
    let live = read("docs/spec/task-lifecycle-records.toml");
    let plan = read("docs/spec/IMPLEMENTATION_PLAN.md");
    let spec = read("docs/spec/IMPLEMENTATION_SPEC.md");
    let proposal = read("docs/proposals/TASK-015-PLAN-FOUNDATION.md");
    validate_plan_scope(&live, &spec, &plan).unwrap();
    let recorded = lifecycle::parse(&live).unwrap();
    assert_eq!(recorded["broker_foundation.status"], "DONE");
    let (base, _) = live.split_once(HEADER).unwrap();
    let progress = proposal
        .split_once("```toml\n")
        .unwrap()
        .1
        .split_once("```")
        .unwrap()
        .0;
    assert!(progress.starts_with(HEADER));
    assert!(proposal.contains("v0.1.1 · macOS · PLAN_FOUNDATION · ACCEPTED"));
    assert_eq!(
        proposal
            .matches("[当前行动](../spec/IMPLEMENTATION_PLAN.md#current-action)")
            .count(),
        1
    );
    assert!(!proposal.contains("CURRENT_PROJECT_NEXT_ACTION:"));
    let action = selected_action(&recorded).unwrap().expect("live action");
    let started = plan.replace(action, PLAN_ACTION);
    let scoped = |section: &str| format!("{base}{section}");
    // Mutate only the appended section, never a same-named field in prior sections.
    let change = |section: &str, key: &str, value: &str| {
        let prefix = format!("{key} = ");
        let line = section
            .lines()
            .find(|line| line.starts_with(&prefix))
            .unwrap();
        section.replacen(line, &format!("{prefix}\"{value}\""), 1)
    };
    let mut done = progress.to_owned();
    for (key, value) in [
        ("status", "DONE"),
        ("authority", "NONE"),
        ("local_evidence", "LOCAL_PASS"),
        ("pr_head", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
        ("main_head", "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"),
        ("pr_run", "101"),
        ("main_run", "102"),
    ] {
        done = change(&done, key, value);
    }
    // Synthetic values above exercise syntax only. No fixture is evidence.
    let (reviewed_only, _) = base.split_once("[broker_foundation]").unwrap();
    let (maintenance, _) = reviewed_only
        .split_once("[reviewed_native_foundation]")
        .unwrap();
    let standalone = format!("{maintenance}{progress}");
    validate_plan_scope(&standalone, &spec, &started).unwrap();
    assert_eq!(
        selected_action(&lifecycle::parse(&standalone).unwrap()),
        Ok(Some(PLAN_ACTION))
    );
    let completed = format!("{maintenance}{done}");
    assert_eq!(
        selected_action(&lifecycle::parse(&completed).unwrap()),
        Ok(None)
    );
    validate_plan_scope(&completed, &spec, &started.replace(PLAN_ACTION, "")).unwrap();
    assert!(validate_plan_scope(&completed, &spec, &started).is_err());
    for legacy in [reviewed_only, base] {
        let original = lifecycle::parse(legacy).unwrap();
        let prior_action = selected_action(&original).unwrap().expect("reviewed route");
        let previous = plan.replace(action, prior_action);
        validate_action(&previous, prior_action).unwrap();
        assert!(validate_plan_scope(legacy, &spec, &previous).is_err());
        for (section, expected, wrong) in [
            (progress, &started, &previous),
            (&done, &previous, &started),
        ] {
            let combined = format!("{legacy}{section}");
            validate_plan_scope(&combined, &spec, expected).unwrap();
            let values = lifecycle::parse(&combined).unwrap();
            for (key, value) in &original {
                assert_eq!(&values[key], value);
            }
            assert!(validate_plan_scope(&combined, &spec, wrong).is_err());
            assert!(
                validate_plan_scope(&combined, &spec, &format!("{expected}\n{prior_action}"))
                    .is_err()
            );
            for (task, state, invalid) in [
                ("TASK-009", "DONE", "PENDING"),
                ("TASK-015", "PENDING", "DONE"),
            ] {
                let row = expected
                    .lines()
                    .find(|line| line.starts_with(&format!("| `{task}` ")))
                    .unwrap();
                for changed in [
                    String::new(),
                    row.replace(&format!("`{state}`"), invalid),
                    format!("{row}\n{row}"),
                ] {
                    assert!(
                        validate_plan_scope(&combined, &spec, &expected.replace(row, &changed))
                            .is_err()
                    );
                }
            }
        }
    }
    for section in [progress, done.as_str()] {
        for line in section.lines().filter(|l| l.contains('=')) {
            let key = line.split_once('=').unwrap().0.trim();
            for bad in [
                section.replacen(line, "", 1),
                format!("{section}{line}\n"),
                change(section, key, "X"),
            ] {
                assert!(lifecycle::parse(&scoped(&bad)).is_err(), "{line}");
            }
        }
        for bad in [
            format!("{section}{base}"),
            format!("{base}{section}{section}"),
            format!("{base}{section}launch = \"YES\"\n"),
            format!("{base}{section}# 非 ASCII"),
            format!("{base}{section}#{}", "x".repeat(4096)),
            scoped(section).replace(
                "reviewed_foundation = \"DONE\"",
                "reviewed_foundation = \"PENDING\"",
            ),
            format!("{base}[reviewed_execution_mechanism]\n{section}"),
            scoped(section).replace("BROKER_FOUNDATION\"", "BROKER_UNVERIFIED\""),
        ] {
            assert!(lifecycle::parse(&bad).is_err());
        }
    }
    for (key, invalid) in [
        ("status", "DONE"),
        ("owner", "TASK-012"),
        ("authority", "BROKER_FOUNDATION_ONLY"),
        ("product_authority", "PLAN_FOUNDATION_ONLY"),
        ("parent_completion", "DONE"),
        ("output", "EXECUTION_PLAN"),
        ("task009", "PENDING"),
        ("local_evidence", "LOCAL_PASS"),
        ("pr_run", "1"),
        ("main_head", "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"),
    ] {
        assert!(lifecycle::parse(&scoped(&change(progress, key, invalid))).is_err());
    }
    for (key, bad) in [
        ("authority", "PLAN_FOUNDATION_ONLY"),
        ("local_evidence", "PENDING"),
        ("pr_head", "0000000000000000000000000000000000000000"),
        ("main_head", "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"),
        ("main_head", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
        ("pr_run", "102"),
        ("main_run", "0"),
        ("main_run", "0123"),
        ("pr_run", "18446744073709551616"),
    ] {
        assert!(lifecycle::parse(&scoped(&change(&done, key, bad))).is_err());
    }
    for (other, evidence) in lifecycle::parse(base).unwrap() {
        if evidence == "PENDING" {
            continue;
        }
        for key in ["pr_head", "main_head", "pr_run", "main_run"] {
            if other.ends_with(key.split_once('_').unwrap().1) {
                assert!(
                    lifecycle::parse(&scoped(&change(&done, key, &evidence))).is_err(),
                    "{other}"
                );
            }
        }
    }
    for marker in [
        "TASK009_LIFECYCLE: DONE",
        "| PLAN_FOUNDATION | TASK-015 | TASK-009 |",
        "plan_candidate validate_inputs -- --exact",
        "plan_candidate deterministic_graph -- --exact",
        "document_traceability plan_foundation_accounting_is_closed -- --exact",
    ] {
        assert!(
            validate_plan_scope(&live, &spec.replace(marker, ""), &plan).is_err(),
            "{marker}"
        );
    }
    for marker in [
        "PLAN_FOUNDATION_ONLY",
        "FUNC-005",
        "TEST-PLAN-INPUT-001",
        "AC-114",
    ] {
        assert!(
            validate_plan_scope(&live, &spec, &plan.replace(marker, "")).is_err(),
            "{marker}"
        );
    }

    let module = read("crates/mengxia-domain/src/plan.rs");
    let lib = read("crates/mengxia-domain/src/lib.rs");
    let tests = read("crates/mengxia-domain/tests/plan_candidate.rs");
    assert!(!tests.contains("#[ignore"));
    for name in ["validate_inputs", "deterministic_graph"] {
        assert_eq!(tests.matches(&format!("#[test]\nfn {name}()")).count(), 1);
    }
    check_plan_boundary(&module, &lib);
}

// A narrow source regression check complements the dependency graph, API
// compilation checks and review. It is not a general parser or an IO sandbox.
fn check_plan_boundary(module: &str, lib: &str) {
    fn validate(source: &str, lib: &str) -> Result<(), &'static str> {
        let code = source
            .lines()
            .map(|line| line.split("//").next().unwrap())
            .collect::<Vec<_>>()
            .join("\n");
        let mut compact = code
            .split_whitespace()
            .collect::<String>()
            .replace(",};", "};");
        let imports = [
            "usestd::collections::{BTreeMap,BTreeSet};",
            "usestd::fmt;",
            "usemengxia_types::Id;",
            "usecrate::{Asset,AssetRevision,ContentKind,Project,ProjectSpecRevision,WorkItem,WorkRevision};",
        ];
        let words = code
            .split(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_'))
            .collect::<Vec<_>>();
        if words.iter().filter(|&&word| word == "use").count() != imports.len() {
            return Err("unapproved planning import");
        }
        for import in imports {
            if !compact.contains(import) {
                return Err("unexpected planning dependency");
            }
            compact = compact.replacen(import, "", 1);
        }
        let body = compact
            .replace("implstd::error::ErrorforPlanError{}", "")
            .replacen("macro_rules!redacted_debug{", "", 1);
        for denied in [
            "std::",
            "crate::",
            "super::",
            "mengxia_",
            "extern",
            "pub(",
            "pubuse",
            "pubasync",
            "pubconst",
            "pubtype",
            "pubstatic",
            "implFrom<",
            "implInto<",
            "implTryFrom<",
            "implTryInto<",
            "include!",
            "include_bytes!",
            "include_str!",
            "println!",
            "eprint!",
            "print!",
            "dbg!",
            "env!",
            "thread_local!",
            "macro_rules!",
            "&mutself",
            "->&mut",
            "try_new(",
            "from_bytes(",
        ] {
            if body.contains(denied) {
                return Err("unexpected planning call, dependency or authority");
            }
        }
        for denied in [
            "unsafe",
            "static",
            "mod",
            "ExecutionPlan",
            "Run",
            "CapabilityLease",
            "DerefMut",
            "AsMut",
        ] {
            if words.contains(&denied) {
                return Err("unexpected runtime or mutable planning state");
            }
        }
        for name in ["PlanCandidate", "PlannedStep", "PlannedCapability"] {
            let fields = compact
                .split_once(&format!("pubstruct{name}{{"))
                .and_then(|(_, tail)| tail.split_once('}'))
                .ok_or("missing snapshot")?
                .0;
            if fields.contains("pub") {
                return Err("public snapshot field");
            }
        }
        let mut public = compact
            .split("pubfn")
            .skip(1)
            .map(|tail| tail.split('(').next().unwrap())
            .collect::<Vec<_>>();
        public.sort_unstable();
        if public
            != [
                "assets",
                "bindings",
                "build",
                "capabilities",
                "capability",
                "dependencies",
                "format_version",
                "id",
                "inputs",
                "outputs",
                "parameters",
                "parameters",
                "recipe",
                "spec",
                "steps",
                "work",
            ]
            || !compact.contains("pubfnbuild(input:PlanInput<'_>)->Result<Self,PlanError>")
        {
            return Err("unexpected planning entry point");
        }
        let exports = lib.split_whitespace().collect::<String>();
        if !exports.contains("modplan;")
            || exports.matches("pubuseplan::").count() != 1
            || !exports.contains("pubuseplan::{AssetFact,BindingSource,CapabilityInput,ParameterSpec,ParameterValue,PlanCandidate,PlanError,PlanInput,PlannedCapability,PlannedSource,PlannedStep,ProjectSpecFact,Recipe,RecipeFact,RecipeRevision,RecipeStep,StepInput,WorkFact,};")
        {
            return Err("planning exports changed");
        }
        Ok(())
    }
    validate(module, lib).unwrap();
    for extra in [
        "use std::fs as filesystem;",
        "fn hidden() { std :: process :: id(); }",
        "fn connect() { std::net::TcpStream::connect(addr); }",
        "Id::<Recipe>::try_new();",
        "std::time::SystemTime::now();",
        "impl From<PlanCandidate> for Runnable {}",
        "pub fn grant() {}",
        "pub fn execute(&self) {}",
        "static SHARED: u64 = 1;",
    ] {
        assert!(
            validate(&format!("{module}\n{extra}"), lib).is_err(),
            "{extra}"
        );
    }
    for name in ["PlanCandidate", "PlannedStep", "PlannedCapability"] {
        let marker = format!("pub struct {name} {{");
        let bad = module.replace(&marker, &format!("{marker} pub granted: bool,"));
        assert!(validate(&bad, lib).is_err(), "{name}");
    }
    assert!(validate(module, &format!("{lib}\npub use plan::*;")).is_err());
}

#[test]
fn reviewed_native_direction_preserves_admission_and_residual_risk_boundaries() {
    const CONTRACTS: &[(&str, &str)] = &[
        ("REVIEWED_NATIVE_DECISION", "ACCEPTED"),
        ("REVIEWED_NATIVE_PRODUCT_AUTHORITY", "NONE"),
        (
            "REVIEWED_NATIVE_ADMISSION",
            "EXACT_ARTIFACT_AND_DEPENDENCY_CLOSURE",
        ),
        ("REVIEWED_NATIVE_MEMORY", "MONITORED_NOT_HARD_ENFORCED"),
        ("REVIEWED_NATIVE_UNKNOWN_PACKAGE", "DENY"),
        ("REVIEWED_NATIVE_SECRET_ACCESS", "BROKER_ONLY"),
        (
            "REVIEWED_NATIVE_REVOCATION",
            "RECHECK_BEFORE_LAUNCH_AND_AT_BROKER_SINK",
        ),
        ("REVIEWED_NATIVE_STRICT_EVIDENCE", "NOT_INHERITED"),
    ];
    fn validate(document: &str) -> Result<(), &'static str> {
        for &(key, expected) in CONTRACTS {
            let prefix = format!("{key}:");
            let values: Vec<_> = document
                .lines()
                .map(str::trim)
                .filter_map(|line| line.strip_prefix(&prefix).map(str::trim))
                .collect();
            if values != [expected] {
                return Err(
                    "reviewed profile must retain exactly one accepted boundary per dimension",
                );
            }
        }
        Ok(())
    }

    let root = workspace_root();
    for path in [
        "docs/spec/IMPLEMENTATION_SPEC.md",
        "docs/spec/adr/ADR-0021-reviewed-native-plugin-admission.md",
        "docs/proposals/REVIEWED-NATIVE-PLUGIN-DEVELOPMENT-PLAN.md",
    ] {
        let document = fs::read_to_string(root.join(path)).unwrap();
        validate(&document).unwrap_or_else(|error| panic!("{path}: {error}"));
        for &(key, expected) in CONTRACTS {
            let marker = format!("{key}: {expected}");
            let removed = document.replace(&marker, "");
            assert_ne!(removed, document);
            assert!(validate(&removed).is_err(), "{path}: {key} missing");
            assert!(validate(&format!("{document}\n{marker}\n")).is_err());
            // Retain the key: detect a weakened value, not just a missing marker.
            let weakened = document.replace(&marker, &format!("{key}: BYPASS"));
            assert_ne!(weakened, document);
            assert!(validate(&weakened).is_err(), "{path}: {key} weakened");
        }
    }

    fn validate_scope(specification: &str, proposal: &str) -> Result<(), &'static str> {
        // New profile evidence must not silently rewrite the old strict criterion.
        if !specification.contains(
            "AC-020\nGiven a third-party Native Plugin and no fully enforced sandbox backend\nWhen activation is requested\nThen activation fails with SANDBOX_UNAVAILABLE\nAnd no unsandboxed process is launched\nAnd a SecurityAuditEvent is recorded."
        ) {
            return Err("legacy strict acceptance must retain its original meaning");
        }
        for contract in [
            "AC-020 remains applicable to strict/unknown requests;",
            "the new\nprofile cannot claim its PASS or inherit AC-021/AC-022.",
            "Other resource/enforcement gaps\nare not automatically waived.",
            "Snapshot lifetime,\nrollback handling and response bounds require acceptance before product admission.",
        ] {
            if !specification.contains(contract) {
                return Err("reviewed exception must have explicit applicability and limits");
            }
        }
        let authority = if proposal.contains("REVIEWED_NATIVE_FOUNDATION_LIFECYCLE: IN_PROGRESS") {
            "REVIEWED_NATIVE_FOUNDATION_ONLY"
        } else if proposal.contains("REVIEWED_NATIVE_FOUNDATION_LIFECYCLE: DONE") {
            "NONE"
        } else {
            return Err("foundation lifecycle must be explicit");
        };
        for marker in [
            "REVIEWED_NATIVE_FOUNDATION_GATE: ACCEPTED".to_owned(),
            format!("REVIEWED_NATIVE_FOUNDATION_AUTHORITY: {authority}"),
        ] {
            if proposal.lines().filter(|line| *line == marker).count() != 1 {
                return Err("foundation authority must match its scoped lifecycle");
            }
        }
        for contract in [
            "ReviewEligibilityCandidate",
            "固定大小输入意味着 O(1) 空间/工作量",
            "不是\nInstalledGrant、CapabilityLease、PluginTrustDecision、SandboxEvidence 或可执行权",
            "不终验这些产品准入 AC",
            "crates/mengxia-testkit/tests/support/lifecycle.rs",
            "docs/spec/task-lifecycle-records.toml",
        ] {
            if !proposal.contains(contract) {
                return Err(
                    "pure foundation must preserve non-authority output and scoped accounting",
                );
            }
        }
        Ok(())
    }
    let specification = fs::read_to_string(root.join("docs/spec/IMPLEMENTATION_SPEC.md")).unwrap();
    let proposal =
        fs::read_to_string(root.join("docs/proposals/REVIEWED-NATIVE-PLUGIN-DEVELOPMENT-PLAN.md"))
            .unwrap();
    validate_scope(&specification, &proposal).unwrap();
    for (accepted, invalid) in [
        (
            "AC-020\nGiven a third-party Native Plugin",
            "AC-020\nGiven only an unreviewed Plugin",
        ),
        (
            "Other resource/enforcement gaps\nare not automatically waived.",
            "Other gaps are waived.",
        ),
        (
            "the new\nprofile cannot claim its PASS or inherit AC-021/AC-022.",
            "Reviewed inherits strict PASS.",
        ),
    ] {
        let changed = specification.replace(accepted, invalid);
        assert_ne!(changed, specification);
        assert!(validate_scope(&changed, &proposal).is_err());
    }
    // Exercise every mutation with either live lifecycle. Completing this scope
    // must not turn the authority mutation into a no-op requiring a code edit.
    let completed = proposal
        .replace(
            "REVIEWED_NATIVE_FOUNDATION_LIFECYCLE: IN_PROGRESS",
            "REVIEWED_NATIVE_FOUNDATION_LIFECYCLE: DONE",
        )
        .replace(
            "REVIEWED_NATIVE_FOUNDATION_AUTHORITY: REVIEWED_NATIVE_FOUNDATION_ONLY",
            "REVIEWED_NATIVE_FOUNDATION_AUTHORITY: NONE",
        );
    let in_progress = completed
        .replace(
            "REVIEWED_NATIVE_FOUNDATION_LIFECYCLE: DONE",
            "REVIEWED_NATIVE_FOUNDATION_LIFECYCLE: IN_PROGRESS",
        )
        .replace(
            "REVIEWED_NATIVE_FOUNDATION_AUTHORITY: NONE",
            "REVIEWED_NATIVE_FOUNDATION_AUTHORITY: REVIEWED_NATIVE_FOUNDATION_ONLY",
        );
    for proposal in [&in_progress, &completed] {
        validate_scope(&specification, proposal).unwrap();
        let authority = proposal
            .lines()
            .find(|line| line.starts_with("REVIEWED_NATIVE_FOUNDATION_AUTHORITY:"))
            .unwrap();
        for (accepted, invalid) in [
            (authority, "REVIEWED_NATIVE_FOUNDATION_AUTHORITY: PRODUCT"),
            ("ReviewEligibilityCandidate", "ExecutableGrant"),
            ("不终验这些产品准入 AC", "终验这些产品准入 AC"),
            (
                "crates/mengxia-testkit/tests/support/lifecycle.rs",
                "prose-only accounting",
            ),
        ] {
            let changed = proposal.replace(accepted, invalid);
            assert_ne!(&changed, proposal);
            assert!(validate_scope(&specification, &changed).is_err());
        }
    }
}

#[test]
fn reviewed_foundation_accounting_requires_dependencies_and_its_own_evidence() {
    fn progress_fixture(record: &str) -> String {
        let parsed = lifecycle::parse(record).unwrap();
        let (prefix, section) = record.split_once("[reviewed_native_foundation]\n").unwrap();
        let mut section = section.to_owned();
        for (key, expected) in [
            ("status", "IN_PROGRESS"),
            ("authority", "REVIEWED_NATIVE_FOUNDATION_ONLY"),
            ("local_evidence", "PENDING"),
            ("pr_head", "PENDING"),
            ("pr_run", "PENDING"),
            ("main_head", "PENDING"),
            ("main_run", "PENDING"),
        ] {
            let current = &parsed[&format!("reviewed_native_foundation.{key}")];
            let original = format!("{key} = \"{current}\"");
            let replacement = format!("{key} = \"{expected}\"");
            section = section
                .lines()
                .map(|line| {
                    if line.trim() == original {
                        replacement.as_str()
                    } else {
                        line
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            section.push('\n');
        }
        format!("{prefix}[reviewed_native_foundation]\n{section}")
    }

    fn validate(record: &str, spec: &str, proposal: &str) -> Result<(), String> {
        let parsed = lifecycle::parse(record)?;
        for key in ["status", "authority", "gate"] {
            let value = parsed
                .get(&format!("reviewed_native_foundation.{key}"))
                .ok_or("missing reviewed scope record")?;
            let marker_key = match key {
                "status" => "LIFECYCLE",
                "authority" => "AUTHORITY",
                _ => "GATE",
            };
            let prefix = format!("REVIEWED_NATIVE_FOUNDATION_{marker_key}:");
            let markers: Vec<_> = proposal
                .lines()
                .filter(|line| line.starts_with(&prefix))
                .collect();
            if markers != [format!("{prefix} {value}")] {
                return Err("proposal and scoped lifecycle disagree".into());
            }
        }
        for dependency in ["TASK010_LIFECYCLE: DONE", "TASK011_LIFECYCLE: DONE"] {
            if spec.lines().filter(|line| *line == dependency).count() != 1 {
                return Err("scoped prerequisite is not canonically DONE".into());
            }
        }
        if !spec.contains("command: `cargo test --locked --offline -p mengxia-testkit --test reviewed_native_admission`") {
            return Err("missing owned stable test mapping".into());
        }
        Ok(())
    }

    let root = workspace_root();
    let live_record =
        fs::read_to_string(root.join("docs/spec/task-lifecycle-records.toml")).unwrap();
    lifecycle::parse(&live_record).unwrap();
    // The old scope's reopen fixtures are standalone historical states, not a
    // claim that its dependent Broker can remain active while it is incomplete.
    let record = live_record
        .split("[broker_foundation]")
        .next()
        .unwrap()
        .to_owned();
    let spec = fs::read_to_string(root.join("docs/spec/IMPLEMENTATION_SPEC.md")).unwrap();
    let proposal =
        fs::read_to_string(root.join("docs/proposals/REVIEWED-NATIVE-PLUGIN-DEVELOPMENT-PLAN.md"))
            .unwrap();
    validate(&record, &spec, &proposal).unwrap();
    // Exercise both lifecycle states without freezing the live ledger to PENDING.
    let record = progress_fixture(&record);
    let proposal = proposal
        .replace(
            "REVIEWED_NATIVE_FOUNDATION_LIFECYCLE: DONE",
            "REVIEWED_NATIVE_FOUNDATION_LIFECYCLE: IN_PROGRESS",
        )
        .replace(
            "REVIEWED_NATIVE_FOUNDATION_AUTHORITY: NONE",
            "REVIEWED_NATIVE_FOUNDATION_AUTHORITY: REVIEWED_NATIVE_FOUNDATION_ONLY",
        );
    validate(&record, &spec, &proposal).unwrap();
    for (accepted, invalid) in [
        ("owner = \"TASK-012\"", "owner = \"TASK-013\""),
        (
            "product_authority = \"NONE\"",
            "product_authority = \"EXECUTION\"",
        ),
        ("task010 = \"DONE\"", "task010 = \"PENDING\""),
        ("task011 = \"DONE\"", "task011 = \"PENDING\""),
        ("gate = \"ACCEPTED\"", "gate = \"DRAFT\""),
        (
            "test = \"TEST-REVIEWED-CONTRACT-001\"",
            "test = \"TEST-DOC-001\"",
        ),
        (
            "acceptance_contribution = \"AC-104.AC-105.AC-106\"",
            "acceptance_contribution = \"AC-020\"",
        ),
        (
            "parent_completion = \"NOT_CLAIMED\"",
            "parent_completion = \"DONE\"",
        ),
        (
            "local_evidence = \"PENDING\"",
            "local_evidence = \"UNVERIFIED_PASS\"",
        ),
        ("status = \"IN_PROGRESS\"", "status = \"DONE\""),
        (
            "authority = \"REVIEWED_NATIVE_FOUNDATION_ONLY\"",
            "authority = \"PRODUCT\"",
        ),
    ] {
        let changed = record.replace(accepted, invalid);
        assert_ne!(changed, record);
        assert!(validate(&changed, &spec, &proposal).is_err(), "{invalid}");
    }
    let without_scope = record.split("[reviewed_native_foundation]").next().unwrap();
    // Legacy records remain parseable, but cannot satisfy this new scope.
    assert!(lifecycle::parse(without_scope).is_ok());
    assert!(validate(without_scope, &spec, &proposal).is_err());
    for line in record
        .split("[reviewed_native_foundation]\n")
        .nth(1)
        .unwrap()
        .lines()
        .filter(|line| !line.is_empty())
    {
        let missing = record.replacen(&format!("{line}\n"), "", 1);
        assert!(
            validate(&missing, &spec, &proposal).is_err(),
            "missing {line}"
        );
        assert!(
            lifecycle::parse(&format!("{record}\n{line}\n")).is_err(),
            "duplicate {line}"
        );
    }
    assert!(lifecycle::parse(&format!("{record}\nlaunch = \"YES\"\n")).is_err());
    for dependency in ["TASK010_LIFECYCLE: DONE", "TASK011_LIFECYCLE: DONE"] {
        assert!(validate(&record, &spec.replace(dependency, ""), &proposal).is_err());
    }
    assert!(
        validate(
            &record,
            &spec.replace(
                "--test reviewed_native_admission",
                "--test document_traceability"
            ),
            &proposal
        )
        .is_err()
    );

    // Synthetic syntax evidence only: these values never enter the real ledger.
    let done = record
        .replace("status = \"IN_PROGRESS\"", "status = \"DONE\"")
        .replace(
            "authority = \"REVIEWED_NATIVE_FOUNDATION_ONLY\"",
            "authority = \"NONE\"",
        )
        .replace(
            "local_evidence = \"PENDING\"",
            "local_evidence = \"LOCAL_PASS\"",
        )
        .replace(
            "pr_head = \"PENDING\"",
            &format!("pr_head = \"{}\"", "a".repeat(40)),
        )
        .replace(
            "main_head = \"PENDING\"",
            &format!("main_head = \"{}\"", "b".repeat(40)),
        )
        .replace("pr_run = \"PENDING\"", "pr_run = \"123\"")
        .replace("main_run = \"PENDING\"", "main_run = \"456\"");
    assert!(lifecycle::parse(&done).is_ok());
    let done_proposal = proposal
        .replace(
            "REVIEWED_NATIVE_FOUNDATION_LIFECYCLE: IN_PROGRESS",
            "REVIEWED_NATIVE_FOUNDATION_LIFECYCLE: DONE",
        )
        .replace(
            "REVIEWED_NATIVE_FOUNDATION_AUTHORITY: REVIEWED_NATIVE_FOUNDATION_ONLY",
            "REVIEWED_NATIVE_FOUNDATION_AUTHORITY: NONE",
        );
    validate(&done, &spec, &done_proposal).unwrap();
    // A real DONE ledger must exercise the same negatives without changing product
    // authority or another section merely because field names share a suffix.
    let reopened_fixture = progress_fixture(&done);
    validate(&reopened_fixture, &spec, &proposal).unwrap();
    assert_eq!(reopened_fixture, record);
    for (accepted, invalid) in [
        (
            "local_evidence = \"LOCAL_PASS\"",
            "local_evidence = \"PENDING\"",
        ),
        ("pr_run = \"123\"", "pr_run = \"PENDING\""),
        ("main_run = \"456\"", "main_run = \"0\""),
    ] {
        assert!(lifecycle::parse(&done.replace(accepted, invalid)).is_err());
    }

    let target =
        fs::read_to_string(root.join("crates/mengxia-testkit/tests/reviewed_native_admission.rs"))
            .unwrap();
    assert!(target.matches("#[test]").count() >= 8);
    assert!(!target.contains("#[ignore"));
    assert!(
        target.contains("each_identity_dimension_is_bound_on_both_sides_not_just_the_manifest")
    );
    let driver = fs::read_to_string(root.join("scripts/verify-task-001.sh")).unwrap();
    assert!(driver.contains("cargo test --workspace --all-targets --all-features --locked"));
    let repository = fs::read_to_string(root.join("scripts/verify-repository.sh")).unwrap();
    assert!(repository.contains("scripts/verify-task-001.sh --native-component"));
}

#[test]
fn canonical_documents_have_closed_stable_id_traceability() {
    let root = workspace_root();
    let documents = load_documents(&root.join("docs/spec"));
    let definitions =
        collect_definitions(&documents).expect("canonical definitions must be unique");

    let mut unknown = BTreeMap::<String, BTreeSet<PathBuf>>::new();
    for document in &documents {
        for id in extract_ids(&document.text) {
            if !definitions.contains_key(&id) {
                unknown.entry(id).or_default().insert(document.path.clone());
            }
        }
        validate_ranges(&document.text, &definitions)
            .unwrap_or_else(|error| panic!("{}: {error}", document.path.display()));
    }
    assert!(
        unknown.is_empty(),
        "unknown stable-ID references: {unknown:#?}"
    );

    let plan = documents
        .iter()
        .find(|document| document.path.ends_with("IMPLEMENTATION_PLAN.md"))
        .expect("implementation plan is present");
    validate_task_001_record(&plan.text, &definitions)
        .expect("TASK-001 lifecycle record must be complete");
    validate_task_002_record(&plan.text, &definitions)
        .expect("TASK-002 lifecycle record must be complete");
    validate_task_dependency_graph(&plan.text)
        .expect("task dependency graph and downstream invariants must remain valid");

    let specification = document_text(&documents, "IMPLEMENTATION_SPEC.md");
    validate_future_task_acceptance_alignment(specification, &plan.text)
        .expect("future task acceptance mappings must agree between specification and plan");
    let review = document_text(&documents, "IMPLEMENTATION_REVIEW.md");
    let intake = document_text(&documents, "PROJECT_INTAKE_REPORT.md");
    let agents = fs::read_to_string(root.join("AGENTS.md")).expect("AGENTS.md is readable");
    let proposal = fs::read_to_string(root.join("docs/proposals/TASK-002-GATE-PROPOSAL.md"))
        .expect("accepted TASK-002 proposal is readable");
    validate_task_002_current_state(
        &plan.text,
        specification,
        review,
        intake,
        &agents,
        &proposal,
    )
    .expect("TASK-002 current-state documents must agree");

    let task_004_proposal =
        fs::read_to_string(root.join("docs/proposals/TASK-004-GATE-PROPOSAL.md"))
            .expect("TASK-004 accepted contract is readable");
    validate_task_004_active_contract(&plan.text, &task_004_proposal, &definitions)
        .expect("TASK-004 accepted contract and active start record must agree");

    let task_003_proposal =
        fs::read_to_string(root.join("docs/proposals/TASK-003-GATE-PROPOSAL.md"))
            .expect("TASK-003 gate proposal is readable");
    let decisions = documents
        .iter()
        .find(|document| document.path.ends_with("DECISIONS.md"))
        .expect("decisions document is present");
    validate_post_task_005_document_consistency(
        specification,
        &plan.text,
        &decisions.text,
        review,
        intake,
    )
    .expect("post-TASK-005 current state, task dependencies and evidence ownership must agree");
    validate_task_003_gate_state(
        &plan.text,
        &task_003_proposal,
        specification,
        &decisions.text,
        review,
        intake,
        &agents,
    )
    .expect("TASK-003 draft/active lifecycle must agree with its gate proposal");
    validate_task_003_repository_gate_files(&root, &plan.text)
        .expect("DONE TASK-003 must retain executable repository gate mappings");

    let task_005_proposal =
        fs::read_to_string(root.join("docs/proposals/TASK-005-GATE-PROPOSAL.md"))
            .expect("TASK-005 accepted pre-start proposal is readable");
    let task_005_adr =
        fs::read_to_string(root.join("docs/spec/adr/ADR-0007-local-cas-custody-boundary.md"))
            .expect("ADR-0007 is readable");
    validate_task_005_prestart_gate(
        &plan.text,
        &task_005_proposal,
        specification,
        &decisions.text,
        review,
        intake,
        &agents,
        &task_005_adr,
    )
    .expect("TASK-005 accepted pre-start gate must remain synchronized and inactive");

    let task_006_proposal =
        fs::read_to_string(root.join("docs/proposals/TASK-006-GATE-PROPOSAL.md"))
            .expect("TASK-006 accepted contract is readable");
    let task_006_adr = fs::read_to_string(
        root.join("docs/spec/adr/ADR-0008-asset-persistence-and-command-ledger.md"),
    )
    .expect("ADR-0008 is readable");
    validate_task_006_start_gate(
        &plan.text,
        &task_006_proposal,
        specification,
        &decisions.text,
        review,
        intake,
        &agents,
        &task_006_adr,
        &definitions,
    )
    .expect("TASK-006 accepted start gate must remain synchronized and exclusive");

    let task_007_proposal =
        fs::read_to_string(root.join("docs/proposals/TASK-007-GATE-PROPOSAL.md"))
            .expect("TASK-007 accepted contract is readable");
    let task_007_adr = fs::read_to_string(
        root.join("docs/spec/adr/ADR-0009-copy-ingest-session-and-orchestration.md"),
    )
    .expect("ADR-0009 is readable");
    validate_task_007_start_gate(
        &plan.text,
        &task_007_proposal,
        specification,
        &decisions.text,
        review,
        intake,
        &agents,
        &task_007_adr,
        &definitions,
    )
    .expect("TASK-007 accepted start gate must remain synchronized and exclusive");

    let task_008_proposal =
        fs::read_to_string(root.join("docs/proposals/TASK-008-GATE-PROPOSAL.md"))
            .expect("TASK-008 accepted contract is readable");
    let task_008_adr = fs::read_to_string(
        root.join("docs/spec/adr/ADR-0011-task-008-read-and-materialization-boundary.md"),
    )
    .expect("ADR-0011 is readable");
    validate_task_008_start_gate(
        &plan.text,
        &task_008_proposal,
        specification,
        &decisions.text,
        review,
        intake,
        &agents,
        &task_008_adr,
        &definitions,
    )
    .expect("TASK-008 accepted start gate must remain synchronized and exclusive");

    let task_009_proposal =
        fs::read_to_string(root.join("docs/proposals/TASK-009-GATE-PROPOSAL.md"))
            .expect("TASK-009 accepted contract is readable");
    let task_009_adr = fs::read_to_string(
        root.join("docs/spec/adr/ADR-0012-task-009-creative-ledger-migration.md"),
    )
    .expect("ADR-0012 is readable");
    validate_task_009_start_gate(
        &root,
        &plan.text,
        &task_009_proposal,
        specification,
        &decisions.text,
        review,
        intake,
        &agents,
        &task_009_adr,
        &definitions,
    )
    .expect("TASK-009 accepted start gate must remain synchronized and exclusive");

    let task_010_proposal =
        fs::read_to_string(root.join("docs/proposals/TASK-010-GATE-PROPOSAL.md"))
            .expect("TASK-010 review candidate is readable");
    let task_010_adr =
        fs::read_to_string(root.join("docs/spec/adr/ADR-0014-task-010-package-foundation.md"))
            .expect("ADR-0014 candidate is readable");
    validate_task_010_review_candidate(
        &task_010_proposal,
        &task_010_adr,
        specification,
        &decisions.text,
        review,
        &plan.text,
        intake,
        &agents,
    )
    .expect("TASK-010 v0.2.3 accepted start gate must remain deterministic and exclusive");

    let task_011_proposal =
        fs::read_to_string(root.join("docs/proposals/TASK-011-GATE-PROPOSAL.md"))
            .expect("TASK-011 accepted contract is readable");
    let task_011_adr =
        fs::read_to_string(root.join("docs/spec/adr/ADR-0017-task-011-private-plugin-protocol.md"))
            .expect("ADR-0017 is readable");
    validate_task_011_start_gate(
        &task_011_proposal,
        &task_011_adr,
        specification,
        &decisions.text,
        review,
        &plan.text,
        intake,
        &agents,
    )
    .expect("TASK-011 accepted start gate must remain synchronized and exclusive");

    let adr = documents
        .iter()
        .find(|document| {
            document
                .path
                .ends_with("adr/ADR-0003-foundation-toolchain-and-sqlite.md")
        })
        .expect("ADR-0003 is present");
    validate_task_001_dependencies(&decisions.text, &adr.text)
        .expect("TASK-001 dependencies must remain accepted");
}

#[test]
fn broker_foundation_accounting_requires_dependencies_and_its_own_evidence() {
    fn validate(record: &str, spec: &str, proposal: &str) -> Result<(), String> {
        let parsed = lifecycle::parse(record)?;
        for (key, marker) in [
            ("gate", "GATE"),
            ("status", "LIFECYCLE"),
            ("authority", "IMPLEMENTATION_AUTHORITY"),
            ("product_authority", "PRODUCT_AUTHORITY"),
            ("parent_completion", "PARENT_COMPLETION"),
        ] {
            let value = parsed
                .get(&format!("broker_foundation.{key}"))
                .ok_or("missing scope")?;
            let prefix = format!("BROKER_FOUNDATION_{marker}:");
            let values: Vec<_> = proposal
                .lines()
                .filter(|line| line.starts_with(&prefix))
                .collect();
            if values != [format!("{prefix} {value}")] {
                return Err("Broker proposal/record mismatch".into());
            }
        }
        for task in ["007", "008", "009", "010", "011"] {
            let marker = format!("TASK{task}_LIFECYCLE: DONE");
            if spec.lines().filter(|line| *line == marker).count() != 1 {
                return Err("prerequisite not DONE".into());
            }
        }
        for required in [
            "TEST-BROKER-FOUNDATION-001",
            "TEST-BROKER-ACCOUNTING-001",
            "command: `cargo test --locked --offline -p mengxia-testkit --test broker_foundation`",
            "document_traceability broker_foundation_accounting_requires_dependencies_and_its_own_evidence -- --exact",
        ] {
            if !spec.contains(required) {
                return Err("missing executable mapping".into());
            }
        }
        Ok(())
    }
    let root = workspace_root();
    let record = fs::read_to_string(root.join("docs/spec/task-lifecycle-records.toml")).unwrap();
    let spec = fs::read_to_string(root.join("docs/spec/IMPLEMENTATION_SPEC.md")).unwrap();
    let proposal =
        fs::read_to_string(root.join("docs/proposals/BROKER-FOUNDATION-GATE-PROPOSAL.md")).unwrap();
    validate(&record, &spec, &proposal).unwrap();
    let (legacy, body) = record.split_once("[broker_foundation]\n").unwrap();
    // The live record above is validated as a whole. Reopening fixtures may only
    // change Broker fields, never another scope's authority or evidence.
    let body = body.split("\n[").next().unwrap();
    assert!(lifecycle::parse(legacy).is_ok());
    assert!(validate(legacy, &spec, &proposal).is_err());
    // Fixtures touch only this section: no incidental rewrite of historical evidence.
    let mut progress = body.to_owned();
    let parsed = lifecycle::parse(&record).unwrap();
    for (key, value) in [
        ("status", "IN_PROGRESS"),
        ("authority", "BROKER_FOUNDATION_ONLY"),
        ("local_evidence", "PENDING"),
        ("pr_head", "PENDING"),
        ("pr_run", "PENDING"),
        ("main_head", "PENDING"),
        ("main_run", "PENDING"),
    ] {
        let old = &parsed[&format!("broker_foundation.{key}")];
        let original = format!("{key} = \"{old}\"");
        let replacement = format!("{key} = \"{value}\"");
        progress = progress
            .lines()
            .map(|line| {
                if line.trim() == original {
                    replacement.as_str()
                } else {
                    line
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        progress.push('\n');
    }
    let done = progress
        .replace("status = \"IN_PROGRESS\"", "status = \"DONE\"")
        .replace(
            "authority = \"BROKER_FOUNDATION_ONLY\"",
            "authority = \"NONE\"",
        )
        .replace(
            "local_evidence = \"PENDING\"",
            "local_evidence = \"LOCAL_PASS\"",
        )
        .replace(
            "pr_head = \"PENDING\"",
            &format!("pr_head = \"{}\"", "a".repeat(40)),
        )
        .replace(
            "main_head = \"PENDING\"",
            &format!("main_head = \"{}\"", "b".repeat(40)),
        )
        .replace("pr_run = \"PENDING\"", "pr_run = \"123\"")
        .replace("main_run = \"PENDING\"", "main_run = \"456\"");
    // A syntactically valid reopened prerequisite must not support Broker. Only
    // mutate that exact section; maintenance's shared NONE/status cannot mask it.
    let (before_review, review_section) =
        legacy.split_once("[reviewed_native_foundation]\n").unwrap();
    let reopened = review_section
        .lines()
        .map(|line| match line.trim() {
            "status = \"DONE\"" => "status = \"IN_PROGRESS\"",
            "authority = \"NONE\"" => "authority = \"REVIEWED_NATIVE_FOUNDATION_ONLY\"",
            _ => line,
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    let incomplete_dependency = format!("{before_review}[reviewed_native_foundation]\n{reopened}");
    assert_ne!(incomplete_dependency, legacy);
    assert!(lifecycle::parse(&incomplete_dependency).is_ok());
    for broker in [&progress, &done] {
        assert!(
            lifecycle::parse(&format!(
                "{incomplete_dependency}[broker_foundation]\n{broker}"
            ))
            .is_err()
        );
    }
    for (section, state, authority) in [
        (&progress, "IN_PROGRESS", "BROKER_FOUNDATION_ONLY"),
        (&done, "DONE", "NONE"),
    ] {
        let fixture = format!("{legacy}[broker_foundation]\n{section}");
        let proposal = proposal
            .replace(
                &format!(
                    "BROKER_FOUNDATION_LIFECYCLE: {}",
                    parsed["broker_foundation.status"]
                ),
                &format!("BROKER_FOUNDATION_LIFECYCLE: {state}"),
            )
            .replace(
                &format!(
                    "BROKER_FOUNDATION_IMPLEMENTATION_AUTHORITY: {}",
                    parsed["broker_foundation.authority"]
                ),
                &format!("BROKER_FOUNDATION_IMPLEMENTATION_AUTHORITY: {authority}"),
            );
        validate(&fixture, &spec, &proposal).unwrap();
        for line in section.lines().filter(|line| line.contains('=')) {
            let missing = format!(
                "{legacy}[broker_foundation]\n{}",
                section.replace(&format!("{line}\n"), "")
            );
            assert_ne!(missing, fixture);
            assert!(lifecycle::parse(&missing).is_err(), "missing {line}");
            assert!(lifecycle::parse(&format!("{fixture}{line}\n")).is_err());
            let key = line.split_once('=').unwrap().0.trim();
            let changed = fixture.replace(line, &format!("{key} = \"UNKNOWN\""));
            assert_ne!(changed, fixture);
            assert!(lifecycle::parse(&changed).is_err(), "invalid {line}");
        }
        for extra in ["[broker_foundation]\n", "[unknown]\n", "launch = \"YES\"\n"] {
            assert!(lifecycle::parse(&format!("{fixture}{extra}")).is_err());
        }
        for task in ["007", "008", "009", "010", "011"] {
            let bad_spec = spec.replace(&format!("TASK{task}_LIFECYCLE: DONE"), "");
            assert_ne!(bad_spec, spec);
            assert!(validate(&fixture, &bad_spec, &proposal).is_err());
        }
        for field in [
            "gate",
            "authority",
            "local_evidence",
            "pr_head",
            "pr_run",
            "main_head",
            "main_run",
        ] {
            let original = format!(
                "{field} = \"{}\"",
                parsed[&format!("reviewed_native_foundation.{field}")]
            );
            let changed_legacy = legacy.replace(&original, &format!("{field} = \"PENDING\""));
            assert_ne!(changed_legacy, legacy);
            assert!(
                lifecycle::parse(&format!("{changed_legacy}[broker_foundation]\n{section}"))
                    .is_err()
            );
        }
        let no_dependency = legacy.split("[reviewed_native_foundation]").next().unwrap();
        assert!(
            lifecycle::parse(&format!("{no_dependency}[broker_foundation]\n{section}")).is_err()
        );
        for (key, marker) in [
            ("LIFECYCLE", state),
            ("IMPLEMENTATION_AUTHORITY", authority),
        ] {
            let changed = proposal.replace(
                &format!("BROKER_FOUNDATION_{key}: {marker}"),
                &format!("BROKER_FOUNDATION_{key}: UNKNOWN"),
            );
            assert_ne!(changed, proposal);
            assert!(validate(&fixture, &spec, &changed).is_err());
        }
    }
    for key in [
        "local_evidence",
        "pr_head",
        "pr_run",
        "main_head",
        "main_run",
    ] {
        let line = done
            .lines()
            .find(|line| line.starts_with(&format!("{key} =")))
            .unwrap();
        let bad = done.replace(line, &format!("{key} = \"PENDING\""));
        assert_ne!(bad, done);
        assert!(lifecycle::parse(&format!("{legacy}[broker_foundation]\n{bad}")).is_err());
    }
    assert!(
        validate(
            &record,
            &spec.replace("--test broker_foundation", "--test missing"),
            &proposal
        )
        .is_err()
    );
    assert!(record.len() <= 4096);
}

#[test]
fn traceability_rules_reject_unknown_duplicate_range_and_dependency_failures() {
    let mut definitions = BTreeMap::new();
    definitions.insert("AC-001".to_owned(), PathBuf::from("spec.md"));
    assert!(validate_references("AC-001 AC-999", &definitions).is_err());

    let duplicate_documents = vec![
        Document {
            path: PathBuf::from("first.md"),
            text: "AC-001\n".to_owned(),
        },
        Document {
            path: PathBuf::from("second.md"),
            text: "AC-001\n".to_owned(),
        },
    ];
    assert!(collect_definitions_for_test(&duplicate_documents, "AC-001").is_err());

    assert!(validate_ranges("AC-001..002", &definitions).is_err());
    assert!(validate_task_001_dependencies("OQ-003 OPEN", "# ADR-0003\nStatus: ACCEPTED").is_err());
    assert!(
        validate_task_dependency_graph(
            "| `TASK-002` Base | `DONE` | x | none |\n\
             | `TASK-003` IPC | `PENDING` | x | TASK-004 |\n\
             | `TASK-004` Store | `PENDING` | x | TASK-003 |",
        )
        .is_err()
    );
    let accepted_graph = "| `TASK-002` Base | `DONE` | x | none |\n\
                          | `TASK-003` IPC | `PENDING` | x | TASK-002, TASK-004 |\n\
                          | `TASK-004` Store | `PENDING` | x | TASK-002 |\n\
                          | `TASK-005` CAS | `PENDING` | x | TASK-002 |\n\
                          | `TASK-006` Asset | `PENDING` | x | TASK-004, TASK-005 |\n\
                          | `TASK-007` Ingest | `PENDING` | x | TASK-003, TASK-005, TASK-006 |\n\
                          | `TASK-010` Package | `PENDING` | x | TASK-002 |\n\
                          | `TASK-011` Host | `PENDING` | x | TASK-003, TASK-010 |";
    assert!(validate_task_dependency_graph(accepted_graph).is_ok());
    let missing_downstream_edge = accepted_graph.replace(
        "| `TASK-006` Asset | `PENDING` | x | TASK-004, TASK-005 |",
        "| `TASK-006` Asset | `PENDING` | x | TASK-005 |",
    );
    assert!(
        validate_task_dependency_graph(&missing_downstream_edge)
            .unwrap_err()
            .contains("accepted downstream edge is missing: TASK-006 -> TASK-004")
    );
    let unknown_dependency = accepted_graph.replace(
        "| `TASK-004` Store | `PENDING` | x | TASK-002 |",
        "| `TASK-004` Store | `PENDING` | x | TASK-999 |",
    );
    assert!(
        validate_task_dependency_graph(&unknown_dependency)
            .unwrap_err()
            .contains("TASK-004 references unknown dependency TASK-999")
    );
    assert!(
        validate_task_002_current_state(
            "| `TASK-002` Core values/error baseline | `IN_PROGRESS` |",
            "implementation_stage: \"Implementation / TASK-002 in progress\"",
            "TASK-002 alone is authorized `IN_PROGRESS`",
            "status: \"TASK_002_IN_PROGRESS\"",
            "TASK-002 start gate is still missing",
            "Status: **ACCEPTED / INCORPORATED IN CANONICAL v1.1.6**",
        )
        .is_err()
    );

    let task_003_developer_ids = [
        "TEST-PROTO-001",
        "TEST-FRAME-001",
        "TEST-HANDSHAKE-001",
        "TEST-ENDPOINT-003",
        "TEST-CONFIG-003",
        "TEST-AUTH-001",
        "TEST-CLI-001",
        "TEST-ARCH-003",
        "TEST-SUPPLY-003",
        "TEST-DOC-003",
    ];
    let valid_task_003_developer_gate = task_003_developer_ids
        .iter()
        .map(|id| format!("task003_run {id} -- cargo test -p fixture --test {id}"))
        .collect::<Vec<_>>()
        .join("\n");
    let valid_task_003_formal_gate = "./scripts/verify-task-003.sh\n\
task003_run TEST-IPC-MACOS-001 -- ./scripts/run-task-003-second-uid.sh";
    validate_task_003_gate_script_mappings(
        &valid_task_003_developer_gate,
        valid_task_003_formal_gate,
    )
    .expect("exact executable TASK-003 mappings must pass");

    let comment_only_task_003_map = task_003_developer_ids
        .iter()
        .map(|id| format!("# task003_run {id} -- cargo test -p fixture --test {id}"))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        validate_task_003_gate_script_mappings(
            &comment_only_task_003_map,
            valid_task_003_formal_gate,
        )
        .is_err()
    );
    let duplicate_task_003_map = format!(
        "{valid_task_003_developer_gate}\ntask003_run TEST-PROTO-001 -- cargo test -p duplicate"
    );
    assert!(
        validate_task_003_gate_script_mappings(
            &duplicate_task_003_map,
            valid_task_003_formal_gate,
        )
        .is_err()
    );
    let nested_task_003_map = valid_task_003_developer_gate.replacen(
        "task003_run TEST-PROTO-001",
        "  task003_run TEST-PROTO-001",
        1,
    );
    assert!(
        validate_task_003_gate_script_mappings(&nested_task_003_map, valid_task_003_formal_gate,)
            .is_err()
    );
    let missing_argv_task_003_map = valid_task_003_developer_gate.replace(
        "task003_run TEST-PROTO-001 -- cargo test -p fixture --test TEST-PROTO-001",
        "task003_run TEST-PROTO-001 -- ",
    );
    assert!(
        validate_task_003_gate_script_mappings(
            &missing_argv_task_003_map,
            valid_task_003_formal_gate,
        )
        .is_err()
    );
    let shell_eval_task_003_map = valid_task_003_developer_gate.replace(
        "cargo test -p fixture --test TEST-PROTO-001",
        "/bin/sh -c cargo-test",
    );
    assert!(
        validate_task_003_gate_script_mappings(
            &shell_eval_task_003_map,
            valid_task_003_formal_gate,
        )
        .is_err()
    );
    let no_op_task_003_map = valid_task_003_developer_gate
        .replace("cargo test -p fixture --test TEST-PROTO-001", "true");
    assert!(
        validate_task_003_gate_script_mappings(&no_op_task_003_map, valid_task_003_formal_gate,)
            .is_err()
    );
    let formal_without_aggregate = valid_task_003_formal_gate.replace(
        "./scripts/verify-task-003.sh\n",
        "# ./scripts/verify-task-003.sh\n",
    );
    assert!(
        validate_task_003_gate_script_mappings(
            &valid_task_003_developer_gate,
            &formal_without_aggregate,
        )
        .is_err()
    );

    let invalid_task_004_contract = "# TASK-004 accepted implementation contract\n\
        > Status: **ACCEPTED / INCORPORATED BY CANONICAL SPECIFICATION v1.1.13**\n\
        ## 11. Canonical start-record inputs\n\
        ```text\n\
        TASK: TASK-004\n\
        STATUS: IN_PROGRESS\n\
        REQUIREMENTS: DATA-001/005\n\
        ACCEPTANCE: AC-065..AC-071\n\
        ```";
    assert!(
        validate_task_004_active_contract(
            "| `TASK-004` SQLite/migration engine | `IN_PROGRESS` |",
            invalid_task_004_contract,
            &BTreeMap::new(),
        )
        .is_err()
    );

    let root = workspace_root();
    let specification = fs::read_to_string(root.join("docs/spec/IMPLEMENTATION_SPEC.md"))
        .expect("implementation specification is readable");
    let plan = fs::read_to_string(root.join("docs/spec/IMPLEMENTATION_PLAN.md"))
        .expect("implementation plan is readable");
    let decisions = fs::read_to_string(root.join("docs/spec/DECISIONS.md"))
        .expect("decisions document is readable");
    let review = fs::read_to_string(root.join("docs/spec/IMPLEMENTATION_REVIEW.md"))
        .expect("implementation review is readable");
    let intake = fs::read_to_string(root.join("docs/spec/PROJECT_INTAKE_REPORT.md"))
        .expect("project intake is readable");
    let agents = fs::read_to_string(root.join("AGENTS.md")).expect("AGENTS.md is readable");
    let stale_task_007 =
        specification.replace("Acceptance: AC-001..AC-009;", "Acceptance: AC-001..AC-006;");
    assert!(validate_future_task_acceptance_alignment(&stale_task_007, &plan).is_err());
    let stale_task_010 = specification.replace(
        "Acceptance: AC-098, AC-099 and AC-100;",
        "Acceptance: AC-027;",
    );
    assert!(validate_future_task_acceptance_alignment(&stale_task_010, &plan).is_err());
    let stale_task_010_runtime_identity = specification.replace(
        "RuntimeDependency execution MUST resolve only from an exact managed content-addressed object whose current length/digest and object-to-launched-image binding are verified; a manifest/DB host path, ambient PATH lookup or last-moment pathname hash is not execution authority.",
        "RuntimeDependency MUST use verified absolute identity/digest; ambient PATH resolution is forbidden for security-sensitive execution.",
    );
    assert!(
        validate_post_task_005_document_consistency(
            &stale_task_010_runtime_identity,
            &plan,
            &decisions,
            &review,
            &intake,
        )
        .is_err()
    );
    let stale_task_010_lifecycle = specification.replace(
        "ACQUIRED → INSPECTED → VERIFIED → PENDING_APPROVAL → STAGED → ACTIVE",
        "ACQUIRED → VERIFIED → INSPECTED → PENDING_APPROVAL → STAGED → ACTIVE",
    );
    assert!(
        validate_post_task_005_document_consistency(
            &stale_task_010_lifecycle,
            &plan,
            &decisions,
            &review,
            &intake,
        )
        .is_err()
    );
    let stale_task_012 = specification.replace(
        "Acceptance: terminal AC-021 and AC-022; contributes sandbox fail-closed/no-launch evidence to AC-020 and direct-socket-denial evidence to AC-023; neither AC-020 nor AC-023 receives terminal PASS here.",
        "Acceptance: terminal AC-020..AC-023.",
    );
    assert!(validate_future_task_acceptance_alignment(&stale_task_012, &plan).is_err());
    let stale_task_012_tests = specification.replace(
        "Tests: AC-021, AC-022, managed-object/path-replacement launch proof, no-unsandboxed-launch evidence for AC-020, direct-socket-denial evidence for AC-023 and per-OS attacks; persisted audit/activation composition and Broker authorization retain their later terminal owners.",
        "Tests: AC-020..AC-023 and per-OS attacks.",
    );
    assert!(validate_future_task_acceptance_alignment(&stale_task_012_tests, &plan).is_err());

    let stale_task_005_current_state = specification.replace(
        "reviewed `macos-26` formal CI runs `33073580258`, `33257331689`, `33401785647`, `33482363576`, `34188886713` and `34552988098`",
        "reviewed `macos-26` formal CI runs `33073580258`, `33257331689`, `33401785647`, `33482363576` and `34188886713`; TASK-009 awaits CI",
    );
    assert!(
        validate_post_task_005_document_consistency(
            &stale_task_005_current_state,
            &plan,
            &decisions,
            &review,
            &intake,
        )
        .is_err()
    );
    let stale_task_013_dependency = specification.replace(
        "Dependencies: TASK-007, TASK-008, TASK-009, completed TASK-010 foundation, TASK-012; OQ-010 accepted for install/grant/revocation Admin operations.",
        "Dependencies: TASK-007, TASK-008, TASK-009, TASK-012; OQ-010 accepted for install/grant/revocation Admin operations.",
    );
    assert!(
        validate_post_task_005_document_consistency(
            &stale_task_013_dependency,
            &plan,
            &decisions,
            &review,
            &intake,
        )
        .is_err()
    );
    let stale_task_010_admin_gate = specification.replace(
        "Dependencies: TASK-001, TASK-002. OQ-010 is not a foundation dependency because TASK-010 exposes no privileged effect.",
        "Dependencies: TASK-001, TASK-002; OQ-010 required.",
    );
    assert!(
        validate_post_task_005_document_consistency(
            &stale_task_010_admin_gate,
            &plan,
            &decisions,
            &review,
            &intake,
        )
        .is_err()
    );
    let task_010_proposal =
        fs::read_to_string(root.join("docs/proposals/TASK-010-GATE-PROPOSAL.md"))
            .expect("TASK-010 review candidate is readable");
    let task_010_adr =
        fs::read_to_string(root.join("docs/spec/adr/ADR-0014-task-010-package-foundation.md"))
            .expect("ADR-0014 candidate is readable");
    for stale_specification in [
        specification.replace(
            "TASK-010 foundation、TASK-011 and MAINT-001 verified complete；completed-task implementation authority is `NONE`",
            "MAINT-001 verified complete；当前 implementation authority 为 `TASK_010_FOUNDATION_ONLY`；TASK-010 仍处于 `IN_PROGRESS`",
        ),
        specification.replace(
            "TASK-011 caller-supplied private Plugin protocol/session 与 hostile fixture 已通过 PR `#12` reviewed run `34761111053` 和 merged-main run `34761648787`，`AC-101`、`AC-102`、`AC-103` 与十二项稳定测试全部通过，authority 已撤销为 `NONE`",
            "TASK-010 pure foundation 仍处于 `IN_PROGRESS`，authority 为 `TASK_010_FOUNDATION_ONLY`；TASK-011+",
        ),
        specification.replace(
            "TASK-010 与 TASK-011 当前均为 `DONE / NONE`",
            "TASK-010 当前为 `IN_PROGRESS / TASK_010_FOUNDATION_ONLY`",
        ),
    ] {
        assert_ne!(stale_specification, specification);
        assert!(
            validate_task_010_review_candidate(
                &task_010_proposal,
                &task_010_adr,
                &stale_specification,
                &decisions,
                &review,
                &plan,
                &intake,
                &agents,
            )
            .is_err()
        );
    }
    for stale_plan in [
        plan.replace(
            &format!(
                "Specification v{}, ADR-0008",
                lifecycle::parse(
                    &fs::read_to_string(
                        workspace_root().join("docs/spec/task-lifecycle-records.toml")
                    )
                    .unwrap()
                )
                .unwrap()["versions.specification"]
            ),
            "Specification v0.0.0, ADR-0008",
        ),
        plan.replace(
            "Completed TASK-010/TASK-011 implementation authority is `NONE`. ADR-0017 and proposal v0.1.2 remain\nthe completed TASK-011 contract. Admin, root-rebind,",
            "Current implementation authority is `TASK_010_FOUNDATION_ONLY`. Admin, root-rebind,",
        ),
    ] {
        assert_ne!(stale_plan, plan);
        assert!(
            validate_task_010_review_candidate(
                &task_010_proposal,
                &task_010_adr,
                &specification,
                &decisions,
                &review,
                &stale_plan,
                &intake,
                &agents,
            )
            .is_err()
        );
    }
    for stale in [
        task_010_proposal.replace("diff entries | 193", "diff entries | 194"),
        task_010_proposal.replace(
            "`PACKAGE_IDENTITY_MISMATCH` and an empty change list",
            "an implementation-selected result",
        ),
        task_010_proposal.replace(
            "call\nthe validator builder's `offline()` mode",
            "use the validator builder",
        ),
        task_010_proposal.replace(
            "`should_validate_formats(false)`",
            "the dependency default format behavior",
        ),
        task_010_proposal.replace("Cargo.lock\ndeny.toml", "Cargo.lock"),
        task_010_proposal.replace(
            "keep `MIT-0` out of the global `licenses.allow` list",
            "add `MIT-0` to the global `licenses.allow` list",
        ),
        task_010_proposal.replace(
            "mengxia-plugin-security = { path = \"../mengxia-plugin-security\", version = \"=0.1.0\" }",
            "# omitted test dependency",
        ),
        task_010_proposal.replace(
            "`MANIFEST_INVALID`. `MANIFEST_INVALID` also covers",
            "validator-selected error classes",
        ),
        task_010_proposal.replace(
            "| `vsimd 0.8.0` | `5c3082ca00d5a5ef149bb8b555a72ae84c9c59f7250f013ac822ac2e49b19c64` |",
            "",
        ),
        task_010_proposal.replace(
            "5a15f179cd60c4584b8a8c596927aadc462e27f2ca70c04e0071964a73ba7a75",
            "6a15f179cd60c4584b8a8c596927aadc462e27f2ca70c04e0071964a73ba7a75",
        ),
        task_010_proposal.replace(
            "TASK010_ACCEPTANCE_IDS: AC-098,AC-099,AC-100",
            "AC-098\nGiven duplicated proposal-owned acceptance prose\nTASK010_ACCEPTANCE_IDS: AC-098,AC-099,AC-100",
        ),
    ] {
        assert!(
            validate_task_010_review_candidate(
                &stale,
                &task_010_adr,
                &specification,
                &decisions,
                &review,
                &plan,
                &intake,
                &agents,
            )
            .is_err()
        );
    }
    let weakened_task_010_ac = specification.replace(
        "And no pathname, PATH search, URI, command, shell or execution capability exists.",
        "And no pathname or execution capability exists.",
    );
    assert!(
        validate_task_010_review_candidate(
            &task_010_proposal,
            &task_010_adr,
            &weakened_task_010_ac,
            &decisions,
            &review,
            &plan,
            &intake,
            &agents,
        )
        .is_err()
    );
    let unnamed_api_owner = specification.replace(
        "Requirements: API-001 Capability JSON Schema sub-scope.",
        "Requirements: later schema work.",
    );
    assert!(
        validate_task_010_review_candidate(
            &task_010_proposal,
            &task_010_adr,
            &unnamed_api_owner,
            &decisions,
            &review,
            &plan,
            &intake,
            &agents,
        )
        .is_err()
    );
    let stale_phase_gate = plan.replace(
        "| 3A Plugin package/protocol | TASK-010..TASK-011 |",
        "| 3 Plugin authority | TASK-010..TASK-013 | Admin/platform/caps decisions |",
    );
    assert!(
        validate_task_010_review_candidate(
            &task_010_proposal,
            &task_010_adr,
            &specification,
            &decisions,
            &review,
            &stale_phase_gate,
            &intake,
            &agents,
        )
        .is_err()
    );
    let circular_oq_005_plan = plan.replace(
        "TASK-016; closes OQ-005 through its accepted Provider-selection ADRs",
        "TASK-016; OQ-005",
    );
    assert!(
        validate_post_task_005_document_consistency(
            &specification,
            &circular_oq_005_plan,
            &decisions,
            &review,
            &intake,
        )
        .is_err()
    );
    let incomplete_task_010_plan = plan.replace("OQ-010 not required", "OQ-010 required");
    assert!(
        validate_post_task_005_document_consistency(
            &specification,
            &incomplete_task_010_plan,
            &decisions,
            &review,
            &intake,
        )
        .is_err()
    );
    let shifted_task_005_ac_mapping = plan.replace(
        "`AC-075`: `PASS` — Blob root, fixed Library binding, internal directories/files",
        "`AC-075`: `PASS` — only stable owner-only regular source handles",
    );
    assert!(
        validate_post_task_005_document_consistency(
            &specification,
            &shifted_task_005_ac_mapping,
            &decisions,
            &review,
            &intake,
        )
        .is_err()
    );
    let stale_task_004_intake = intake.replace(
        "`FACT / VERIFIED` | TASK-004 `DONE`",
        "`FACT / ACTIVE TASK-004 SLICES` | TASK-004 formal pending",
    );
    assert!(
        validate_post_task_005_document_consistency(
            &specification,
            &plan,
            &decisions,
            &review,
            &stale_task_004_intake,
        )
        .is_err()
    );
    let stale_review_disposition = review.replace(
        "TASK-001 through TASK-009 are complete and no later task is authorized",
        "TASK-001 through TASK-006 are complete and no later task is authorized",
    );
    assert!(
        validate_post_task_005_document_consistency(
            &specification,
            &plan,
            &decisions,
            &stale_review_disposition,
            &intake,
        )
        .is_err()
    );

    let task_003_proposal =
        fs::read_to_string(root.join("docs/proposals/TASK-003-GATE-PROPOSAL.md"))
            .expect("TASK-003 gate proposal is readable");
    let prematurely_active_task_003 = plan.replace(
        "### TASK-003 start record — 2026-08-25",
        "### removed TASK-003 start record",
    );
    assert!(
        validate_task_003_gate_state(
            &prematurely_active_task_003,
            &task_003_proposal,
            &specification,
            &decisions,
            &review,
            &intake,
            &agents,
        )
        .is_err()
    );

    let phrase_and_empty_heading_bypass = task_003_proposal.replace(
        "> Status: **ACCEPTED / INCORPORATED BY CANONICAL SPECIFICATION v1.1.17**",
        "> Status: **REVIEWED**\n\nACCEPTED / INCORPORATED BY CANONICAL SPECIFICATION",
    );
    let active_with_empty_start = format!(
        "{prematurely_active_task_003}\n\n### TASK-003 start record — invalid empty fixture\n"
    );
    assert!(
        validate_task_003_gate_state(
            &active_with_empty_start,
            &phrase_and_empty_heading_bypass,
            &specification,
            &decisions,
            &review,
            &intake,
            &agents,
        )
        .is_err()
    );

    let accepted_task_003_proposal = task_003_proposal.clone();
    let synchronized_specification = specification.clone();
    let synchronized_decisions = decisions.clone();
    let synchronized_review = review.clone();
    let synchronized_intake = intake.clone();
    let synchronized_agents = agents.clone();
    let valid_active_plan = plan.clone();
    validate_task_003_gate_state(
        &valid_active_plan,
        &accepted_task_003_proposal,
        &synchronized_specification,
        &synchronized_decisions,
        &synchronized_review,
        &synchronized_intake,
        &synchronized_agents,
    )
    .expect("an exact accepted TASK-003 gate and complete start record must activate");

    let task_005_proposal =
        fs::read_to_string(root.join("docs/proposals/TASK-005-GATE-PROPOSAL.md"))
            .expect("TASK-005 proposal is readable");
    let task_005_adr =
        fs::read_to_string(root.join("docs/spec/adr/ADR-0007-local-cas-custody-boundary.md"))
            .expect("ADR-0007 is readable");
    validate_task_005_prestart_gate(
        &plan,
        &task_005_proposal,
        &specification,
        &decisions,
        &review,
        &intake,
        &agents,
        &task_005_adr,
    )
    .expect("exact accepted TASK-005 pre-start state must pass");
    let pending_record = "TASK005_CANONICAL_GATE: ACCEPTED\n\
TASK005_SPECIFICATION_VERSION: 1.1.18\n\
TASK005_LIFECYCLE: PENDING_READY_FOR_START\n\
TASK005_IMPLEMENTATION_AUTHORITY: NONE\n\
TASK005_PROPOSAL: docs/proposals/TASK-005-GATE-PROPOSAL.md";
    let active_record = "TASK005_CANONICAL_GATE: ACCEPTED\n\
TASK005_SPECIFICATION_VERSION: 1.1.18\n\
TASK005_LIFECYCLE: IN_PROGRESS\n\
TASK005_IMPLEMENTATION_AUTHORITY: TASK_005_ONLY\n\
TASK005_PROPOSAL: docs/proposals/TASK-005-GATE-PROPOSAL.md";
    let done_record = "TASK005_CANONICAL_GATE: ACCEPTED\n\
TASK005_SPECIFICATION_VERSION: 1.1.18\n\
TASK005_LIFECYCLE: DONE\n\
TASK005_IMPLEMENTATION_AUTHORITY: NONE\n\
TASK005_PROPOSAL: docs/proposals/TASK-005-GATE-PROPOSAL.md";
    let active_plan_source = if plan.contains("| `TASK-005` BlobStorage/CAS primitives | `DONE` |")
    {
        let completion_offset = plan
            .find("\n### TASK-005 completion record")
            .expect("DONE TASK-005 plan contains a completion record");
        let phase_offset = plan[completion_offset..]
            .find("\n## 6. Phases and gates")
            .map(|offset| completion_offset + offset)
            .expect("TASK-005 completion record ends before the phase section");
        format!("{}{}", &plan[..completion_offset], &plan[phase_offset..])
            .replacen(
                "| `TASK-005` BlobStorage/CAS primitives | `DONE` |",
                "| `TASK-005` BlobStorage/CAS primitives | `IN_PROGRESS` |",
                1,
            )
            .replace(done_record, active_record)
    } else {
        plan.clone()
    };
    let active_proposal_source = task_005_proposal.replace(
        "- Status: **ACCEPTED / COMPLETED TASK-005**",
        "- Status: **ACCEPTED / ACTIVE TASK-005**",
    );
    let active_specification_source = specification.replace(done_record, active_record);
    let active_decisions_source = decisions.replace(done_record, active_record);
    let active_review_source = review.replace(done_record, active_record);
    let active_intake_source = intake.replace(done_record, active_record);
    let active_agents_source = agents.replace(done_record, active_record);
    let start_body = task_005_proposal
        .split("```text\n### TASK-005 start record")
        .nth(1)
        .and_then(|tail| tail.split("```").next())
        .expect("TASK-005 proposal contains copy-ready start body");
    let start_offset = active_plan_source
        .find("\n### TASK-005 start record — 2026-08-26")
        .expect("active TASK-005 plan contains its exact start record");
    let phase_offset = active_plan_source[start_offset..]
        .find("\n## 6. Phases and gates")
        .map(|offset| start_offset + offset)
        .expect("TASK-005 start record ends before the phase section");
    let pending_plan = format!(
        "{}{}",
        &active_plan_source[..start_offset],
        &active_plan_source[phase_offset..]
    )
    .replacen(
        "| `TASK-005` BlobStorage/CAS primitives | `IN_PROGRESS` |",
        "| `TASK-005` BlobStorage/CAS primitives | `PENDING / READY FOR START` |",
        1,
    )
    .replace(active_record, pending_record);
    let pending_proposal = active_proposal_source.replace(
        "- Status: **ACCEPTED / ACTIVE TASK-005**",
        "- Status: **ACCEPTED / READY FOR EXPLICIT START ACTIVATION**",
    );
    let pending_specification = active_specification_source.replace(active_record, pending_record);
    let pending_decisions = active_decisions_source.replace(active_record, pending_record);
    let pending_review = active_review_source.replace(active_record, pending_record);
    let pending_intake = active_intake_source.replace(active_record, pending_record);
    let pending_agents = active_agents_source.replace(active_record, pending_record);
    validate_task_005_prestart_gate(
        &pending_plan,
        &pending_proposal,
        &pending_specification,
        &pending_decisions,
        &pending_review,
        &pending_intake,
        &pending_agents,
        &task_005_adr,
    )
    .expect("simulated accepted TASK-005 pending state must pass");
    let active_plan = format!(
        "{}\n\n### TASK-005 start record{}",
        pending_plan
            .replacen(
                "| `TASK-005` BlobStorage/CAS primitives | `PENDING / READY FOR START` |",
                "| `TASK-005` BlobStorage/CAS primitives | `IN_PROGRESS` |",
                1,
            )
            .replace(pending_record, active_record),
        start_body
    );
    let active_proposal = pending_proposal.replace(
        "- Status: **ACCEPTED / READY FOR EXPLICIT START ACTIVATION**",
        "- Status: **ACCEPTED / ACTIVE TASK-005**",
    );
    validate_task_005_prestart_gate(
        &active_plan,
        &active_proposal,
        &pending_specification.replace(pending_record, active_record),
        &pending_decisions.replace(pending_record, active_record),
        &pending_review.replace(pending_record, active_record),
        &pending_intake.replace(pending_record, active_record),
        &pending_agents.replace(pending_record, active_record),
        &task_005_adr,
    )
    .expect("copy-ready TASK-005 activation state must pass before production edits");
    let prematurely_started_task_005 = format!(
        "{pending_plan}\n\n### TASK-005 start record — invalid premature fixture\nSTATUS: IN_PROGRESS\n"
    );
    assert!(
        validate_task_005_prestart_gate(
            &prematurely_started_task_005,
            &pending_proposal,
            &pending_specification,
            &pending_decisions,
            &pending_review,
            &pending_intake,
            &pending_agents,
            &task_005_adr,
        )
        .is_err()
    );
    let stale_task_005_review = pending_review.replace(
        "TASK005_LIFECYCLE: PENDING_READY_FOR_START",
        "TASK005_LIFECYCLE: IN_PROGRESS",
    );
    assert!(
        validate_task_005_prestart_gate(
            &pending_plan,
            &pending_proposal,
            &pending_specification,
            &pending_decisions,
            &stale_task_005_review,
            &pending_intake,
            &pending_agents,
            &task_005_adr,
        )
        .is_err()
    );

    let missing_cross_task_owner = synchronized_specification.replace(
        "TASK003_AC_029_TERMINAL_OWNER: TASK-023",
        "TASK003_AC_029_TERMINAL_OWNER: UNKNOWN",
    );
    assert!(
        validate_task_003_gate_state(
            &valid_active_plan,
            &accepted_task_003_proposal,
            &missing_cross_task_owner,
            &synchronized_decisions,
            &synchronized_review,
            &synchronized_intake,
            &synchronized_agents,
        )
        .is_err()
    );

    let missing_error_taxonomy = synchronized_decisions.replace(
        "TASK003_ERROR_CODES_ADDED: IPC_TRANSPORT_ERROR; PROTOCOL_VERSION_UNSUPPORTED; DEADLINE_EXCEEDED",
        "TASK003_ERROR_CODES_ADDED: DEADLINE_EXCEEDED",
    );
    assert!(
        validate_task_003_gate_state(
            &valid_active_plan,
            &accepted_task_003_proposal,
            &synchronized_specification,
            &missing_error_taxonomy,
            &synchronized_review,
            &synchronized_intake,
            &synchronized_agents,
        )
        .is_err()
    );

    let missing_decisions_gate = synchronized_decisions.replace(
        "TASK003_CANONICAL_GATE: ACCEPTED",
        "TASK003_CANONICAL_GATE: REMOVED",
    );
    assert!(
        validate_task_003_gate_state(
            &valid_active_plan,
            &accepted_task_003_proposal,
            &synchronized_specification,
            &missing_decisions_gate,
            &synchronized_review,
            &synchronized_intake,
            &synchronized_agents,
        )
        .is_err()
    );

    let widened_authority = valid_active_plan.replace(
        "AUTHORIZED: exact §4 scope only",
        "AUTHORIZED: exact §4 scope only except Admin",
    );
    let stale_review =
        synchronized_review.replace("TASK003_LIFECYCLE: DONE", "TASK003_LIFECYCLE: PENDING");
    assert!(
        validate_task_003_gate_state(
            &widened_authority,
            &accepted_task_003_proposal,
            &synchronized_specification,
            &synchronized_decisions,
            &synchronized_review,
            &synchronized_intake,
            &synchronized_agents,
        )
        .is_err()
    );

    assert!(
        validate_task_003_gate_state(
            &valid_active_plan,
            &accepted_task_003_proposal,
            &synchronized_specification,
            &synchronized_decisions,
            &stale_review,
            &synchronized_intake,
            &synchronized_agents,
        )
        .is_err()
    );

    let duplicate_blocker_heading = format!(
        "{accepted_task_003_proposal}\n\n### `TASK003-BLOCKER-001` — duplicate fixture\n\n- Status: **RESOLVED**\n"
    );
    assert!(
        validate_task_003_gate_state(
            &valid_active_plan,
            &duplicate_blocker_heading,
            &synchronized_specification,
            &synchronized_decisions,
            &synchronized_review,
            &synchronized_intake,
            &synchronized_agents,
        )
        .is_err()
    );

    let done_plan = valid_active_plan.clone();
    let done_specification = synchronized_specification.clone();
    let done_decisions = synchronized_decisions.clone();
    let done_review = synchronized_review.clone();
    let done_intake = synchronized_intake.clone();
    let done_agents = synchronized_agents.clone();
    validate_task_003_gate_state(
        &done_plan,
        &accepted_task_003_proposal,
        &done_specification,
        &done_decisions,
        &done_review,
        &done_intake,
        &done_agents,
    )
    .expect("exact TASK-003 completion evidence must permit DONE");

    let negated_pass = done_plan.replace(
        "`AC-060`: `PASS`; EVIDENCE: TEST-FRAME-001",
        "not `AC-060`: `PASS`; EVIDENCE: TEST-FRAME-001",
    );
    assert!(
        validate_task_003_gate_state(
            &negated_pass,
            &accepted_task_003_proposal,
            &done_specification,
            &done_decisions,
            &done_review,
            &done_intake,
            &done_agents,
        )
        .is_err()
    );
    let duplicate_pass = done_plan.replacen(
        "`AC-060`: `PASS`; EVIDENCE: TEST-FRAME-001",
        "`AC-060`: `PASS`; EVIDENCE: TEST-FRAME-001\n`AC-060`: `PASS`; EVIDENCE: TEST-FRAME-001",
        1,
    );
    assert!(
        validate_task_003_gate_state(
            &duplicate_pass,
            &accepted_task_003_proposal,
            &done_specification,
            &done_decisions,
            &done_review,
            &done_intake,
            &done_agents,
        )
        .is_err()
    );

    let arbitrary_evidence = done_plan.replace(
        "`AC-060`: `PASS`; EVIDENCE: TEST-FRAME-001",
        "`AC-060`: `PASS`; EVIDENCE: pass",
    );
    assert!(
        validate_task_003_gate_state(
            &arbitrary_evidence,
            &accepted_task_003_proposal,
            &done_specification,
            &done_decisions,
            &done_review,
            &done_intake,
            &done_agents,
        )
        .is_err()
    );

    let wrong_evidence_fragment = done_plan.replace(
        "scripts/verify-task-003.sh#TEST-PROTO-001",
        "scripts/verify-task-003.sh#TEST-FRAME-001",
    );
    assert!(
        validate_task_003_gate_state(
            &wrong_evidence_fragment,
            &accepted_task_003_proposal,
            &done_specification,
            &done_decisions,
            &done_review,
            &done_intake,
            &done_agents,
        )
        .is_err()
    );

    let wrong_ci_provenance = done_plan.replace(
        "FORMAL_SECOND_UID_CI_REPOSITORY: XiaTian-X/MengXia",
        "FORMAL_SECOND_UID_CI_REPOSITORY: another/repository",
    );
    assert!(
        validate_task_003_gate_state(
            &wrong_ci_provenance,
            &accepted_task_003_proposal,
            &done_specification,
            &done_decisions,
            &done_review,
            &done_intake,
            &done_agents,
        )
        .is_err()
    );

    let malformed_ci_commit = done_plan.replace(
        "FORMAL_SECOND_UID_CI_COMMIT: 4f7bf27855b05c5080790aae3221ee10ae662431",
        "FORMAL_SECOND_UID_CI_COMMIT: not-a-commit",
    );
    assert!(
        validate_task_003_gate_state(
            &malformed_ci_commit,
            &accepted_task_003_proposal,
            &done_specification,
            &done_decisions,
            &done_review,
            &done_intake,
            &done_agents,
        )
        .is_err()
    );

    let active_without_rel_001 = valid_active_plan.replace("REL-001; REL-006", "REL-006");
    assert!(
        validate_task_003_gate_state(
            &active_without_rel_001,
            &accepted_task_003_proposal,
            &synchronized_specification,
            &synchronized_decisions,
            &synchronized_review,
            &synchronized_intake,
            &synchronized_agents,
        )
        .is_err()
    );

    let active_with_duplicate_rel_001 =
        valid_active_plan.replace("REL-001; REL-006", "REL-001; REL-001; REL-006");
    assert!(
        validate_task_003_gate_state(
            &active_with_duplicate_rel_001,
            &accepted_task_003_proposal,
            &synchronized_specification,
            &synchronized_decisions,
            &synchronized_review,
            &synchronized_intake,
            &synchronized_agents,
        )
        .is_err()
    );

    let accepted_with_noncanonical_blocker_status =
        accepted_task_003_proposal.replacen("- Status: **RESOLVED**", "- Status: **CLOSED**", 1);
    assert!(
        validate_task_003_gate_state(
            &valid_active_plan,
            &accepted_with_noncanonical_blocker_status,
            &synchronized_specification,
            &synchronized_decisions,
            &synchronized_review,
            &synchronized_intake,
            &synchronized_agents,
        )
        .is_err()
    );

    let wrong_spec_version =
        accepted_task_003_proposal.replace("SPECIFICATION v1.1.17", "SPECIFICATION v9.9.9");
    assert!(
        validate_task_003_gate_state(
            &valid_active_plan,
            &wrong_spec_version,
            &synchronized_specification,
            &synchronized_decisions,
            &synchronized_review,
            &synchronized_intake,
            &synchronized_agents,
        )
        .is_err()
    );

    let duplicate_draft_status = format!(
        "{task_003_proposal}\n> Status: **DRAFT / BLOCKED — REVIEW REQUIRED; NO IMPLEMENTATION AUTHORITY**\n"
    );
    assert!(
        validate_task_003_gate_state(
            &plan,
            &duplicate_draft_status,
            &specification,
            &decisions,
            &review,
            &intake,
            &agents,
        )
        .is_err()
    );

    let missing_task_003_decode_depth_contract = task_003_proposal.replace(
        "| `MENGXIA_MAX_DECODE_DEPTH` | 64 |",
        "| `REMOVED_DECODE_DEPTH_CONTRACT` | 64 |",
    );
    assert!(
        validate_task_003_gate_state(
            &plan,
            &missing_task_003_decode_depth_contract,
            &specification,
            &decisions,
            &review,
            &intake,
            &agents,
        )
        .is_err()
    );

    let unsafe_partial_staging_cleanup = task_003_proposal.replace(
        "A zero/partial staging file is never deleted, truncated,\n  overwritten or recreated automatically",
        "A zero/partial staging file may be deleted and recreated automatically",
    );
    assert!(
        validate_task_003_gate_state(
            &plan,
            &unsafe_partial_staging_cleanup,
            &specification,
            &decisions,
            &review,
            &intake,
            &agents,
        )
        .is_err()
    );

    let missing_task_003_cli_contract = task_003_proposal.replace(
        "### 8.3 Exact TASK-003 CLI/daemon contract",
        "### 8.3 Removed TASK-003 CLI/daemon contract",
    );
    assert!(
        validate_task_003_gate_state(
            &plan,
            &missing_task_003_cli_contract,
            &specification,
            &decisions,
            &review,
            &intake,
            &agents,
        )
        .is_err()
    );

    let task_004_proposal =
        fs::read_to_string(root.join("docs/proposals/TASK-004-GATE-PROPOSAL.md"))
            .expect("TASK-004 accepted contract is readable");
    let missing_ci_scope = task_004_proposal.replace(
        concat!(
            "- `.github/workflows/ci.yml`, limited to selecting the arm64 `macos-26` runner,\n",
            "  executing §6.1's exact fail-closed platform preflight before Cargo, and adding the\n",
            "  TASK-004 gates while preserving all existing security and TASK-001 gates;\n",
        ),
        "",
    );
    let error = validate_task_004_active_contract(
        "| `TASK-004` SQLite/migration engine | `IN_PROGRESS` | CFG-001; CFG-003; BASE-015 |",
        &missing_ci_scope,
        &BTreeMap::new(),
    )
    .expect_err("TASK-004 contract without the narrowly bounded CI scope must fail");
    assert!(
        error.contains("implementation scope is missing CI boundary"),
        "unexpected validation error: {error}"
    );

    let missing_applications_exception = task_004_proposal.replace(
        "UID `0`, GID `80` (`admin`), mode exactly `0775`",
        "UID `0`, GID `80` (`admin`), mode exactly `0755`",
    );
    let error = validate_task_004_active_contract(
        "| `TASK-004` SQLite/migration engine | `IN_PROGRESS` | CFG-001; CFG-003; BASE-015 |",
        &missing_applications_exception,
        &BTreeMap::new(),
    )
    .expect_err("TASK-004 contract without the exact /Applications exception must fail");
    assert!(
        error.contains("UID `0`, GID `80` (`admin`), mode exactly `0775`"),
        "unexpected validation error: {error}"
    );
}

fn document_text<'a>(documents: &'a [Document], file_name: &str) -> &'a str {
    &documents
        .iter()
        .find(|document| document.path.ends_with(file_name))
        .unwrap_or_else(|| panic!("missing canonical document {file_name}"))
        .text
}

fn validate_task_003_repository_gate_files(root: &Path, plan: &str) -> Result<(), String> {
    let task_row = plan
        .lines()
        .find(|line| line.starts_with("| `TASK-003` IPC, framing, Client identity |"))
        .ok_or_else(|| "TASK-003 plan row is missing".to_owned())?;
    let status = task_row
        .split('|')
        .nth(2)
        .map(str::trim)
        .ok_or_else(|| "TASK-003 plan row has no status".to_owned())?;
    if status != "`DONE`" {
        return Ok(());
    }

    let developer_path = root.join("scripts/verify-task-003.sh");
    let formal_path = root.join("scripts/verify-task-003-formal-second-uid.sh");
    let privileged_runner_path = root.join("scripts/run-task-003-second-uid.sh");
    let developer = fs::read_to_string(&developer_path)
        .map_err(|error| format!("{} is missing: {error}", developer_path.display()))?;
    let formal = fs::read_to_string(&formal_path)
        .map_err(|error| format!("{} is missing: {error}", formal_path.display()))?;
    let privileged_runner = fs::read_to_string(&privileged_runner_path)
        .map_err(|error| format!("{} is missing: {error}", privileged_runner_path.display()))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        for path in [&developer_path, &formal_path, &privileged_runner_path] {
            let metadata = fs::symlink_metadata(path)
                .map_err(|error| format!("{} metadata is unreadable: {error}", path.display()))?;
            if !metadata.file_type().is_file() || metadata.file_type().is_symlink() {
                return Err(format!(
                    "{} is not a regular non-symlink file",
                    path.display()
                ));
            }
            let mode = metadata.permissions().mode();
            if mode & 0o111 == 0 {
                return Err(format!("{} is not executable", path.display()));
            }
        }
    }

    for required in [
        "mengxia-task003-ci",
        "/usr/bin/sudo -n -- /usr/bin/env -i LC_ALL=C LANG=C /usr/bin/dscl",
        "trap task003_cleanup_second_uid EXIT",
        "cargo test -p mengxiad --bin mengxiad --locked --offline task_003_real_second_uid_peer_is_rejected_before_frame -- --exact --ignored --nocapture",
    ] {
        if !privileged_runner.contains(required) {
            return Err(format!(
                "TASK-003 privileged runner lacks required executable contract: {required}"
            ));
        }
    }
    if privileged_runner.contains("TEST-IPC-MACOS-001: PASS") {
        return Err(
            "TASK-003 privileged runner must not emit the formal verification PASS result"
                .to_owned(),
        );
    }

    validate_task_003_gate_script_mappings(&developer, &formal)
}

fn validate_task_003_gate_script_mappings(developer: &str, formal: &str) -> Result<(), String> {
    const DEVELOPER_IDS: &[&str] = &[
        "TEST-PROTO-001",
        "TEST-FRAME-001",
        "TEST-HANDSHAKE-001",
        "TEST-ENDPOINT-003",
        "TEST-CONFIG-003",
        "TEST-AUTH-001",
        "TEST-CLI-001",
        "TEST-ARCH-003",
        "TEST-SUPPLY-003",
        "TEST-DOC-003",
    ];

    fn parse(script_name: &str, script: &str) -> Result<BTreeMap<String, String>, String> {
        let mut mappings = BTreeMap::new();
        for raw_line in script.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line.contains("eval ")
                || line.contains(" sh -c ")
                || line.starts_with("sh -c ")
                || line.contains(" bash -c ")
                || line.starts_with("bash -c ")
            {
                return Err(format!(
                    "TASK-003 gate {script_name} contains forbidden shell evaluation"
                ));
            }
            let Some(mapping) = line.strip_prefix("task003_run ") else {
                continue;
            };
            if raw_line != line {
                return Err(format!(
                    "TASK-003 gate {script_name} mapping is not one exact top-level statement: {raw_line}"
                ));
            }
            let (test_id, argv) = mapping.split_once(" -- ").ok_or_else(|| {
                format!("TASK-003 gate {script_name} has a malformed mapping: {line}")
            })?;
            if test_id.is_empty()
                || test_id.bytes().any(|byte| byte.is_ascii_whitespace())
                || argv.is_empty()
                || argv.len() > 512
                || argv.chars().any(char::is_control)
                || argv.starts_with('#')
                || argv.starts_with("sh -c ")
                || argv.starts_with("bash -c ")
                || argv.starts_with("/bin/sh -c ")
                || argv.starts_with("/bin/bash -c ")
                || argv.starts_with("/usr/bin/env sh -c ")
                || argv.starts_with("/usr/bin/env bash -c ")
                || !(argv.starts_with("cargo ")
                    || argv.starts_with("./scripts/")
                    || (test_id == "TEST-SUPPLY-003" && argv == "ci_supply"))
            {
                return Err(format!(
                    "TASK-003 gate {script_name} has an unsafe mapping: {line}"
                ));
            }
            if mappings
                .insert(test_id.to_owned(), argv.to_owned())
                .is_some()
            {
                return Err(format!(
                    "TASK-003 gate {script_name} maps {test_id} more than once"
                ));
            }
        }
        Ok(mappings)
    }

    let developer_mappings = parse("developer", developer)?;
    let expected_developer: BTreeSet<_> = DEVELOPER_IDS.iter().map(|id| (*id).to_owned()).collect();
    let actual_developer: BTreeSet<_> = developer_mappings.keys().cloned().collect();
    if actual_developer != expected_developer {
        return Err(format!(
            "TASK-003 developer gate mapping differs: expected {expected_developer:?}, got {actual_developer:?}"
        ));
    }

    let formal_mappings = parse("formal", formal)?;
    if formal_mappings.len() != 1 || !formal_mappings.contains_key("TEST-IPC-MACOS-001") {
        return Err(
            "TASK-003 formal gate must map exactly TEST-IPC-MACOS-001 with non-empty argv"
                .to_owned(),
        );
    }
    if formal_mappings
        .get("TEST-IPC-MACOS-001")
        .map(String::as_str)
        != Some("./scripts/run-task-003-second-uid.sh")
    {
        return Err(
            "TASK-003 formal gate must map TEST-IPC-MACOS-001 to the exact privileged runner"
                .to_owned(),
        );
    }

    let aggregate_positions: Vec<_> = formal
        .lines()
        .enumerate()
        .filter(|(_, line)| *line == "./scripts/verify-task-003.sh")
        .map(|(index, _)| index)
        .collect();
    let formal_mapping_position = formal
        .lines()
        .position(|line| line.starts_with("task003_run TEST-IPC-MACOS-001 -- "))
        .ok_or_else(|| "TASK-003 formal mapping statement is missing".to_owned())?;
    if aggregate_positions.len() != 1 || aggregate_positions[0] >= formal_mapping_position {
        return Err(
            "TASK-003 formal gate must invoke the exact developer aggregate once before its owned mapping"
                .to_owned(),
        );
    }

    Ok(())
}

fn load_documents(spec_directory: &Path) -> Vec<Document> {
    let mut paths = Vec::new();
    collect_markdown_paths(spec_directory, &mut paths);
    paths.sort();
    paths
        .into_iter()
        .map(|path| Document {
            text: fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display())),
            path,
        })
        .collect()
}

fn collect_markdown_paths(directory: &Path, paths: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(directory)
        .unwrap_or_else(|error| panic!("failed to read {}: {error}", directory.display()))
    {
        let path = entry.expect("directory entry is readable").path();
        if path.is_dir() {
            collect_markdown_paths(&path, paths);
        } else if path.extension().is_some_and(|extension| extension == "md") {
            paths.push(path);
        }
    }
}

fn collect_definitions(documents: &[Document]) -> Result<BTreeMap<String, PathBuf>, String> {
    let mut definitions = BTreeMap::new();
    for document in documents {
        for line in document.text.lines() {
            if let Some(id) = canonical_definition(&document.path, line)
                && let Some(previous) = definitions.insert(id.clone(), document.path.clone())
            {
                return Err(format!(
                    "duplicate canonical definition {id}: {} and {}",
                    previous.display(),
                    document.path.display()
                ));
            }
        }
    }
    Ok(definitions)
}

fn collect_definitions_for_test(
    documents: &[Document],
    definition: &str,
) -> Result<BTreeMap<String, PathBuf>, String> {
    let mut definitions = BTreeMap::new();
    for document in documents {
        for line in document.text.lines().filter(|line| *line == definition) {
            if let Some(previous) = definitions.insert(line.to_owned(), document.path.clone()) {
                return Err(format!(
                    "duplicate canonical definition {line}: {} and {}",
                    previous.display(),
                    document.path.display()
                ));
            }
        }
    }
    Ok(definitions)
}

fn canonical_definition(path: &Path, line: &str) -> Option<String> {
    let file_name = path.file_name()?.to_str()?;
    let trimmed = line.trim();
    let first_id = extract_ids(trimmed).into_iter().next()?;
    let namespace = namespace(&first_id)?;

    if file_name == "IMPLEMENTATION_SPEC.md" {
        let table_definition = trimmed.starts_with(&format!("| `{first_id}` |"));
        let heading_definition = trimmed.starts_with(&format!("### `{first_id}`"));
        let bare_acceptance = namespace == "AC" && trimmed == first_id;
        let table_namespaces = [
            "G", "REQ", "DATA", "API", "SEC", "REL", "PERF", "OPS", "CFG", "TEST", "OQ", "DEC",
            "RISK", "SRC",
        ];
        if (table_definition && table_namespaces.contains(&namespace))
            || (heading_definition && ["TASK", "CONFLICT"].contains(&namespace))
            || bare_acceptance
        {
            return Some(first_id);
        }
    } else if file_name == "IMPLEMENTATION_REVIEW.md"
        && trimmed.starts_with(&format!("| `{first_id}` |"))
        && ["FUNC", "REVIEW"].contains(&namespace)
    {
        return Some(first_id);
    } else if file_name == "DECISIONS.md" {
        if namespace == "BASE" && trimmed.starts_with(&format!("| `{first_id}` |")) {
            return Some(first_id);
        }
        if (namespace == "BASELINE"
            || first_id.starts_with("REVIEW-CONFLICT-")
            || first_id.starts_with("REVIEW-GAP-"))
            && trimmed.starts_with(&format!("### `{first_id}`"))
        {
            return Some(first_id);
        }
    } else if file_name.starts_with("ADR-")
        && namespace == "ADR"
        && trimmed.starts_with(&format!("# {first_id}:"))
    {
        return Some(first_id);
    }
    None
}

fn validate_references(text: &str, definitions: &BTreeMap<String, PathBuf>) -> Result<(), String> {
    let unknown: Vec<_> = extract_ids(text)
        .into_iter()
        .filter(|id| !definitions.contains_key(id))
        .collect();
    if unknown.is_empty() {
        Ok(())
    } else {
        Err(format!("unknown references: {unknown:?}"))
    }
}

fn validate_ranges(text: &str, definitions: &BTreeMap<String, PathBuf>) -> Result<(), String> {
    let mut remaining = text;
    while let Some(separator) = remaining.find("..") {
        let left_text = &remaining[..separator];
        let right_text = &remaining[separator + 2..];
        let left_token = left_text
            .split(|character: char| {
                character.is_whitespace() || "`.,;:()[]{}|".contains(character)
            })
            .next_back()
            .unwrap_or_default();
        let right_token = right_text
            .split(|character: char| {
                character.is_whitespace() || "`.,;:()[]{}|".contains(character)
            })
            .next()
            .unwrap_or_default();
        let left = parse_exact_id(left_token);
        let right = parse_exact_id(right_token);
        let looks_like_bare_stable_number = |token: &str| {
            (3..=4).contains(&token.len()) && token.bytes().all(|byte| byte.is_ascii_digit())
        };
        if left.is_none()
            && right.is_none()
            && !looks_like_bare_stable_number(left_token)
            && !looks_like_bare_stable_number(right_token)
        {
            remaining = right_text;
            continue;
        }
        let left = left.ok_or_else(|| {
            format!("malformed range left endpoint near {left_token}..{right_token}")
        })?;
        let right = right.ok_or_else(|| {
            format!("malformed range right endpoint near {left_token}..{right_token}")
        })?;
        let (left_namespace, left_number) = split_id(&left)?;
        let (right_namespace, right_number) = split_id(&right)?;
        if left_namespace != right_namespace || left_number > right_number {
            return Err(format!("invalid stable-ID range {left}..{right}"));
        }
        let width = left.rsplit('-').next().expect("ID has number").len();
        for number in left_number..=right_number {
            let expanded = format!("{left_namespace}-{number:0width$}");
            if !definitions.contains_key(&expanded) {
                return Err(format!(
                    "range {left}..{right} expands to unknown {expanded}"
                ));
            }
        }
        remaining = right_text;
    }
    Ok(())
}

fn validate_task_001_record(
    plan: &str,
    definitions: &BTreeMap<String, PathBuf>,
) -> Result<(), String> {
    let heading = "### TASK-001 start record";
    let start = plan
        .find(heading)
        .ok_or_else(|| "missing TASK-001 start record".to_owned())?;
    let record = &plan[start..];
    let end = record
        .find("\n### ")
        .or_else(|| record.find("\n## "))
        .unwrap_or(record.len());
    let record = &record[..end];
    if record.contains("..") {
        return Err("task-start evidence must enumerate IDs, not ranges".to_owned());
    }
    validate_references(record, definitions)?;
    for required in [
        "FUNC-001",
        "SEC-020",
        "DATA-006",
        "AC-050",
        "AC-051",
        "AC-052",
        "AC-053",
        "AC-054",
        "TEST-BOOT-001",
        "TEST-BOOT-002",
        "TEST-ARCH-001",
        "TEST-NAME-001",
        "TEST-SUPPLY-001",
        "TEST-DOC-001",
    ] {
        if !extract_ids(record).iter().any(|id| id == required) {
            return Err(format!("TASK-001 start record is missing {required}"));
        }
    }
    let in_progress = plan.contains("| `TASK-001` Repository bootstrap | `IN_PROGRESS` |");
    let done = plan.contains("| `TASK-001` Repository bootstrap | `DONE` |");
    if !in_progress && !done {
        return Err("TASK-001 is not lifecycle-active as IN_PROGRESS or DONE".to_owned());
    }
    if done {
        let completion = plan
            .split("### TASK-001 completion record")
            .nth(1)
            .ok_or_else(|| "DONE task is missing its completion record".to_owned())?;
        for required in [
            "AC-050",
            "AC-051",
            "AC-052",
            "AC-053",
            "AC-054",
            "TEST-BOOT-001",
            "TEST-BOOT-002",
            "TEST-ARCH-001",
            "TEST-NAME-001",
            "TEST-SUPPLY-001",
            "TEST-DOC-001",
            "SEC-020",
        ] {
            let pass_evidence = format!("`{required}`: `PASS`");
            if !completion.contains(&pass_evidence) {
                return Err(format!("DONE task lacks PASS evidence for {required}"));
            }
        }
    }
    Ok(())
}

fn validate_task_001_dependencies(decisions: &str, adr: &str) -> Result<(), String> {
    let accepted_question = decisions
        .lines()
        .any(|line| line.starts_with("| `OQ-003` |") && line.contains("`ACCEPTED / ADR-0003`"));
    let accepted_adr = adr.starts_with("# ADR-0003:") && adr.contains("- Status: ACCEPTED");
    if accepted_question && accepted_adr {
        Ok(())
    } else {
        Err("OQ-003 and ADR-0003 must both remain accepted".to_owned())
    }
}

fn validate_task_dependency_graph(plan: &str) -> Result<(), String> {
    let mut graph = BTreeMap::<String, BTreeSet<String>>::new();
    for line in plan.lines().filter(|line| line.starts_with("| `TASK-")) {
        let cells: Vec<_> = line.split('|').map(str::trim).collect();
        if cells.len() < 6 {
            return Err(format!("malformed task table row: {line}"));
        }
        let task_ids: Vec<_> = extract_ids(cells[1])
            .into_iter()
            .filter(|id| id.starts_with("TASK-"))
            .collect();
        if task_ids.len() != 1 {
            return Err(format!("task row must define exactly one task: {line}"));
        }
        let dependencies = extract_ids(cells[4])
            .into_iter()
            .filter(|id| id.starts_with("TASK-"))
            .collect();
        if graph.insert(task_ids[0].clone(), dependencies).is_some() {
            return Err(format!("duplicate task row: {}", task_ids[0]));
        }
    }

    for (task, dependencies) in &graph {
        for dependency in dependencies {
            if !graph.contains_key(dependency) {
                return Err(format!("{task} references unknown dependency {dependency}"));
            }
        }
    }

    let mut visiting = BTreeSet::new();
    let mut visited = BTreeSet::new();
    for task in graph.keys() {
        visit_task_dependency(task, &graph, &mut visiting, &mut visited)?;
    }

    const REQUIRED_EDGES: &[(&str, &[&str])] = &[
        ("TASK-003", &["TASK-004"]),
        ("TASK-004", &["TASK-002"]),
        ("TASK-006", &["TASK-004", "TASK-005"]),
        ("TASK-007", &["TASK-003", "TASK-005", "TASK-006"]),
        ("TASK-011", &["TASK-003", "TASK-010"]),
    ];
    for (task, required_dependencies) in REQUIRED_EDGES {
        let dependencies = graph
            .get(*task)
            .ok_or_else(|| format!("missing required task row {task}"))?;
        for dependency in *required_dependencies {
            if !dependencies.contains(*dependency) {
                return Err(format!(
                    "accepted downstream edge is missing: {task} -> {dependency}"
                ));
            }
        }
    }
    Ok(())
}

fn validate_future_task_acceptance_alignment(
    specification: &str,
    plan: &str,
) -> Result<(), String> {
    for (task, next_task, specification_marker, plan_marker) in [
        (
            "TASK-007",
            "TASK-008",
            "Acceptance: AC-001..AC-009;",
            "AC-001..AC-009",
        ),
        (
            "TASK-010",
            "TASK-011",
            "Acceptance: AC-098, AC-099 and AC-100;",
            "AC-098..AC-100",
        ),
    ] {
        let section = task_section(specification, task, next_task)?;
        if !section.contains(specification_marker) {
            return Err(format!(
                "{task} specification section is missing exact acceptance mapping {specification_marker}"
            ));
        }
        let row = plan
            .lines()
            .find(|line| line.starts_with(&format!("| `{task}` ")))
            .ok_or_else(|| format!("{task} plan row is missing"))?;
        if !row.contains(plan_marker) {
            return Err(format!(
                "{task} plan row is missing exact acceptance mapping {plan_marker}"
            ));
        }
    }

    for (task, next_task, specification_markers, plan_markers) in [
        (
            "TASK-012",
            "TASK-013",
            &[
                "Acceptance: terminal AC-021 and AC-022; contributes sandbox fail-closed/no-launch evidence to AC-020 and direct-socket-denial evidence to AC-023; neither AC-020 nor AC-023 receives terminal PASS here.",
                "Tests: AC-021, AC-022, managed-object/path-replacement launch proof, no-unsandboxed-launch evidence for AC-020, direct-socket-denial evidence for AC-023 and per-OS attacks; persisted audit/activation composition and Broker authorization retain their later terminal owners.",
            ][..],
            &[
                "terminal AC-021/AC-022",
                "contributes no-launch evidence to AC-020 and direct-socket denial to AC-023",
                "no terminal AC-020/AC-023 claim",
            ][..],
        ),
        (
            "TASK-013",
            "TASK-014",
            &[
                "Acceptance: terminal AC-020, AC-024, AC-026, AC-027 and AC-028; contributes caller-bound Asset Broker and Lease enforcement to AC-023, whose terminal owner is TASK-016.",
                "Tests: persisted SANDBOX_UNAVAILABLE audit/activation proof for AC-020;",
            ][..],
            &[
                "terminal AC-020, AC-024, AC-026, AC-027, AC-028",
                "contributes Asset Broker/Lease evidence to AC-023",
            ][..],
        ),
        (
            "TASK-016",
            "TASK-017",
            &[
                "Acceptance: terminal AC-023, AC-025 and AC-044;",
                "Tests: complete AC-023 composition across EgressAuthorization plus Network/Asset Broker",
            ][..],
            &[
                "terminal AC-023/AC-025/AC-044",
                "complete EgressAuthorization + Network/Asset Broker composition",
            ][..],
        ),
    ] {
        let section = task_section(specification, task, next_task)?;
        let row = plan
            .lines()
            .find(|line| line.starts_with(&format!("| `{task}` ")))
            .ok_or_else(|| format!("{task} plan row is missing"))?;
        for marker in specification_markers {
            if !section.contains(marker) {
                return Err(format!(
                    "{task} specification section is missing terminal/contributor mapping: {marker}"
                ));
            }
        }
        for marker in plan_markers {
            if !row.contains(marker) {
                return Err(format!(
                    "{task} plan row is missing terminal/contributor mapping: {marker}"
                ));
            }
        }
    }
    Ok(())
}

fn validate_post_task_005_document_consistency(
    specification: &str,
    plan: &str,
    decisions: &str,
    review: &str,
    intake: &str,
) -> Result<(), String> {
    let current_state = specification
        .split("### 0.4 Current task parameters")
        .nth(1)
        .and_then(|tail| tail.split("### 0.5 Stable verification identifiers").next())
        .ok_or_else(|| "Specification current-task parameter section is missing".to_owned())?;
    for required in [
        "TASK-001/TASK-002/TASK-004/TASK-003/TASK-005/TASK-006/TASK-007/TASK-008/TASK-009 已完成",
        "reviewed `macos-26` formal CI runs `33073580258`, `33257331689`, `33401785647`, `33482363576`, `34188886713` and `34552988098`",
        "TASK-010 foundation、TASK-011 and MAINT-001 verified complete；completed-task implementation authority is `NONE`",
    ] {
        if !current_state.contains(required) {
            return Err(format!(
                "Specification current state is missing completed or active task evidence: {required}"
            ));
        }
    }
    if current_state.contains("等待 reviewed") {
        return Err(
            "Specification current state still says TASK-005 awaits reviewed CI".to_owned(),
        );
    }

    let conflict_004 = specification
        .split("### `CONFLICT-004`")
        .nth(1)
        .and_then(|tail| tail.split("## 24. Open Questions").next())
        .ok_or_else(|| "Specification CONFLICT-004 section is missing".to_owned())?;
    for required in [
        "reviewed `macos-26` formal CI run `33073580258`",
        "Status: RESOLVED / CONFIRMED BY ADR-0007 / IMPLEMENTED / VERIFIED.",
    ] {
        if !conflict_004.contains(required) {
            return Err(format!(
                "Specification CONFLICT-004 lacks verified completion disposition: {required}"
            ));
        }
    }
    if conflict_004.contains("IMPLEMENTATION EXPECTED_GAP") {
        return Err("Specification CONFLICT-004 retains a closed implementation gap".to_owned());
    }

    let specification_dependencies = specification_task_dependencies(specification)?;
    let plan_dependencies = plan_task_dependencies(plan)?;
    for task_number in 1..=23 {
        let task = format!("TASK-{task_number:03}");
        let specification_set = specification_dependencies
            .get(&task)
            .ok_or_else(|| format!("Specification is missing dependency set for {task}"))?;
        let plan_set = plan_dependencies
            .get(&task)
            .ok_or_else(|| format!("Plan is missing dependency set for {task}"))?;
        if specification_set != plan_set {
            return Err(format!(
                "{task} dependency mismatch: Specification={specification_set:?}, Plan={plan_set:?}"
            ));
        }
    }

    let task_010 = task_section(specification, "TASK-010", "TASK-011")?;
    if !task_010.contains(
        "OQ-010 is not a foundation dependency because TASK-010 exposes no privileged effect",
    ) {
        return Err(
            "TASK-010 Specification body must keep OQ-010 outside its pure foundation".to_owned(),
        );
    }
    if !specification.contains(
        "RuntimeDependency execution MUST resolve only from an exact managed content-addressed object whose current length/digest and object-to-launched-image binding are verified; a manifest/DB host path, ambient PATH lookup or last-moment pathname hash is not execution authority.",
    ) {
        return Err(
            "SEC-009 must retain managed executable identity instead of durable path authority"
                .to_owned(),
        );
    }
    if !specification
        .contains("ACQUIRED → INSPECTED → VERIFIED → PENDING_APPROVAL → STAGED → ACTIVE")
        || specification
            .contains("ACQUIRED → VERIFIED → INSPECTED → PENDING_APPROVAL → STAGED → ACTIVE")
    {
        return Err(
            "Plugin package lifecycle must inspect before managed dependency verification"
                .to_owned(),
        );
    }
    let task_010_plan_row = plan
        .lines()
        .find(|line| line.starts_with("| `TASK-010` Plugin package foundation |"))
        .ok_or_else(|| "Plan TASK-010 row is missing".to_owned())?;
    if !task_010_plan_row.contains("OQ-010 not required")
        || !task_010_plan_row.contains("AC-098..AC-100")
    {
        return Err("Plan TASK-010 row must retain the pure foundation boundary".to_owned());
    }
    let task_013 = task_section(specification, "TASK-013", "TASK-014")?;
    for required in [
        "Dependencies: TASK-007, TASK-008, TASK-009, completed TASK-010 foundation, TASK-012; OQ-010 accepted",
        "Acceptance: terminal AC-020, AC-024, AC-026, AC-027 and AC-028; contributes caller-bound Asset Broker and Lease enforcement to AC-023, whose terminal owner is TASK-016.",
        "ordinary-Client privileged-dispatch denial boundary",
    ] {
        if !task_013.contains(required) {
            return Err(format!(
                "TASK-013 Specification body lacks accepted synchronization: {required}"
            ));
        }
    }
    if task_013.contains("AC-029") {
        return Err("TASK-013 must not claim terminal AC-029 ownership".to_owned());
    }

    let task_008 = task_section(specification, "TASK-008", "TASK-009")?;
    for required in [
        "FUNC-003",
        "API-010",
        "API-011",
        "OPS-001",
        "OPS-002",
        "OPS-003",
        "OPS-004",
        "InspectAsset/ListAssets",
        "MaterializeAsset",
        "fatal local-store invariant failure remains fail-closed",
    ] {
        if !task_008.contains(required) {
            return Err(format!(
                "TASK-008 lacks the corrected Asset/observability ownership: {required}"
            ));
        }
    }
    let task_009 = task_section(specification, "TASK-009", "TASK-010")?;
    for required in [
        "Dependencies: TASK-006 DONE; TASK-008 DONE; REVIEW-GAP-005 CLOSED; ADR-0012 ACCEPTED.",
        "Migrations 0000/0001 remain byte-immutable",
        "accepted proposal v0.1.5 §§2–12 exactly",
        "remaining Asset revision/lifecycle product operations",
    ] {
        if !task_009.contains(required) {
            return Err(format!(
                "TASK-009 lacks the corrected outcome/Asset lifecycle gate: {required}"
            ));
        }
    }

    let task_017_row = plan
        .lines()
        .find(|line| line.starts_with("| `TASK-017` Provider selection gate |"))
        .ok_or_else(|| "Plan TASK-017 row is missing".to_owned())?;
    if !task_017_row.contains("closes OQ-005 through its accepted Provider-selection ADRs")
        || task_017_row.contains("TASK-016; OQ-005")
    {
        return Err("Plan must treat OQ-005 as TASK-017 output, not its prerequisite".to_owned());
    }
    let oq_005_row = decisions
        .lines()
        .find(|line| line.starts_with("| `OQ-005` |"))
        .ok_or_else(|| "Decisions OQ-005 row is missing".to_owned())?;
    if !oq_005_row.contains("TASK-018..TASK-020")
        || !oq_005_row.contains("由 TASK-017 的 accepted Provider-selection ADR 关闭")
    {
        return Err("Decisions must assign OQ-005 closure to TASK-017 before adapters".to_owned());
    }

    let task_005_completion = plan
        .split("### TASK-005 completion record — 2026-08-27")
        .nth(1)
        .and_then(|tail| tail.split("## 6. Phases and gates").next())
        .ok_or_else(|| "Plan TASK-005 completion record is missing".to_owned())?;
    for required in [
        "`AC-074`: `PASS` — source-free typed configuration",
        "`AC-075`: `PASS` — Blob root, fixed Library binding, internal directories/files",
        "`AC-076`: `PASS` — the retained regular-file handle, before/after identity",
        "`AC-077`: `PASS` — SHA-256 and exact length use one O(buffer) stream",
        "`AC-078`: `PASS` — one atomic logical/physical admission",
        "`AC-079`: `PASS` — exact-case no-replace promotion, rehash, sync ordering",
        "`AC-080`: `PASS` — every named crash/fault prefix",
        "`AC-081`: `PASS` — joined workers/channels",
    ] {
        if !task_005_completion.contains(required) {
            return Err(format!(
                "Plan TASK-005 completion evidence is not aligned to its canonical AC: {required}"
            ));
        }
    }

    let review_019 = review
        .lines()
        .find(|line| line.starts_with("| `REVIEW-019` |"))
        .ok_or_else(|| "Review REVIEW-019 disposition row is missing".to_owned())?;
    if !review_019.contains("TASK-001 through TASK-009 are complete")
        || !review_019.contains("no later task is authorized")
    {
        return Err("Review current disposition omits completed TASK-009".to_owned());
    }

    let task_004_intake = intake
        .lines()
        .find(|line| line.starts_with("| TASK-001/TASK-002 已完成；workspace"))
        .ok_or_else(|| "Intake TASK-004 repository-fact row is missing".to_owned())?;
    if !task_004_intake.contains("reviewed runner-XIP formal CI run `32695815747`")
        || !task_004_intake.contains("`FACT / VERIFIED`")
        || !task_004_intake.contains("TASK-004 `DONE`")
        || task_004_intake.contains("ACTIVE TASK-004")
    {
        return Err("Intake retains stale TASK-004 active/formal-pending state".to_owned());
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn validate_task_011_start_gate(
    proposal: &str,
    adr: &str,
    specification: &str,
    decisions: &str,
    review: &str,
    plan: &str,
    intake: &str,
    agents: &str,
) -> Result<(), String> {
    let records = lifecycle::parse(
        &fs::read_to_string(
            support::workspace_root().join("docs/spec/task-lifecycle-records.toml"),
        )
        .map_err(|error| error.to_string())?,
    )?;
    for required in [
        "status: \"ACCEPTED_COMPLETED_INCORPORATED_BY_CANONICAL_SPECIFICATION_1_1_53\"",
        "version: \"0.1.2\"",
        "TASK011_CANONICAL_GATE: ACCEPTED",
        "TASK011_LIFECYCLE: DONE",
        "TASK011_IMPLEMENTATION_AUTHORITY: NONE",
        "TASK011_OQ006_PLUGIN_CAPS: ACCEPTED_TASK011_SUBSCOPE_ADR_0017",
        "TASK011_INDEPENDENT_REVIEW: PASS_2026_09_13",
        "TASK011_REMAINING_GATES: NONE_BEFORE_STEP_1",
        "## 10. Exact candidate file scope",
        "## 13. Active start record",
        "TASK011_ACCEPTANCE: AC-101,AC-102,AC-103",
        "TASK011_REQUIREMENTS: API-001; API-002; API-004; SEC-005; SEC-017; SEC-020; SEC-021; REL-001; REL-006; CFG-001; CFG-003",
        "MENGXIA_PLUGIN_LOG_BYTES` | 1048576",
        "one live child permitted at a time",
        "TASK-012 retains all production process and process-tree limits",
        "scripts/ci-task-011-mappings.txt",
        "docs/spec/task-lifecycle-records.toml",
        "## 18. Formal completion evidence",
        "EXACT_PR_HEAD: fc817200d2a60c88c4d16cc5e4c60a6be2dd1cbf",
        "REVIEWED_PR_RUN: 34761111053",
        "MERGED_MAIN_HEAD: 8416e01335e4fb8ff58e3381cf888fbcf69b9005",
        "MERGED_MAIN_RUN: 34761648787",
        "REQUIRED_UNEXECUTED_TESTS: NONE",
        "READINESS: TASK_011_COMPLETED_NO_ACTIVE_AUTHORITY",
    ] {
        if !proposal.contains(required) {
            return Err(format!(
                "TASK-011 proposal lacks accepted contract: {required}"
            ));
        }
    }
    for forbidden in [
        "TASK011_CANONICAL_GATE: DRAFT",
        "TASK011_LIFECYCLE: BLOCKED",
        "TASK011_OQ006_PLUGIN_CAPS: CANDIDATE_NOT_ACCEPTED",
        "TASK011_INDEPENDENT_REVIEW: PENDING",
        "START_RECORD: NOT_CREATED",
        "MENGXIA_PLUGIN_STDERR_TOTAL_BYTES",
    ] {
        if proposal.contains(forbidden) {
            return Err(format!(
                "TASK-011 proposal retains stale contract: {forbidden}"
            ));
        }
    }
    for required in [
        "# ADR-0017: TASK-011 private Plugin protocol and bounded host session",
        "- Status: ACCEPTED",
        "TASK-011 implements only proposal v0.1.2",
        "This closes only TASK-011's protocol/log/session and test-process-fan-out portion",
    ] {
        if !adr.contains(required) {
            return Err(format!("ADR-0017 lacks accepted boundary: {required}"));
        }
    }
    for (name, text) in [
        ("Specification", specification),
        ("Decisions", decisions),
        ("Review", review),
        ("Plan", plan),
        ("Intake", intake),
        ("AGENTS", agents),
    ] {
        for required in [
            "TASK011_CANONICAL_GATE: ACCEPTED",
            "TASK011_LIFECYCLE: DONE",
            "TASK011_IMPLEMENTATION_AUTHORITY: NONE",
        ] {
            if !text.contains(required) {
                return Err(format!(
                    "{name} lacks TASK-011 completion marker: {required}"
                ));
            }
        }
    }
    if proposal.contains("READINESS: READY_TO_IMPLEMENT_TASK_011") {
        return Err("TASK-011 proposal retains stale implementation readiness".to_owned());
    }
    if !specification.contains(&format!(
        "version: \"{}\"",
        records["versions.specification"]
    )) || !decisions.contains(&format!("version: \"{}\"", records["versions.decisions"]))
        || !review.contains(&format!("version: \"{}\"", records["versions.review"]))
        || !review.contains(&format!(
            "reviewed_spec: \"IMPLEMENTATION_SPEC.md v{}\"",
            records["versions.specification"]
        ))
        || !plan.contains(&format!("version: \"{}\"", records["versions.plan"]))
        || !plan.contains(&format!(
            "source_of_truth: \"IMPLEMENTATION_SPEC.md v{}\"",
            records["versions.specification"]
        ))
        || !plan.contains(&format!(
            "review: \"IMPLEMENTATION_REVIEW.md v{}\"",
            records["versions.review"]
        ))
        || !intake.contains(&format!("version: \"{}\"", records["versions.intake"]))
    {
        return Err("TASK-011 document versions are not synchronized".to_owned());
    }
    let task = task_section(specification, "TASK-011", "TASK-012")?;
    for required in [
        "Status: DONE under accepted proposal v0.1.2, ADR-0017",
        "reviewed PR run `34761111053` and merged-main run `34761648787`",
        "Acceptance: AC-101, AC-102 and AC-103.",
        "Tests: §20.0.10 exact twelve stable TASK-011 IDs.",
        "production process spawn/kill/sandbox/Broker/Admin/DB/CAS",
    ] {
        if !task.contains(required) {
            return Err(format!("canonical TASK-011 definition lacks: {required}"));
        }
    }
    for required in [
        "### 19.12 TASK-011 private Plugin protocol",
        "AC-101\nGiven a host-bound private Plugin session",
        "AC-102\nGiven frame, decode, queue, session, stderr and deadline inputs",
        "AC-103\nGiven the test-only hostile Plugin emits malformed",
        "### 20.0.10 Stable TASK-011 private-protocol test registry",
        "`MENGXIA_PLUGIN_FRAME_BYTES` | no | no | `262144`",
        "`MENGXIA_PLUGIN_LOG_BYTES` | no | no | `1048576`",
        "CLOSED for TASK-002..TASK-005 and TASK-011; YES for TASK-012/TASK-016 and release",
    ] {
        if !specification.contains(required) {
            return Err(format!(
                "Specification lacks TASK-011 authority: {required}"
            ));
        }
    }
    let test_ids = [
        "TEST-PROTO-011",
        "TEST-WIRE-011",
        "TEST-AUTHORITY-011",
        "TEST-BOUNDS-011",
        "TEST-QUEUE-011",
        "TEST-STDERR-011",
        "TEST-DEADLINE-011",
        "TEST-LIFECYCLE-011",
        "TEST-HOSTILE-011",
        "TEST-ARCH-011",
        "TEST-SUPPLY-011",
        "TEST-DOC-011",
    ];
    for test_id in test_ids {
        if specification
            .lines()
            .filter(|line| line.starts_with(&format!("| `{test_id}` |")))
            .count()
            != 1
        {
            return Err(format!("{test_id} must have one canonical registry row"));
        }
    }
    let plan_row = plan
        .lines()
        .find(|line| line.starts_with("| `TASK-011` Plugin protocol/hostile fixture |"))
        .ok_or_else(|| "Plan TASK-011 row is missing".to_owned())?;
    for required in [
        "`DONE`",
        "ADR-0017",
        "AC-101..AC-103",
        "Caller-supplied",
        "`34761111053`/`34761648787` PASS",
    ] {
        if !plan_row.contains(required) {
            return Err(format!("Plan TASK-011 row lacks: {required}"));
        }
    }
    if !plan.contains("### TASK-011 start record — 2026-09-13")
        || !plan.contains("This record is the sole TASK-011 implementation authority")
        || !plan.contains("### TASK-011 completion record — 2026-09-13")
        || !review.contains("TASK-011 PRIVATE PROTOCOL DONE / WHOLE V1 NOT READY")
        || !decisions.contains("`BASE-021`")
        || !agents.contains("TASK011_PROPOSAL_VERSION: 0.1.2")
        || !intake.contains("TASK011_DECISION: ADR-0017 ACCEPTED")
    {
        return Err("TASK-011 completion evidence is incomplete".to_owned());
    }
    let completion = plan
        .split("### TASK-011 completion record — 2026-09-13")
        .nth(1)
        .and_then(|tail| tail.split("\n## 6. Phases and gates").next())
        .ok_or_else(|| "TASK-011 completion record body is missing".to_owned())?;
    for required in [
        "TASK011_EXACT_PR_HEAD: fc817200d2a60c88c4d16cc5e4c60a6be2dd1cbf",
        "TASK011_REVIEWED_PR_RUN: 34761111053",
        "TASK011_REVIEWED_PR_CODEQL_RUN: 34761109339",
        "TASK011_MERGED_MAIN_HEAD: 8416e01335e4fb8ff58e3381cf888fbcf69b9005",
        "TASK011_MERGED_MAIN_RUN: 34761648787",
        "TASK011_MERGED_MAIN_CODEQL_RUN: 34761648812",
        "REQUIRED_UNEXECUTED_TESTS: NONE",
        "Lifecycle: TASK-011 is `DONE`; implementation authority is",
    ] {
        if !completion.contains(required) {
            return Err(format!("TASK-011 completion record lacks: {required}"));
        }
    }
    for id in ["AC-101", "AC-102", "AC-103"].iter().chain(test_ids.iter()) {
        if !extract_ids(completion)
            .iter()
            .any(|observed| observed == id)
        {
            return Err(format!("TASK-011 completion record is missing {id}"));
        }
    }
    for (name, text) in [
        ("Specification", specification),
        ("Review", review),
        ("Intake", intake),
        ("AGENTS", agents),
    ] {
        for forbidden in [
            "TASK011_LIFECYCLE: IN_PROGRESS",
            "TASK011_IMPLEMENTATION_AUTHORITY: TASK_011_PRIVATE_PROTOCOL_ONLY",
        ] {
            if text.contains(forbidden) {
                return Err(format!("{name} retains stale TASK-011 state: {forbidden}"));
            }
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn validate_task_010_review_candidate(
    proposal: &str,
    adr: &str,
    specification: &str,
    decisions: &str,
    review: &str,
    plan: &str,
    intake: &str,
    agents: &str,
) -> Result<(), String> {
    let records = lifecycle::parse(
        &fs::read_to_string(
            support::workspace_root().join("docs/spec/task-lifecycle-records.toml"),
        )
        .map_err(|e| e.to_string())?,
    )?;
    for required in [
        "version: \"0.2.3\"",
        "TASK010_CANONICAL_GATE: ACCEPTED",
        "TASK010_LIFECYCLE: DONE",
        "TASK010_IMPLEMENTATION_AUTHORITY: NONE",
        "TASK010_INDEPENDENT_REVIEW: PASS_2026_09_11",
        "TASK010_DEPENDENCY_PREFLIGHT: PASS_ISOLATED_FINAL_MANIFEST_GRAPH",
        "## 16. Formal completion evidence",
        "EXACT_REVIEWED_HEAD: e2311ed1dea992ce85db2547a1af799d0d8cf045",
        "REVIEWED_MACOS_26_RUN: 34667611801",
        "REQUIRED_UNEXECUTED_TESTS: NONE",
        "REVIEW-CONFLICT-054",
        "REVIEW-CONFLICT-055",
        "### 4.1 Exact preflight `deny.toml` delta",
        "### 4.2 Exact added registry inventory",
        "No other license, skip or feature entry is part of the reviewed delta",
        "keep `MIT-0` out of the global `licenses.allow` list",
        "borrow-or-share@0.2.4",
        "mengxia-plugin-security = { path = \"../mengxia-plugin-security\", version = \"=0.1.0\" }",
        "`MANIFEST_INVALID`. `MANIFEST_INVALID` also covers",
        "every instance failure is\n   `MANIFEST_INVALID`",
        "`API-001` | completes only the V1 Manifest JSON Schema sub-scope",
        "TASK-011 owns Plugin transport proto3; TASK-014 owns Capability JSON Schema; TASK-015 owns Recipe JSON Schema; TASK-020 owns namespaced extension JSON Schema; TASK-023 aggregates whole-requirement release evidence.",
        "`PACKAGE_IDENTITY_MISMATCH` and an empty change list",
        "diff entries | 193",
        "call\nthe validator builder's `offline()` mode",
        "`should_validate_formats(false)`",
        "Every object, array and scalar value\ncounts as one node; object member names do not count as nodes.",
        "Cargo.lock\ndeny.toml",
        "must not lower a lint level, add an advisory\nignore",
        "302df8141acee77aa58ecb796a53ecbb4faf9f6cd55dc384667bb08e725c0b2e",
        "0d66568ef018ff7d68083bb8570a861bf24d40861a85d8965bda1a00c3283c7b",
        "Every lexically valid JSON\nnumber that is not a V1 shortest unsigned decimal fitting `u64`",
        "`+1`, `01`, `.1`, `NaN`, `Infinity` or a malformed exponent",
        "TASK010_ACCEPTANCE_IDS: AC-098,AC-099,AC-100",
        "TASK010_TEST_IDS: TEST-MANIFEST-010,TEST-PACKAGE-010,TEST-DEPENDENCY-010,TEST-DIFF-010,TEST-PUBLISHER-010,TEST-BOUNDS-010,TEST-ARCH-010,TEST-SUPPLY-010,TEST-DOC-010",
        "TASK010_ACCEPTANCE_AUTHORITY: IMPLEMENTATION_SPEC.md §19.11",
        "TASK010_TEST_AUTHORITY: IMPLEMENTATION_SPEC.md §20.0.9",
    ] {
        if !proposal.contains(required) {
            return Err(format!(
                "TASK-010 proposal lacks deterministic review contract: {required}"
            ));
        }
    }
    let inventory = proposal
        .split_once("### 4.2 Exact added registry inventory")
        .and_then(|(_, tail)| tail.split_once("## 5. RuntimeDependencyDeclaration"))
        .map(|(inventory, _)| inventory)
        .ok_or_else(|| "TASK-010 exact registry inventory boundaries are missing".to_owned())?;
    let inventory_rows: Vec<_> = inventory
        .lines()
        .filter(|line| line.starts_with("| `"))
        .collect();
    if inventory_rows.len() != 40 {
        return Err(format!(
            "TASK-010 registry inventory has {} rows instead of 40",
            inventory_rows.len()
        ));
    }
    let mut inventory_packages = BTreeSet::new();
    let mut normalized_inventory = String::new();
    for row in inventory_rows {
        let fields: Vec<_> = row.split('`').collect();
        if fields.len() < 5
            || fields[3].len() != 64
            || !fields[3]
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
            || !inventory_packages.insert(fields[1])
        {
            return Err(format!(
                "TASK-010 registry inventory row is malformed or duplicate: {row}"
            ));
        }
        normalized_inventory.push_str(fields[1]);
        normalized_inventory.push('\t');
        normalized_inventory.push_str(fields[3]);
        normalized_inventory.push('\n');
    }
    let inventory_digest = Sha256::digest(normalized_inventory.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    if inventory_digest != "0d66568ef018ff7d68083bb8570a861bf24d40861a85d8965bda1a00c3283c7b" {
        return Err(format!(
            "TASK-010 exact registry inventory digest changed: {inventory_digest}"
        ));
    }
    for forbidden in [
        "INCOMPARABLE_PERMISSION",
        "SCHEMA_INVALID",
        "UNSUPPORTED_PERMISSION",
        "TASK010_REMAINING_GATES: INDEPENDENT_REVIEW,DEPENDENCY_LOCK_AUDIT",
        "NEXT_SAFE_ACTION: review proposal v0.2.0",
        "NEXT_SAFE_ACTION: review proposal v0.2.1",
        "\nAC-098\nGiven",
        "| `TEST-MANIFEST-010` |",
    ] {
        if proposal.contains(forbidden) {
            return Err(format!(
                "TASK-010 proposal retains stale contract: {forbidden}"
            ));
        }
    }
    for required in [
        "independent review of TASK-010 proposal v0.2.3",
        "Detailed platform prototypes, migration designs and composition plans are not\nTASK-010 acceptance dependencies.",
    ] {
        if !adr.contains(required) {
            return Err(format!(
                "ADR-0014 lacks corrected gate ownership: {required}"
            ));
        }
    }
    for (name, text) in [
        ("Specification", specification),
        ("Decisions", decisions),
        ("Review", review),
        ("Plan", plan),
        ("Intake", intake),
    ] {
        if !text.contains("REVIEW-CONFLICT-051")
            || !text.contains("REVIEW-CONFLICT-052")
            || !text.contains("REVIEW-CONFLICT-053")
            || !text.contains("REVIEW-CONFLICT-054")
            || !text.contains("REVIEW-CONFLICT-055")
        {
            return Err(format!(
                "{name} lacks TASK-010 review finding synchronization"
            ));
        }
    }
    if !specification.contains(&format!(
        "version: \"{}\"",
        records["versions.specification"]
    )) || !decisions.contains(&format!("version: \"{}\"", records["versions.decisions"]))
        || !review.contains(&format!("version: \"{}\"", records["versions.review"]))
        || !review.contains(&format!(
            "reviewed_spec: \"IMPLEMENTATION_SPEC.md v{}\"",
            records["versions.specification"]
        ))
        || !plan.contains(&format!("version: \"{}\"", records["versions.plan"]))
        || !plan.contains(&format!(
            "source_of_truth: \"IMPLEMENTATION_SPEC.md v{}\"",
            records["versions.specification"]
        ))
        || !plan.contains(&format!(
            "review: \"IMPLEMENTATION_REVIEW.md v{}\"",
            records["versions.review"]
        ))
        || !intake.contains(&format!("version: \"{}\"", records["versions.intake"]))
        || !specification.contains("accepted proposal v0.2.3 and ADR-0014")
        || !specification
            .contains("terminal enforcement for TASK-010's SEC-003/SEC-010/SEC-016 contributions")
        || !plan.contains(
            "accepted proposal v0.2.3 exact package/security/schema/final-manifest supply scope",
        )
        || !plan.contains("terminal enforcement for TASK-010's SEC-003/010/016 contributions")
        || !agents.contains("TASK010_PROPOSAL_VERSION: 0.2.3")
    {
        return Err("TASK-010 proposal version is not synchronized".to_owned());
    }
    if !review.contains("TASK-011 PRIVATE PROTOCOL DONE / WHOLE V1 NOT READY")
        || !review.contains("TASK010_IMPLEMENTATION_AUTHORITY: NONE")
        || !agents.contains("TASK010_LIFECYCLE: DONE")
        || !agents.contains("TASK010_IMPLEMENTATION_AUTHORITY: NONE")
        || !plan.contains("TASK010_EXACT_REVIEWED_HEAD: e2311ed1dea992ce85db2547a1af799d0d8cf045")
        || !plan.contains("TASK010_REVIEWED_MACOS_RUN: 34667611801")
    {
        return Err("TASK-010 accepted start authority is missing or over-broad".to_owned());
    }
    let current_parameters = specification
        .split_once("### 0.4 Current task parameters")
        .and_then(|(_, tail)| tail.split_once("### 0.5 Stable verification identifiers"))
        .map(|(section, _)| section)
        .ok_or_else(|| "Specification current-parameter section is missing".to_owned())?;
    if !current_parameters.contains(
        "TASK-010 foundation、TASK-011 and MAINT-001 verified complete；completed-task implementation authority is `NONE`",
    ) || current_parameters.contains("TASK_010_FOUNDATION_ONLY")
    {
        return Err("Specification current parameters retain stale TASK-010 authority".to_owned());
    }
    let executive_summary = specification
        .split_once("## Executive Summary")
        .and_then(|(_, tail)| tail.split_once("TASK003_CANONICAL_GATE"))
        .map(|(section, _)| section)
        .ok_or_else(|| "Specification executive summary boundary is missing".to_owned())?;
    if !executive_summary.contains(
        "TASK-011 caller-supplied private Plugin protocol/session 与 hostile fixture 已通过 PR `#12` reviewed run `34761111053` 和 merged-main run `34761648787`，`AC-101`、`AC-102`、`AC-103` 与十二项稳定测试全部通过，authority 已撤销为 `NONE`",
    ) || executive_summary.contains("TASK_010_FOUNDATION_ONLY")
    {
        return Err("Specification executive summary retains stale TASK-010 authority".to_owned());
    }
    let repository_status = specification
        .split_once("### 6.1 Repository status")
        .and_then(|(_, tail)| tail.split_once("### 6.2 PROPOSED STRUCTURE"))
        .map(|(section, _)| section)
        .ok_or_else(|| "Specification repository-status section is missing".to_owned())?;
    if !repository_status.contains("TASK-010 与 TASK-011 当前均为 `DONE / NONE`")
        || repository_status.contains("TASK_010_FOUNDATION_ONLY")
    {
        return Err("Specification repository status retains stale task state".to_owned());
    }
    let plan_current_state = plan
        .split_once("Current plan state:")
        .and_then(|(_, tail)| tail.split_once("### CI orchestration maintenance"))
        .map(|(section, _)| section)
        .ok_or_else(|| "Plan current-state section is missing".to_owned())?;
    if !plan_current_state.contains(&format!(
        "Specification v{}, ADR-0008",
        records["versions.specification"]
    )) || !plan_current_state
        .contains("Completed TASK-010/TASK-011 implementation authority is `NONE`")
        || plan_current_state.contains("TASK_010_FOUNDATION_ONLY")
        || plan_current_state.contains("TASK-010+ behavior remain unauthorized")
    {
        return Err("Plan current state retains stale TASK-010 authority/version".to_owned());
    }
    if !agents.contains("TASK-010 foundation、TASK-011 complete")
        || !intake.contains("TASK010_LIFECYCLE: DONE")
        || !intake.contains("TASK010_IMPLEMENTATION_AUTHORITY: NONE")
    {
        return Err("Repository entry documents retain stale TASK-010 authority".to_owned());
    }
    for required in [
        "When TASK-010 inspection or semantic diff is attempted\nThen the input is rejected or classified INCOMPARABLE_DENY\nAnd no field, value or authority expansion is silently ignored.",
        "Then dependency ID, role, target, byte length and digest are canonical and PackageDigest-bound\nAnd no pathname, PATH search, URI, command, shell or execution capability exists.",
        "malformed JSON-number corpus (`+1`, `01`, `.1`, `NaN`, `Infinity`, malformed exponent)",
        "valid-JSON/non-V1 number corpus (`-1`, `-0`, `1.0`, `1e0`, `1e999`, integer greater than `u64::MAX`)",
        "absence of path, URI, command, argument, environment or shell fields",
        "parser-independent JSON-number syntax/range classification",
    ] {
        if !specification.contains(required) {
            return Err(format!(
                "canonical TASK-010 AC/TEST authority lacks exact safety obligation: {required}"
            ));
        }
    }
    for (task, next_task, requirement) in [
        (
            "TASK-011",
            "TASK-012",
            "API-001 Plugin transport proto3 sub-scope",
        ),
        (
            "TASK-014",
            "TASK-015",
            "API-001 Capability JSON Schema sub-scope",
        ),
        (
            "TASK-015",
            "TASK-016",
            "API-001 Recipe JSON Schema sub-scope",
        ),
        (
            "TASK-020",
            "TASK-021",
            "API-001 namespaced extension JSON Schema sub-scope",
        ),
    ] {
        if !task_section(specification, task, next_task)?.contains(requirement) {
            return Err(format!(
                "{task} lacks exact API-001 ownership: {requirement}"
            ));
        }
        let row = plan
            .lines()
            .find(|line| line.starts_with(&format!("| `{task}` ")))
            .ok_or_else(|| format!("{task} Plan row is missing"))?;
        if !row.contains(requirement) {
            return Err(format!("{task} Plan row lacks exact API-001 ownership"));
        }
    }
    for required in [
        "| 3A Plugin package/protocol | TASK-010..TASK-011 |",
        "no Admin/OQ-010 gate for TASK-010",
        "| 3B Managed executable/sandbox | TASK-012 |",
        "| 3C Plugin authority | TASK-013 |",
        "| 4 Runtime/brokers | TASK-014..TASK-016 | Phase 3C complete |",
    ] {
        if !plan.contains(required) {
            return Err(format!(
                "Plan lacks dependency-accurate phase gate: {required}"
            ));
        }
    }
    if plan.contains("| 3 Plugin authority | TASK-010..TASK-013 | Admin/platform/caps decisions |")
    {
        return Err("Plan retains the stale over-broad Phase-3 entry gate".to_owned());
    }
    Ok(())
}

fn specification_task_dependencies(
    specification: &str,
) -> Result<BTreeMap<String, BTreeSet<String>>, String> {
    let mut dependencies = BTreeMap::new();
    for task_number in 1..=23 {
        let task = format!("TASK-{task_number:03}");
        let heading = format!("### `{task}`");
        let start = specification
            .find(&heading)
            .ok_or_else(|| format!("Specification task heading is missing: {task}"))?;
        let remainder = &specification[start + heading.len()..];
        let end = remainder
            .find("\n### `TASK-")
            .or_else(|| remainder.find("\n## 19. Acceptance Criteria"))
            .unwrap_or(remainder.len());
        let section = &remainder[..end];
        let dependency_lines: Vec<_> = section
            .lines()
            .map(str::trim)
            .filter(|line| line.starts_with("Dependencies:"))
            .collect();
        if dependency_lines.len() != 1 {
            return Err(format!(
                "Specification {task} must have exactly one Dependencies line"
            ));
        }
        let mut task_dependencies: BTreeSet<_> = extract_ids(dependency_lines[0])
            .into_iter()
            .filter(|id| id.starts_with("TASK-"))
            .collect();
        task_dependencies.remove(&task);
        dependencies.insert(task, task_dependencies);
    }
    Ok(dependencies)
}

fn plan_task_dependencies(plan: &str) -> Result<BTreeMap<String, BTreeSet<String>>, String> {
    let mut dependencies = BTreeMap::new();
    for line in plan.lines().filter(|line| line.starts_with("| `TASK-")) {
        let cells: Vec<_> = line.split('|').map(str::trim).collect();
        if cells.len() < 6 {
            return Err(format!("malformed Plan task row: {line}"));
        }
        let task_ids: Vec<_> = extract_ids(cells[1])
            .into_iter()
            .filter(|id| id.starts_with("TASK-"))
            .collect();
        if task_ids.len() != 1 {
            return Err(format!(
                "Plan task row must define exactly one task: {line}"
            ));
        }
        let mut task_dependencies: BTreeSet<_> = extract_ids(cells[4])
            .into_iter()
            .filter(|id| id.starts_with("TASK-"))
            .collect();
        task_dependencies.remove(&task_ids[0]);
        dependencies.insert(task_ids[0].clone(), task_dependencies);
    }
    Ok(dependencies)
}

fn task_section<'a>(
    specification: &'a str,
    task: &str,
    next_task: &str,
) -> Result<&'a str, String> {
    let heading = format!("### `{task}`");
    let start = specification
        .find(&heading)
        .ok_or_else(|| format!("{task} specification section is missing"))?;
    let remainder = &specification[start..];
    let next_heading = format!("### `{next_task}`");
    let end = remainder
        .find(&next_heading)
        .ok_or_else(|| format!("{task} specification section has no {next_task} boundary"))?;
    Ok(&remainder[..end])
}

fn visit_task_dependency(
    task: &str,
    graph: &BTreeMap<String, BTreeSet<String>>,
    visiting: &mut BTreeSet<String>,
    visited: &mut BTreeSet<String>,
) -> Result<(), String> {
    if visited.contains(task) {
        return Ok(());
    }
    if !visiting.insert(task.to_owned()) {
        return Err(format!("task dependency cycle contains {task}"));
    }
    for dependency in graph
        .get(task)
        .ok_or_else(|| format!("missing task node {task}"))?
    {
        visit_task_dependency(dependency, graph, visiting, visited)?;
    }
    visiting.remove(task);
    visited.insert(task.to_owned());
    Ok(())
}

fn validate_task_002_record(
    plan: &str,
    definitions: &BTreeMap<String, PathBuf>,
) -> Result<(), String> {
    let heading = "### TASK-002 start record";
    let start = plan
        .find(heading)
        .ok_or_else(|| "missing TASK-002 start record".to_owned())?;
    let record = &plan[start..];
    let end = record
        .find("\n### ")
        .or_else(|| record.find("\n## "))
        .unwrap_or(record.len());
    let record = &record[..end];
    if record.contains("..") {
        return Err("TASK-002 start evidence must enumerate IDs, not ranges".to_owned());
    }
    validate_references(record, definitions)?;
    for required in [
        "FUNC-001",
        "REQ-001",
        "API-010",
        "DATA-012",
        "SEC-017",
        "SEC-020",
        "AC-055",
        "AC-056",
        "AC-057",
        "AC-058",
        "AC-059",
        "TEST-TYPE-001",
        "TEST-PARSE-001",
        "TEST-TIME-001",
        "TEST-ERROR-001",
        "TEST-ARCH-002",
        "TEST-SUPPLY-002",
        "TEST-DOC-002",
    ] {
        if !extract_ids(record).iter().any(|id| id == required) {
            return Err(format!("TASK-002 start record is missing {required}"));
        }
    }

    let in_progress = plan.contains("| `TASK-002` Core values/error baseline | `IN_PROGRESS` |");
    let done = plan.contains("| `TASK-002` Core values/error baseline | `DONE` |");
    if !in_progress && !done {
        return Err("TASK-002 is not lifecycle-active as IN_PROGRESS or DONE".to_owned());
    }
    if done {
        let completion = plan
            .split("### TASK-002 completion record")
            .nth(1)
            .ok_or_else(|| "DONE TASK-002 is missing its completion record".to_owned())?;
        for required in [
            "AC-055",
            "AC-056",
            "AC-057",
            "AC-058",
            "AC-059",
            "TEST-TYPE-001",
            "TEST-PARSE-001",
            "TEST-TIME-001",
            "TEST-ERROR-001",
            "TEST-ARCH-002",
            "TEST-SUPPLY-002",
            "TEST-DOC-002",
            "SEC-017",
            "SEC-020",
        ] {
            if !completion.contains(&format!("`{required}`: `PASS`")) {
                return Err(format!("DONE TASK-002 lacks PASS evidence for {required}"));
            }
        }
    }
    Ok(())
}

fn validate_task_002_current_state(
    plan: &str,
    specification: &str,
    review: &str,
    intake: &str,
    agents: &str,
    proposal: &str,
) -> Result<(), String> {
    let in_progress = plan.contains("| `TASK-002` Core values/error baseline | `IN_PROGRESS` |");
    let done = plan.contains("| `TASK-002` Core values/error baseline | `DONE` |");
    let required = if in_progress {
        [
            (
                specification,
                "implementation_stage: \"Implementation / TASK-002 in progress\"",
            ),
            (review, "TASK-002 alone is authorized"),
            (intake, "status: \"TASK_002_IN_PROGRESS\""),
            (agents, "当前授权范围：仅 TASK-002"),
            (
                proposal,
                "Status: **ACCEPTED / INCORPORATED IN CANONICAL v1.1.6**",
            ),
        ]
    } else if done {
        [
            (specification, "TASK003_LIFECYCLE: DONE"),
            (review, "`TASK-002 DONE`"),
            (intake, "TASK-001/TASK-002 已完成"),
            (agents, "TASK-001/TASK-002/TASK-004/TASK-003"),
            (
                proposal,
                "Status: **ACCEPTED / INCORPORATED IN CANONICAL v1.1.6**",
            ),
        ]
    } else {
        return Err("TASK-002 plan state is neither IN_PROGRESS nor DONE".to_owned());
    };

    for (document, marker) in required {
        if !document.contains(marker) {
            return Err(format!(
                "TASK-002 current-state marker is missing: {marker}"
            ));
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn validate_task_005_prestart_gate(
    plan: &str,
    proposal: &str,
    specification: &str,
    decisions: &str,
    review: &str,
    intake: &str,
    agents: &str,
    adr: &str,
) -> Result<(), String> {
    const READY_STATUS: &str = "- Status: **ACCEPTED / READY FOR EXPLICIT START ACTIVATION**";
    const ACTIVE_STATUS: &str = "- Status: **ACCEPTED / ACTIVE TASK-005**";
    const DONE_STATUS: &str = "- Status: **ACCEPTED / COMPLETED TASK-005**";
    const ACCEPTANCE: &[&str] = &[
        "AC-074", "AC-075", "AC-076", "AC-077", "AC-078", "AC-079", "AC-080", "AC-081",
    ];
    const TESTS: &[&str] = &[
        "TEST-CONFIG-005",
        "TEST-NAMESPACE-005",
        "TEST-PATH-005",
        "TEST-SOURCE-005",
        "TEST-STREAM-005",
        "TEST-CONTROL-005",
        "TEST-RESOURCE-005",
        "TEST-PROMOTE-005",
        "TEST-LOCATION-005",
        "TEST-RECOVERY-005",
        "TEST-ORPHAN-005",
        "TEST-CONCURRENCY-005",
        "TEST-ERROR-005",
        "TEST-LIFECYCLE-005",
        "TEST-ARCH-005",
        "TEST-SUPPLY-005",
        "TEST-DOC-005",
    ];

    let proposal_statuses: Vec<_> = proposal
        .lines()
        .filter(|line| line.starts_with("- Status: **ACCEPTED /"))
        .collect();
    if proposal_statuses.len() != 1 || proposal.contains("DRAFT / BLOCKED") {
        return Err("TASK-005 proposal lacks one exact accepted status".to_owned());
    }
    let rows: Vec<_> = plan
        .lines()
        .filter(|line| line.starts_with("| `TASK-005` BlobStorage/CAS primitives |"))
        .collect();
    if rows.len() != 1 {
        return Err("TASK-005 plan must contain exactly one lifecycle row".to_owned());
    }
    let task_status = rows[0]
        .split('|')
        .nth(2)
        .map(str::trim)
        .ok_or_else(|| "TASK-005 plan row lacks status".to_owned())?;
    let start_count = plan
        .lines()
        .filter(|line| line.starts_with("### TASK-005 start record"))
        .count();
    let completion_count = plan
        .lines()
        .filter(|line| line.starts_with("### TASK-005 completion record"))
        .count();
    let (proposal_status, lifecycle, authority) = match task_status {
        "`PENDING / READY FOR START`" if start_count == 0 && completion_count == 0 => {
            (READY_STATUS, "PENDING_READY_FOR_START", "NONE")
        }
        "`IN_PROGRESS`" if start_count == 1 && completion_count == 0 => {
            (ACTIVE_STATUS, "IN_PROGRESS", "TASK_005_ONLY")
        }
        "`DONE`" if start_count == 1 && completion_count == 1 => (DONE_STATUS, "DONE", "NONE"),
        _ => {
            return Err("TASK-005 lifecycle/status/start-record combination is invalid".to_owned());
        }
    };
    if proposal_statuses[0] != proposal_status {
        return Err("TASK-005 proposal status disagrees with Plan lifecycle".to_owned());
    }
    let record = format!(
        "TASK005_CANONICAL_GATE: ACCEPTED\n\
TASK005_SPECIFICATION_VERSION: 1.1.18\n\
TASK005_LIFECYCLE: {lifecycle}\n\
TASK005_IMPLEMENTATION_AUTHORITY: {authority}\n\
TASK005_PROPOSAL: docs/proposals/TASK-005-GATE-PROPOSAL.md"
    );
    for (name, document) in [
        ("Specification", specification),
        ("Decisions", decisions),
        ("Review", review),
        ("Plan", plan),
        ("Intake", intake),
        ("AGENTS", agents),
    ] {
        if document.match_indices(&record).count() != 1 {
            return Err(format!(
                "TASK-005 pre-start gate lacks one synchronized canonical record in {name}"
            ));
        }
    }
    if !adr.starts_with("# ADR-0007:") || !adr.contains("- Status: ACCEPTED") {
        return Err("TASK-005 pre-start gate requires accepted ADR-0007".to_owned());
    }
    for id in ACCEPTANCE.iter().chain(TESTS) {
        for (name, document) in [
            ("Specification", specification),
            ("Plan", plan),
            ("Proposal", proposal),
        ] {
            if !extract_ids(document).iter().any(|observed| observed == id) {
                return Err(format!("TASK-005 {name} is missing {id}"));
            }
        }
    }
    if lifecycle == "IN_PROGRESS" || lifecycle == "DONE" {
        let start_record = plan
            .split("### TASK-005 start record")
            .nth(1)
            .ok_or_else(|| "TASK-005 active state lacks start record body".to_owned())?;
        for required in ACCEPTANCE.iter().chain(TESTS) {
            if !extract_ids(start_record)
                .iter()
                .any(|observed| observed == required)
            {
                return Err(format!(
                    "TASK-005 active start record is missing {required}"
                ));
            }
        }
        for required in [
            "STATUS: IN_PROGRESS",
            "FORMAL_COMPLETION_GATE: scripts/verify-task-005.sh formal",
            "FORBIDDEN: proposal §3.2; TASK-006 and later remain unauthorized",
        ] {
            if !start_record.contains(required) {
                return Err(format!(
                    "TASK-005 active start record is missing {required}"
                ));
            }
        }
    }
    if lifecycle == "DONE" {
        let completion_record = plan
            .split("### TASK-005 completion record")
            .nth(1)
            .and_then(|tail| tail.split("\n## 6. Phases and gates").next())
            .ok_or_else(|| "DONE TASK-005 lacks a bounded completion record".to_owned())?;
        for required in ACCEPTANCE.iter().chain(TESTS) {
            if !extract_ids(completion_record)
                .iter()
                .any(|observed| observed == required)
            {
                return Err(format!("TASK-005 completion record is missing {required}"));
            }
        }
        for required in [
            "Evidence commit: `f516faafe50707b88f51f25c03be07f917f8943f`",
            "reviewed GitHub Actions run `33073580258`",
            "Required unexecuted tests: `NONE`",
        ] {
            if !completion_record.contains(required) {
                return Err(format!(
                    "TASK-005 completion record is missing exact evidence: {required}"
                ));
            }
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn validate_task_006_start_gate(
    plan: &str,
    proposal: &str,
    specification: &str,
    decisions: &str,
    review: &str,
    intake: &str,
    agents: &str,
    adr: &str,
    definitions: &BTreeMap<String, PathBuf>,
) -> Result<(), String> {
    const ACCEPTANCE: &[&str] = &[
        "AC-082", "AC-083", "AC-084", "AC-085", "AC-086", "AC-087", "AC-088", "AC-089", "AC-090",
    ];
    const TESTS: &[&str] = &[
        "TEST-DOMAIN-006",
        "TEST-MAPPER-006",
        "TEST-MIGRATION-006",
        "TEST-SCHEMA-006",
        "TEST-COMMAND-006",
        "TEST-CONCURRENCY-006",
        "TEST-EVENT-006",
        "TEST-CUSTODY-006",
        "TEST-ERROR-006",
        "TEST-RECOVERY-006",
        "TEST-LIFECYCLE-006",
        "TEST-ARCH-006",
        "TEST-SUPPLY-006",
        "TEST-DOC-006",
    ];
    if !proposal.contains("status: \"ACCEPTED_INCORPORATED_BY_CANONICAL_SPECIFICATION_1_1_22\"")
        || !proposal.contains("TASK006_PROPOSAL_VERSION: 0.2.2")
        || proposal.contains("BLOCKED_PENDING_USER_ACCEPTANCE")
    {
        return Err("TASK-006 proposal is not the accepted v0.2.2 contract".to_owned());
    }
    let rows: Vec<_> = plan
        .lines()
        .filter(|line| line.starts_with("| `TASK-006` Asset domain/persistence |"))
        .collect();
    if rows.len() != 1 {
        return Err("TASK-006 Plan must contain exactly one lifecycle row".to_owned());
    }
    let task_status = rows[0]
        .split('|')
        .nth(2)
        .map(str::trim)
        .ok_or_else(|| "TASK-006 Plan row lacks status".to_owned())?;
    let start_count = plan
        .lines()
        .filter(|line| line.starts_with("### TASK-006 start record"))
        .count();
    let completion_count = plan
        .lines()
        .filter(|line| line.starts_with("### TASK-006 completion record"))
        .count();
    let (lifecycle, authority) = match task_status {
        "`IN_PROGRESS`" if start_count == 1 && completion_count == 0 => {
            ("IN_PROGRESS", "TASK_006_ONLY")
        }
        "`DONE`" if start_count == 1 && completion_count == 1 => ("DONE", "NONE"),
        _ => {
            return Err(
                "TASK-006 lifecycle/status/start/completion-record combination is invalid"
                    .to_owned(),
            );
        }
    };
    if start_count != 1 {
        return Err("TASK-006 must have exactly one start record".to_owned());
    }
    let record = format!(
        "TASK006_CANONICAL_GATE: ACCEPTED\n\
TASK006_SPECIFICATION_VERSION: 1.1.22\n\
TASK006_LIFECYCLE: {lifecycle}\n\
TASK006_IMPLEMENTATION_AUTHORITY: {authority}"
    );
    let proposal_lifecycle = format!(
        "TASK006_LIFECYCLE: {lifecycle}\n\
TASK006_IMPLEMENTATION_AUTHORITY: {authority}"
    );
    if proposal.match_indices(&proposal_lifecycle).count() != 1 {
        return Err("TASK-006 proposal lifecycle disagrees with the Plan".to_owned());
    }
    for (name, document) in [
        ("Specification", specification),
        ("Decisions", decisions),
        ("Review", review),
        ("Plan", plan),
        ("Intake", intake),
        ("AGENTS", agents),
    ] {
        if document.match_indices(&record).count() != 1 {
            return Err(format!(
                "TASK-006 start gate lacks one synchronized authority record in {name}"
            ));
        }
    }
    if !adr.starts_with("# ADR-0008:") || !adr.contains("- Status: `ACCEPTED`") {
        return Err("TASK-006 requires accepted ADR-0008".to_owned());
    }
    let start_record = plan
        .split("### TASK-006 start record")
        .nth(1)
        .and_then(|tail| {
            tail.split("\n### TASK-006 completion record")
                .next()
                .and_then(|body| body.split("\n## 6. Phases and gates").next())
        })
        .ok_or_else(|| "TASK-006 start record body is missing".to_owned())?;
    for id in ACCEPTANCE.iter().chain(TESTS) {
        if !definitions.contains_key(*id) {
            return Err(format!(
                "TASK-006 stable ID lacks canonical definition: {id}"
            ));
        }
        for (name, document) in [
            ("Specification", specification),
            ("Plan start record", start_record),
            ("Proposal", proposal),
        ] {
            if !extract_ids(document).iter().any(|observed| observed == id) {
                return Err(format!("TASK-006 {name} is missing {id}"));
            }
        }
    }
    for required in [
        "STATUS: IN_PROGRESS",
        "DEVELOPER_GATE: scripts/verify-task-006.sh developer",
        "FORMAL_COMPLETION_GATE: scripts/verify-task-006.sh formal",
        "FORBIDDEN: proposal §3.1; TASK-007 and later remain unauthorized",
    ] {
        if !start_record.contains(required) {
            return Err(format!("TASK-006 start record is missing {required}"));
        }
    }
    if !proposal.contains("candidate byte length: 12733")
        || !proposal.contains(
            "candidate SHA-256: 91c76e615fe248abd852860dcd42b32a01f6f024e91ac8387f34069be2435db1",
        )
    {
        return Err("TASK-006 proposal migration identity changed".to_owned());
    }
    if lifecycle == "DONE" {
        let completion_record = plan
            .split("### TASK-006 completion record")
            .nth(1)
            .and_then(|tail| tail.split("\n## 6. Phases and gates").next())
            .ok_or_else(|| "DONE TASK-006 lacks a bounded completion record".to_owned())?;
        for required in ACCEPTANCE.iter().chain(TESTS) {
            if !extract_ids(completion_record)
                .iter()
                .any(|observed| observed == required)
            {
                return Err(format!("TASK-006 completion record is missing {required}"));
            }
        }
        for required in [
            "Evidence commit: `60b6616c20d677632ca25b8b72340fc3a639db54`",
            "Review correction commit: `10455605556984e48def16efc27fb52338109944`",
            "reviewed GitHub Actions run `33257331689`",
            "Required unexecuted tests: `NONE`",
            "`SEC-017`: `PASS`",
            "`SEC-020`: `PASS`",
            "`SEC-021`: `PASS`",
        ] {
            if !completion_record.contains(required) {
                return Err(format!(
                    "TASK-006 completion record is missing exact evidence: {required}"
                ));
            }
        }
        for required in [
            "## 19. Formal completion evidence",
            "`33257331689`",
            "TASK-006 is `DONE`, its implementation",
            "authority is `NONE`",
        ] {
            if !proposal.contains(required) {
                return Err(format!(
                    "DONE TASK-006 proposal is missing completion evidence: {required}"
                ));
            }
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn validate_task_007_start_gate(
    plan: &str,
    proposal: &str,
    specification: &str,
    decisions: &str,
    review: &str,
    intake: &str,
    agents: &str,
    adr: &str,
    definitions: &BTreeMap<String, PathBuf>,
) -> Result<(), String> {
    const ACCEPTANCE: &[&str] = &[
        "AC-001", "AC-002", "AC-003", "AC-004", "AC-005", "AC-006", "AC-007", "AC-008", "AC-009",
    ];
    const TESTS: &[&str] = &[
        "TEST-PROTO-007",
        "TEST-CLI-007",
        "TEST-CONFIG-007",
        "TEST-AUTH-007",
        "TEST-DIGEST-007",
        "TEST-INGEST-007",
        "TEST-SOURCE-007",
        "TEST-CUSTODY-007",
        "TEST-COMMAND-007",
        "TEST-CONCURRENCY-007",
        "TEST-CANCEL-007",
        "TEST-RECOVERY-007",
        "TEST-ROOT-007",
        "TEST-ERROR-007",
        "TEST-LIFECYCLE-007",
        "TEST-ARCH-007",
        "TEST-SUPPLY-007",
        "TEST-DOC-007",
        "TEST-ENDTOEND-007",
    ];
    const DECISIONS: &[&str] = &[
        "BASE-007", "BASE-009", "BASE-011", "BASE-013", "BASE-014", "BASE-015", "BASE-016",
        "BASE-017", "BASE-018", "DEC-003", "DEC-006", "DEC-007", "DEC-008", "DEC-016", "DEC-017",
        "DEC-018", "DEC-019", "DEC-020", "DEC-021", "DEC-022", "ADR-0002", "ADR-0004", "ADR-0005",
        "ADR-0007", "ADR-0008", "ADR-0009",
    ];
    let row = plan
        .lines()
        .find(|line| line.starts_with("| `TASK-007` copy-only ingest slice |"))
        .ok_or_else(|| "TASK-007 Plan row is missing".to_owned())?;
    let lifecycle = if row.contains("| `IN_PROGRESS` |") {
        "IN_PROGRESS"
    } else if row.contains("| `DONE` |") {
        "DONE"
    } else {
        return Err("TASK-007 Plan row lacks an active lifecycle".to_owned());
    };
    if !(proposal.contains("status: \"ACCEPTED_IN_PROGRESS\"")
        || proposal.contains("status: \"ACCEPTED_INCORPORATED_BY_CANONICAL_SPECIFICATION_1_1_26\""))
        || !proposal.contains("TASK007_PROPOSAL_VERSION: 0.1.4")
        || proposal.contains("TASK007_CANONICAL_GATE: DRAFT")
    {
        return Err("TASK-007 proposal is not the accepted v0.1.4 contract".to_owned());
    }
    if !adr.starts_with("# ADR-0009:") || !adr.contains("- Status: ACCEPTED") {
        return Err("TASK-007 requires accepted ADR-0009".to_owned());
    }
    if !row.contains("TASK-003, TASK-005, TASK-006") {
        return Err("TASK-007 Plan row lacks exact prerequisites".to_owned());
    }
    let record = if lifecycle == "DONE" {
        "TASK007_CANONICAL_GATE: ACCEPTED\n\
TASK007_SPECIFICATION_VERSION: 1.1.25\n\
TASK007_LIFECYCLE: DONE\n\
TASK007_IMPLEMENTATION_AUTHORITY: NONE"
    } else {
        "TASK007_CANONICAL_GATE: ACCEPTED\n\
TASK007_SPECIFICATION_VERSION: 1.1.25\n\
TASK007_LIFECYCLE: IN_PROGRESS\n\
TASK007_IMPLEMENTATION_AUTHORITY: TASK_007_ONLY"
    };
    for (name, document) in [
        ("Specification", specification),
        ("Decisions", decisions),
        ("Review", review),
        ("Plan", plan),
        ("Intake", intake),
        ("AGENTS", agents),
    ] {
        if document.match_indices(record).count() != 1 {
            return Err(format!(
                "TASK-007 start gate lacks one synchronized authority record in {name}"
            ));
        }
    }
    let start_record = plan
        .split("### TASK-007 start record")
        .nth(1)
        .and_then(|tail| tail.split("\n## 6. Phases and gates").next())
        .ok_or_else(|| "TASK-007 start record body is missing".to_owned())?;
    for id in ACCEPTANCE.iter().chain(TESTS).chain(DECISIONS) {
        if !definitions.contains_key(*id) {
            return Err(format!(
                "TASK-007 stable ID lacks canonical definition: {id}"
            ));
        }
        if !extract_ids(start_record)
            .iter()
            .any(|observed| observed == id)
        {
            return Err(format!("TASK-007 start record is missing {id}"));
        }
        if !extract_ids(proposal).iter().any(|observed| observed == id) {
            return Err(format!("TASK-007 proposal is missing {id}"));
        }
    }
    for required in [
        "DEVELOPER_GATE: scripts/verify-task-007.sh developer",
        "FORMAL_COMPLETION_GATE: scripts/verify-task-007.sh formal",
        "root rebind and TASK-008+ remain unauthorized",
        "store claim returns `StorageIo`, `StorageCorruption` or `Internal`",
        "There is no\n`_ => \"operation failed\"` fallback",
    ] {
        if !start_record.contains(required) && !proposal.contains(required) {
            return Err(format!("TASK-007 accepted contract is missing {required}"));
        }
    }
    if !adr.contains("TASK-008 may verify and report affected custody but may not rebind it")
        || !proposal.contains("No current task owns a\nrebind mutation")
    {
        return Err("TASK-007 root-rebind ownership correction is incomplete".to_owned());
    }
    if lifecycle == "DONE" {
        let completion_record = plan
            .split("### TASK-007 completion record")
            .nth(1)
            .and_then(|tail| tail.split("\n## 6. Phases and gates").next())
            .ok_or_else(|| "DONE TASK-007 lacks a bounded completion record".to_owned())?;
        for required in ACCEPTANCE.iter().chain(TESTS) {
            if !extract_ids(completion_record)
                .iter()
                .any(|observed| observed == required)
            {
                return Err(format!("TASK-007 completion record is missing {required}"));
            }
        }
        for required in [
            "084f8269d0e9421bf909ae7d9a44e83cae3e9a9a",
            "GitHub Actions run `33401785647`",
            "required unexecuted tests: `NONE`",
            "`SEC-005`, `SEC-013`, `SEC-017`, `SEC-020`, `SEC-021` are `PASS`",
            "Lifecycle: TASK-007 is `DONE`; implementation authority is `NONE`",
        ] {
            if !completion_record.contains(required) {
                return Err(format!(
                    "TASK-007 completion record is missing exact evidence: {required}"
                ));
            }
        }
        for required in [
            "## 20. Formal completion evidence",
            "`33401785647`",
            "TASK-007 is `DONE`",
            "implementation authority is `NONE`",
        ] {
            if !proposal.contains(required) {
                return Err(format!(
                    "DONE TASK-007 proposal is missing completion evidence: {required}"
                ));
            }
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn validate_task_008_start_gate(
    plan: &str,
    proposal: &str,
    specification: &str,
    decisions: &str,
    review: &str,
    intake: &str,
    agents: &str,
    adr: &str,
    definitions: &BTreeMap<String, PathBuf>,
) -> Result<(), String> {
    const ACCEPTANCE: &[&str] = &["AC-017", "AC-018", "AC-019"];
    const TESTS: &[&str] = &[
        "TEST-PROTO-008",
        "TEST-CLI-008",
        "TEST-CONFIG-008",
        "TEST-AUTH-008",
        "TEST-CURSOR-008",
        "TEST-QUERY-008",
        "TEST-PAGINATION-008",
        "TEST-VERIFY-008",
        "TEST-CORRUPTION-008",
        "TEST-DESTINATION-008",
        "TEST-MATERIALIZE-008",
        "TEST-RECOVERY-008",
        "TEST-CANCEL-008",
        "TEST-OBSERVABILITY-008",
        "TEST-HEALTH-008",
        "TEST-ERROR-008",
        "TEST-LIFECYCLE-008",
        "TEST-ARCH-008",
        "TEST-SUPPLY-008",
        "TEST-DOC-008",
        "TEST-ENDTOEND-008",
    ];
    const DECISIONS: &[&str] = &[
        "REVIEW-CONFLICT-024",
        "REVIEW-CONFLICT-025",
        "REVIEW-CONFLICT-026",
        "REVIEW-CONFLICT-027",
        "REVIEW-CONFLICT-028",
        "REVIEW-CONFLICT-029",
        "REVIEW-CONFLICT-030",
        "REVIEW-CONFLICT-031",
        "ADR-0011",
    ];
    let row = plan
        .lines()
        .find(|line| {
            line.starts_with(
                "| `TASK-008` verify/recovery + Asset read/materialize + Core observability |",
            )
        })
        .ok_or_else(|| "TASK-008 Plan row is missing".to_owned())?;
    if !row.contains("| `DONE` |")
        || !row.contains("TASK-003, TASK-004, TASK-005, TASK-006, TASK-007 DONE")
        || !row.contains("proposal §3 exact files only")
        || !row.contains("reviewed run `34188886713` PASS")
    {
        return Err("TASK-008 Plan row lacks its exact completed scope/evidence".to_owned());
    }
    if !proposal.contains("status: \"ACCEPTED_INCORPORATED_BY_CANONICAL_SPECIFICATION_1_1_31\"")
        || !proposal.contains("TASK008_PROPOSAL_VERSION: 0.2.5")
        || !proposal.contains("TASK008_UNRESOLVED_BLOCKING_FINDINGS: NONE")
    {
        return Err("TASK-008 proposal is not the completed v0.2.5 contract".to_owned());
    }
    if !adr.starts_with("# ADR-0011:")
        || !adr.contains("- Status: ACCEPTED")
        || !adr.contains("Normative detail: `docs/proposals/TASK-008-GATE-PROPOSAL.md` v0.2.5")
    {
        return Err("TASK-008 requires accepted ADR-0011 bound to proposal v0.2.5".to_owned());
    }
    let record = "TASK008_CANONICAL_GATE: ACCEPTED\n\
TASK008_SPECIFICATION_VERSION: 1.1.30\n\
TASK008_LIFECYCLE: DONE\n\
TASK008_IMPLEMENTATION_AUTHORITY: NONE";
    for (name, document) in [
        ("Specification", specification),
        ("Decisions", decisions),
        ("Review", review),
        ("Plan", plan),
        ("Intake", intake),
        ("AGENTS", agents),
    ] {
        if document.match_indices(record).count() != 1 {
            return Err(format!(
                "TASK-008 completion gate lacks one synchronized authority record in {name}"
            ));
        }
    }
    let completion = plan
        .split("### TASK-008 completion record")
        .nth(1)
        .and_then(|tail| tail.split("\n### Post-TASK-007 correction").next())
        .ok_or_else(|| "TASK-008 completion record body is missing".to_owned())?;
    for required in [
        "7aeb032a75edbe85050cf470d910bc53a85d74cf",
        "34188886713",
        "required unexecuted tests: `NONE`",
        "Lifecycle: TASK-008 is `DONE`; implementation authority is `NONE`.",
    ] {
        if !completion.contains(required) || !proposal.contains(required) {
            return Err(format!(
                "TASK-008 completion evidence is missing from Plan/proposal: {required}"
            ));
        }
    }
    for id in ACCEPTANCE.iter().chain(TESTS) {
        if !extract_ids(completion)
            .iter()
            .any(|observed| observed == id)
        {
            return Err(format!("TASK-008 completion record is missing {id}"));
        }
    }
    let start_record = plan
        .split("### TASK-008 start record")
        .nth(1)
        .and_then(|tail| tail.split("\n### TASK-008 completion record").next())
        .ok_or_else(|| "TASK-008 start record body is missing".to_owned())?;
    for id in ACCEPTANCE.iter().chain(TESTS).chain(DECISIONS) {
        if !definitions.contains_key(*id) {
            return Err(format!(
                "TASK-008 stable ID lacks canonical definition: {id}"
            ));
        }
        if !extract_ids(start_record)
            .iter()
            .any(|observed| observed == id)
        {
            return Err(format!("TASK-008 start record is missing {id}"));
        }
        if !extract_ids(proposal).iter().any(|observed| observed == id) {
            return Err(format!("TASK-008 proposal is missing {id}"));
        }
    }
    for required in [
        "DEVELOPER_GATE: scripts/verify-task-008.sh developer",
        "FORMAL_COMPLETION_GATE: scripts/verify-task-008.sh formal",
        "migrations/root rebind/deletion/Admin/TASK-009+ remain unauthorized",
        "crates/mengxia-core-proto/build.rs",
        "crates/mengxia-app/src/asset_persistence.rs",
        "crates/mengxia-testkit/tests/ci_orchestration.rs",
        "crates/mengxia-testkit/tests/fixtures/task_007/handshake-v1.1.pb",
    ] {
        if !start_record.contains(required) && !proposal.contains(required) {
            return Err(format!("TASK-008 accepted contract is missing {required}"));
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn validate_task_009_start_gate(
    root: &Path,
    plan: &str,
    proposal: &str,
    specification: &str,
    decisions: &str,
    review: &str,
    intake: &str,
    agents: &str,
    adr: &str,
    definitions: &BTreeMap<String, PathBuf>,
) -> Result<(), String> {
    const ACCEPTANCE: &[&str] = &[
        "AC-011", "AC-091", "AC-092", "AC-093", "AC-094", "AC-095", "AC-096", "AC-097",
    ];
    const TESTS: &[&str] = &[
        "TEST-MIGRATION-009",
        "TEST-SCHEMA-009",
        "TEST-OUTCOME-009",
        "TEST-REPLAY-009",
        "TEST-EVENT-009",
        "TEST-DOMAIN-009",
        "TEST-JSON-009",
        "TEST-CONFIG-009",
        "TEST-PROTO-009",
        "TEST-CLI-009",
        "TEST-AUTH-009",
        "TEST-PROJECT-009",
        "TEST-SUBJECT-009",
        "TEST-WORK-009",
        "TEST-TAKE-009",
        "TEST-ASSET-LIFECYCLE-009",
        "TEST-CONCURRENCY-009",
        "TEST-PAGINATION-009",
        "TEST-CORRUPTION-009",
        "TEST-RECOVERY-009",
        "TEST-ERROR-009",
        "TEST-OBSERVABILITY-009",
        "TEST-LIFECYCLE-009",
        "TEST-ARCH-009",
        "TEST-SUPPLY-009",
        "TEST-DOC-009",
        "TEST-ENDTOEND-009",
    ];
    const DECISION_IDS: &[&str] = &["REVIEW-GAP-005", "ADR-0012"];

    let row = plan
        .lines()
        .find(|line| {
            line.starts_with("| `TASK-009` Asset revision/lifecycle + Project/Subject/Work/Take |")
        })
        .ok_or_else(|| "TASK-009 Plan row is missing".to_owned())?;
    for required in [
        "| `DONE` |",
        "REVIEW-GAP-005 CLOSED; ADR-0012",
        "proposal §3 exact files",
        "AC-091",
        "exact twenty-seven tests",
        "reviewed run `34552988098` PASS",
        "TASK-010+",
    ] {
        if !row.contains(required) {
            return Err(format!(
                "TASK-009 Plan row lacks its accepted scope: {required}"
            ));
        }
    }

    for required in [
        "status: \"ACCEPTED_INCORPORATED_BY_CANONICAL_SPECIFICATION_1_1_35\"",
        "TASK009_PROPOSAL_VERSION: 0.1.5",
        "TASK009_UNRESOLVED_BLOCKING_FINDINGS: NONE",
        "## 17. Active start record",
        "TASK-009 is `DONE`",
    ] {
        if !proposal.contains(required) {
            return Err(format!(
                "TASK-009 proposal lacks accepted marker: {required}"
            ));
        }
    }
    if !adr.starts_with("# ADR-0012:")
        || !adr.contains("- Status: `ACCEPTED`")
        || !adr.contains("TASK-009-GATE-PROPOSAL.md` v0.1.5")
        || !adr.contains("## Decision")
    {
        return Err("TASK-009 requires accepted ADR-0012 bound to proposal v0.1.5".to_owned());
    }

    let record = "TASK009_CANONICAL_GATE: ACCEPTED\n\
TASK009_SPECIFICATION_VERSION: 1.1.34\n\
TASK009_LIFECYCLE: DONE\n\
TASK009_IMPLEMENTATION_AUTHORITY: NONE";
    for (name, document) in [
        ("Specification", specification),
        ("Decisions", decisions),
        ("Review", review),
        ("Plan", plan),
        ("Intake", intake),
        ("AGENTS", agents),
    ] {
        if document.match_indices(record).count() != 1 {
            return Err(format!(
                "TASK-009 completion gate lacks one synchronized authority record in {name}"
            ));
        }
    }

    let start = plan
        .split("### TASK-009 start record")
        .nth(1)
        .and_then(|tail| tail.split("### TASK-009 completion record").next())
        .ok_or_else(|| "TASK-009 historical start record body is missing".to_owned())?;
    for required in [
        "TASK009_LIFECYCLE: IN_PROGRESS",
        "TASK009_IMPLEMENTATION_AUTHORITY: TASK_009_ONLY",
        "No completion evidence is claimed by this record.",
    ] {
        if !start.contains(required) {
            return Err(format!(
                "TASK-009 historical start record lacks immutable chronology: {required}"
            ));
        }
    }

    let completion = plan
        .split("### TASK-009 completion record")
        .nth(1)
        .and_then(|tail| tail.split("\n### Post-TASK-007 correction").next())
        .ok_or_else(|| "TASK-009 completion record body is missing".to_owned())?;
    for required in [
        "fa7a0047c95c8b8eba12e859284223a1a78f51e2",
        "34552988098",
        "required unexecuted tests: `NONE`",
        "Lifecycle: TASK-009 is `DONE`; implementation authority is `NONE`.",
    ] {
        if !completion.contains(required) || !proposal.contains(required) {
            return Err(format!(
                "TASK-009 completion evidence is missing from Plan/proposal: {required}"
            ));
        }
    }
    for id in ACCEPTANCE.iter().chain(TESTS) {
        if !extract_ids(completion)
            .iter()
            .any(|observed| observed == id)
        {
            return Err(format!("TASK-009 completion record is missing {id}"));
        }
    }

    let start_record = plan
        .split("### TASK-009 start record")
        .nth(1)
        .and_then(|tail| tail.split("\n### TASK-009 completion record").next())
        .ok_or_else(|| "TASK-009 start record body is missing".to_owned())?;
    for id in ACCEPTANCE.iter().chain(TESTS).chain(DECISION_IDS) {
        if !definitions.contains_key(*id) {
            return Err(format!(
                "TASK-009 stable ID lacks canonical definition: {id}"
            ));
        }
        if !extract_ids(start_record)
            .iter()
            .any(|observed| observed == id)
        {
            return Err(format!("TASK-009 start record is missing {id}"));
        }
        if !extract_ids(proposal).iter().any(|observed| observed == id) {
            return Err(format!("TASK-009 proposal is missing {id}"));
        }
    }
    for required in [
        "UNSCORED_PREREQUISITE_ONLY: AC-010; REQ-003",
        "CONTRIBUTOR_ONLY: AC-016; AC-041; REQ-006; REQ-015",
        "DEVELOPER_GATE: scripts/verify-task-009.sh developer",
        "FORMAL_COMPLETION_GATE: scripts/verify-task-009.sh formal",
        "AUTHORIZED_FILES: accepted proposal v0.1.5 §3 exact list",
        "TASK-010+ remains unauthorized",
    ] {
        if !start_record.contains(required) {
            return Err(format!("TASK-009 start record is missing {required}"));
        }
    }

    let candidate = fs::read(root.join("docs/proposals/TASK-009-0002-CANDIDATE.sql"))
        .map_err(|error| format!("TASK-009 SQL candidate is unreadable: {error}"))?;
    if candidate.len() != 18_681 {
        return Err(format!(
            "TASK-009 SQL candidate length changed: {}",
            candidate.len()
        ));
    }
    let digest = Sha256::digest(&candidate)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    if digest != "dc95fcfee381d07834e14975a0fdacd0874de9c6512c72ff0ac04777e07522d1" {
        return Err(format!("TASK-009 SQL candidate digest changed: {digest}"));
    }
    Ok(())
}

fn validate_task_003_gate_state(
    plan: &str,
    proposal: &str,
    specification: &str,
    decisions: &str,
    review: &str,
    intake: &str,
    agents: &str,
) -> Result<(), String> {
    const DRAFT_STATUS: &str =
        "> Status: **DRAFT / BLOCKED — REVIEW REQUIRED; NO IMPLEMENTATION AUTHORITY**";
    const ACCEPTED_STATUS_PREFIX: &str =
        "> Status: **ACCEPTED / INCORPORATED BY CANONICAL SPECIFICATION v";
    const BLOCKERS: &[&str] = &[
        "TASK003-BLOCKER-001",
        "TASK003-BLOCKER-002",
        "TASK003-BLOCKER-003",
        "TASK003-BLOCKER-004",
        "TASK003-BLOCKER-005",
        "TASK003-BLOCKER-006",
        "TASK003-BLOCKER-007",
        "TASK003-BLOCKER-008",
        "TASK003-BLOCKER-009",
        "TASK003-BLOCKER-010",
        "TASK003-BLOCKER-011",
        "TASK003-BLOCKER-012",
    ];

    let task_rows: Vec<_> = plan
        .lines()
        .filter(|line| line.starts_with("| `TASK-003` IPC, framing, Client identity |"))
        .collect();
    if task_rows.len() != 1 {
        return Err("TASK-003 plan must contain exactly one lifecycle row".to_owned());
    }
    let task_status = task_rows[0]
        .split('|')
        .nth(2)
        .map(str::trim)
        .ok_or_else(|| "TASK-003 plan row has no status cell".to_owned())?;

    let proposal_statuses: Vec<_> = proposal
        .lines()
        .filter(|line| line.starts_with("> Status: **"))
        .collect();
    if proposal_statuses.len() != 1 {
        return Err("TASK-003 proposal must contain exactly one top-level status".to_owned());
    }
    let proposal_status = proposal_statuses[0];
    let start_headings: Vec<_> = plan
        .lines()
        .filter(|line| line.starts_with("### TASK-003 start record"))
        .collect();
    let completion_headings: Vec<_> = plan
        .lines()
        .filter(|line| line.starts_with("### TASK-003 completion record"))
        .collect();
    let mut blocker_statuses = BTreeMap::new();
    for blocker in BLOCKERS {
        let heading = format!("### `{blocker}`");
        if proposal
            .lines()
            .filter(|line| line.starts_with(&heading))
            .count()
            != 1
        {
            return Err(format!(
                "TASK-003 proposal must contain exactly one blocker heading for {blocker}"
            ));
        }
        let section = proposal
            .split(&heading)
            .nth(1)
            .and_then(|tail| tail.split("\n### ").next())
            .ok_or_else(|| format!("TASK-003 proposal is missing blocker section {blocker}"))?;
        let statuses: Vec<_> = section
            .lines()
            .map(str::trim)
            .filter(|line| line.starts_with("- Status:"))
            .collect();
        if statuses.len() != 1
            || !matches!(statuses[0], "- Status: **OPEN**" | "- Status: **RESOLVED**")
        {
            return Err(format!(
                "TASK-003 blocker {blocker} must have one exact OPEN/RESOLVED status"
            ));
        }
        blocker_statuses.insert(*blocker, statuses[0]);
    }

    match task_status {
        "`PENDING`" => {
            if proposal_status != DRAFT_STATUS {
                return Err("PENDING TASK-003 requires the exact draft status".to_owned());
            }
            if !start_headings.is_empty() || !completion_headings.is_empty() {
                return Err("PENDING TASK-003 must not have start or completion records".to_owned());
            }
            for (name, document) in [
                ("Specification", specification),
                ("Decisions", decisions),
                ("Review", review),
                ("Plan", plan),
                ("Intake", intake),
                ("AGENTS", agents),
            ] {
                if document.contains("TASK003_CANONICAL_GATE: ACCEPTED") {
                    return Err(format!(
                        "PENDING TASK-003 must not have an accepted gate record in {name}"
                    ));
                }
            }
        }
        "`IN_PROGRESS`" | "`DONE`" => {
            let version = proposal_status
                .strip_prefix(ACCEPTED_STATUS_PREFIX)
                .and_then(|value| value.strip_suffix("**"))
                .filter(|value| {
                    !value.is_empty()
                        && value
                            .bytes()
                            .all(|byte| byte.is_ascii_digit() || byte == b'.')
                })
                .ok_or_else(|| {
                    "active TASK-003 requires one exact versioned accepted status".to_owned()
                })?;
            let recorded_version = specification
                .lines()
                .find_map(|line| line.strip_prefix("TASK003_SPECIFICATION_VERSION: "));
            if recorded_version != Some(version) {
                return Err(format!(
                    "TASK-003 accepted status disagrees with its canonical historical Specification v{version} record"
                ));
            }
            let lifecycle = task_status.trim_matches('`');
            let canonical_record = format!(
                "TASK003_CANONICAL_GATE: ACCEPTED\n\
TASK003_SPECIFICATION_VERSION: {version}\n\
TASK003_LIFECYCLE: {lifecycle}\n\
TASK003_PROPOSAL: docs/proposals/TASK-003-GATE-PROPOSAL.md"
            );
            for (name, document) in [
                ("Specification", specification),
                ("Decisions", decisions),
                ("Review", review),
                ("Plan", plan),
                ("Intake", intake),
                ("AGENTS", agents),
            ] {
                if document.match_indices(&canonical_record).count() != 1 {
                    return Err(format!(
                        "active TASK-003 requires one exact synchronized gate record in {name}"
                    ));
                }
            }
            let error_taxonomy_acceptance_record = "TASK003_ERROR_TAXONOMY_CONFLICT: ACCEPTED\n\
TASK003_ERROR_CODES_ADDED: IPC_TRANSPORT_ERROR; PROTOCOL_VERSION_UNSUPPORTED; DEADLINE_EXCEEDED\n\
TASK003_STORAGE_IO_SOURCE_PRESERVED: filesystem/backend\n\
TASK003_UNSUPPORTED_CAPABILITY_SOURCE_PRESERVED: declared Provider/Plugin capability contract";
            for (name, document) in [("Specification", specification), ("Decisions", decisions)] {
                if document
                    .match_indices(error_taxonomy_acceptance_record)
                    .count()
                    != 1
                {
                    return Err(format!(
                        "active TASK-003 requires one exact error-taxonomy decision in {name}"
                    ));
                }
            }
            let cross_task_acceptance_record = "TASK003_AC_OWNERSHIP_CONFLICT: ACCEPTED\n\
TASK003_AC_028_CONTRIBUTORS: TASK-003; TASK-007\n\
TASK003_AC_028_TERMINAL_OWNER: TASK-013\n\
TASK003_AC_029_CONTRIBUTORS: TASK-003; TASK-013; TASK-016; TASK-022\n\
TASK003_AC_029_TASK013_BRANCHES: PLUGIN_GRANT; AUDIT_EXPORT; MANUAL_MIGRATION_ADMIN\n\
TASK003_AC_029_TASK016_BRANCHES: CREDENTIAL\n\
TASK003_AC_029_TASK022_BRANCHES: PURGE\n\
TASK003_AC_029_TERMINAL_OWNER: TASK-023";
            for (name, document) in [
                ("Specification", specification),
                ("Decisions", decisions),
                ("Plan", plan),
            ] {
                if document.match_indices(cross_task_acceptance_record).count() != 1 {
                    return Err(format!(
                        "active TASK-003 requires one exact cross-task AC owner map in {name}"
                    ));
                }
            }
            for (name, document, stale) in [
                ("Specification", specification, "TASK_003_PENDING_OWN_GATE"),
                (
                    "Review",
                    review,
                    "status: \"TASK_004_COMPLETE_WITH_LATER_GATES\"",
                ),
                (
                    "Plan",
                    plan,
                    "status: \"TASK_004_DONE_TASK_003_PENDING_GATE\"",
                ),
                (
                    "Intake",
                    intake,
                    "status: \"TASK_004_DONE_TASK_003_PENDING_GATE\"",
                ),
                ("AGENTS", agents, "TASK-003 pending own gate"),
            ] {
                if document.contains(stale) {
                    return Err(format!(
                        "active TASK-003 retains a stale PENDING current-state marker in {name}"
                    ));
                }
            }
            let agents_lifecycle = if lifecycle == "IN_PROGRESS" {
                "TASK003_LIFECYCLE: IN_PROGRESS"
            } else {
                "TASK003_LIFECYCLE: DONE"
            };
            if !agents.contains(agents_lifecycle) {
                return Err(format!(
                    "active TASK-003 AGENTS state lacks {agents_lifecycle}"
                ));
            }
            if task_rows[0].contains("AC-028")
                || task_rows[0].contains("AC-029")
                || !task_rows[0].contains("AC-060, AC-061, AC-062, AC-063, AC-064")
            {
                return Err(
                    "active TASK-003 plan row must use the exact handshake-only AC-060..AC-064 set without redefining AC-028/AC-029"
                        .to_owned(),
                );
            }
            let later_rows = [
                (
                    "TASK-013",
                    "| `TASK-013` install/grant/revoke/Lease/Broker/audit |",
                ),
                ("TASK-016", "| `TASK-016` Secret/Network Brokers |"),
                ("TASK-023", "| `TASK-023` release gate |"),
            ]
            .into_iter()
            .map(|(task, prefix)| {
                let rows: Vec<_> = plan
                    .lines()
                    .filter(|line| line.starts_with(prefix))
                    .collect();
                if rows.len() != 1 {
                    return Err(format!(
                        "active TASK-003 requires one canonical Plan row for {task}"
                    ));
                }
                Ok((task, rows[0]))
            })
            .collect::<Result<BTreeMap<_, _>, String>>()?;
            let task_013 = later_rows["TASK-013"];
            let task_013_dependencies: BTreeSet<_> = extract_ids(
                task_013
                    .split('|')
                    .nth(4)
                    .ok_or_else(|| "TASK-013 Plan dependency cell is missing".to_owned())?,
            )
            .into_iter()
            .filter(|id| id.starts_with("TASK-"))
            .collect();
            if !["TASK-007", "TASK-008", "TASK-009", "TASK-010", "TASK-012"]
                .iter()
                .all(|dependency| task_013_dependencies.contains(*dependency))
                || !task_013.contains("terminal AC-020, AC-024, AC-026, AC-027, AC-028")
                || !task_013.contains("contributes Asset Broker/Lease evidence to AC-023")
                || task_013.contains("AC-029")
            {
                return Err(
                    "active TASK-003 must synchronize TASK-013's AC-027/AC-028 terminal ownership and TASK-007/008/009/010/012 dependencies"
                        .to_owned(),
                );
            }
            if later_rows["TASK-016"].contains("AC-029") {
                return Err(
                    "active TASK-003 must remove premature AC-029 completion from TASK-016"
                        .to_owned(),
                );
            }
            if !later_rows["TASK-023"].contains("AC-029") {
                return Err(
                    "active TASK-003 must assign terminal AC-029 completion to TASK-023".to_owned(),
                );
            }
            for (blocker, status) in &blocker_statuses {
                if *status != "- Status: **RESOLVED**" {
                    return Err(format!(
                        "active TASK-003 requires RESOLVED status for {blocker}"
                    ));
                }
            }
            if start_headings.len() != 1 {
                return Err("active TASK-003 requires exactly one start record".to_owned());
            }

            let start_tail = plan
                .split(start_headings[0])
                .nth(1)
                .ok_or_else(|| "TASK-003 start record is unreadable".to_owned())?;
            let start_end = start_tail.find("\n### ").unwrap_or(start_tail.len());
            let start_section = &start_tail[..start_end];
            if start_section
                .lines()
                .filter(|line| line.trim() == "```text")
                .count()
                != 1
                || start_section
                    .lines()
                    .filter(|line| line.trim() == "```")
                    .count()
                    != 1
            {
                return Err("TASK-003 start record must contain exactly one text block".to_owned());
            }
            let start = start_section
                .split("```text")
                .nth(1)
                .and_then(|section| section.split("```").next())
                .ok_or_else(|| "TASK-003 start record text block is unreadable".to_owned())?;
            let proposal_start = proposal
                .split("### Accepted start record — active")
                .nth(1)
                .and_then(|section| section.split("```text").nth(1))
                .and_then(|section| section.split("```").next())
                .ok_or_else(|| "TASK-003 proposal start template is unreadable".to_owned())?;
            if start.trim() != proposal_start.trim() {
                return Err(
                    "TASK-003 canonical start record must exactly equal the accepted template"
                        .to_owned(),
                );
            }
            for field in [
                "TASK: TASK-003",
                "STATUS: IN_PROGRESS",
                "AUTHORIZED: exact §4 scope only",
                "FORBIDDEN: exact §4 forbidden list",
            ] {
                if start.lines().filter(|line| *line == field).count() != 1 {
                    return Err(format!(
                        "TASK-003 start record lacks one exact field: {field}"
                    ));
                }
            }
            for field in ["DEPENDENCIES:", "REQUIREMENTS:", "ACCEPTANCE:", "TESTS:"] {
                if start.lines().filter(|line| line.starts_with(field)).count() != 1 {
                    return Err(format!(
                        "TASK-003 start record lacks one exact list field: {field}"
                    ));
                }
            }
            if start.contains("..") {
                return Err("TASK-003 start record must enumerate every stable ID".to_owned());
            }

            let actual_id_list = extract_ids(start);
            let actual_ids: BTreeSet<_> = actual_id_list.iter().cloned().collect();
            if actual_id_list.len() != actual_ids.len() {
                return Err("TASK-003 start record contains a duplicate stable ID".to_owned());
            }
            let expected_ids: BTreeSet<_> = [
                "TASK-003",
                "TASK-002",
                "TASK-004",
                "BASE-007",
                "BASE-008",
                "BASE-012",
                "BASE-013",
                "BASE-014",
                "BASE-016",
                "BASE-017",
                "DEC-007",
                "DEC-012",
                "DEC-016",
                "DEC-017",
                "DEC-019",
                "DEC-021",
                "DEC-022",
                "ADR-0001",
                "ADR-0004",
                "ADR-0005",
                "FUNC-001",
                "API-001",
                "API-002",
                "API-003",
                "API-008",
                "API-009",
                "API-010",
                "SEC-005",
                "SEC-013",
                "SEC-014",
                "SEC-017",
                "SEC-020",
                "SEC-021",
                "REL-001",
                "REL-006",
                "CFG-001",
                "CFG-003",
                "AC-060",
                "AC-061",
                "AC-062",
                "AC-063",
                "AC-064",
                "TEST-PROTO-001",
                "TEST-FRAME-001",
                "TEST-HANDSHAKE-001",
                "TEST-IPC-MACOS-001",
                "TEST-ENDPOINT-003",
                "TEST-CONFIG-003",
                "TEST-AUTH-001",
                "TEST-CLI-001",
                "TEST-ARCH-003",
                "TEST-SUPPLY-003",
                "TEST-DOC-003",
            ]
            .into_iter()
            .map(str::to_owned)
            .collect();
            if actual_ids != expected_ids {
                return Err(format!(
                    "TASK-003 start record ID set differs: expected {expected_ids:?}, got {actual_ids:?}"
                ));
            }

            if task_status == "`IN_PROGRESS`" && !completion_headings.is_empty() {
                return Err("IN_PROGRESS TASK-003 must not have a completion record".to_owned());
            }
            if task_status == "`DONE`" {
                if completion_headings.len() != 1 {
                    return Err("DONE TASK-003 requires exactly one completion record".to_owned());
                }
                let completion_tail = plan
                    .split(completion_headings[0])
                    .nth(1)
                    .ok_or_else(|| "DONE TASK-003 completion record is unreadable".to_owned())?;
                let completion_end = completion_tail
                    .match_indices("\n##")
                    .map(|(index, _)| index)
                    .min()
                    .unwrap_or(completion_tail.len());
                let completion = &completion_tail[..completion_end];
                for (required, expected_evidence) in [
                    ("AC-060", "TEST-FRAME-001"),
                    ("AC-061", "TEST-PROTO-001+TEST-HANDSHAKE-001"),
                    ("AC-062", "TEST-IPC-MACOS-001"),
                    ("AC-063", "TEST-AUTH-001+TEST-CLI-001+TEST-ARCH-003"),
                    (
                        "AC-064",
                        "TEST-HANDSHAKE-001+TEST-ENDPOINT-003+TEST-CONFIG-003",
                    ),
                    (
                        "TEST-PROTO-001",
                        "scripts/verify-task-003.sh#TEST-PROTO-001",
                    ),
                    (
                        "TEST-FRAME-001",
                        "scripts/verify-task-003.sh#TEST-FRAME-001",
                    ),
                    (
                        "TEST-HANDSHAKE-001",
                        "scripts/verify-task-003.sh#TEST-HANDSHAKE-001",
                    ),
                    (
                        "TEST-IPC-MACOS-001",
                        "scripts/verify-task-003-formal-second-uid.sh#TEST-IPC-MACOS-001",
                    ),
                    (
                        "TEST-ENDPOINT-003",
                        "scripts/verify-task-003.sh#TEST-ENDPOINT-003",
                    ),
                    (
                        "TEST-CONFIG-003",
                        "scripts/verify-task-003.sh#TEST-CONFIG-003",
                    ),
                    ("TEST-AUTH-001", "scripts/verify-task-003.sh#TEST-AUTH-001"),
                    ("TEST-CLI-001", "scripts/verify-task-003.sh#TEST-CLI-001"),
                    ("TEST-ARCH-003", "scripts/verify-task-003.sh#TEST-ARCH-003"),
                    (
                        "TEST-SUPPLY-003",
                        "scripts/verify-task-003.sh#TEST-SUPPLY-003",
                    ),
                    ("TEST-DOC-003", "scripts/verify-task-003.sh#TEST-DOC-003"),
                ] {
                    let evidence_prefix = format!("`{required}`: `PASS`; EVIDENCE: ");
                    let exact_line = format!("`{required}`: `PASS`; EVIDENCE: {expected_evidence}");
                    let evidence_lines: Vec<_> = completion
                        .lines()
                        .map(str::trim)
                        .filter(|line| line.starts_with(&evidence_prefix))
                        .collect();
                    if evidence_lines.len() != 1 || evidence_lines[0] != exact_line {
                        return Err(format!(
                            "DONE TASK-003 requires exact mapped PASS evidence for {required}"
                        ));
                    }
                }
                if ["`SKIP`", "`UNVERIFIABLE`", "`PARTIAL`", "`FAIL`"]
                    .iter()
                    .any(|status| completion.contains(status))
                {
                    return Err(
                        "DONE TASK-003 completion evidence contains a non-PASS status".to_owned(),
                    );
                }
                for (prefix, exact_provenance) in [
                    (
                        "FORMAL_SECOND_UID_CI_REPOSITORY: ",
                        "FORMAL_SECOND_UID_CI_REPOSITORY: XiaTian-X/MengXia",
                    ),
                    (
                        "FORMAL_SECOND_UID_CI_WORKFLOW: ",
                        "FORMAL_SECOND_UID_CI_WORKFLOW: .github/workflows/ci.yml",
                    ),
                    (
                        "FORMAL_SECOND_UID_CI_JOB: ",
                        "FORMAL_SECOND_UID_CI_JOB: task-003-second-uid",
                    ),
                    (
                        "FORMAL_SECOND_UID_CI_RUNNER: ",
                        "FORMAL_SECOND_UID_CI_RUNNER: macos-26",
                    ),
                ] {
                    let provenance_lines: Vec<_> = completion
                        .lines()
                        .map(str::trim)
                        .filter(|line| line.starts_with(prefix))
                        .collect();
                    if provenance_lines.len() != 1 || provenance_lines[0] != exact_provenance {
                        return Err(format!(
                            "DONE TASK-003 requires exact formal CI provenance: {exact_provenance}"
                        ));
                    }
                }
                let formal_commits: Vec<_> = completion
                    .lines()
                    .map(str::trim)
                    .filter_map(|line| line.strip_prefix("FORMAL_SECOND_UID_CI_COMMIT: "))
                    .collect();
                if formal_commits.len() != 1
                    || formal_commits[0].len() != 40
                    || !formal_commits[0]
                        .bytes()
                        .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
                {
                    return Err(
                        "DONE TASK-003 requires one 40-character lowercase formal CI commit"
                            .to_owned(),
                    );
                }
                let formal_runs: Vec<_> = completion
                    .lines()
                    .map(str::trim)
                    .filter_map(|line| line.strip_prefix("FORMAL_SECOND_UID_CI_RUN: "))
                    .collect();
                if formal_runs.len() != 1
                    || formal_runs[0].is_empty()
                    || !formal_runs[0].bytes().all(|byte| byte.is_ascii_digit())
                    || formal_runs[0].bytes().all(|byte| byte == b'0')
                {
                    return Err(
                        "DONE TASK-003 requires one positive formal second-UID CI run ID"
                            .to_owned(),
                    );
                }
                let formal_results: Vec<_> = completion
                    .lines()
                    .map(str::trim)
                    .filter(|line| line.starts_with("FORMAL_SECOND_UID_CI_RESULT: "))
                    .collect();
                if formal_results.len() != 1
                    || formal_results[0] != "FORMAL_SECOND_UID_CI_RESULT: PASS"
                {
                    return Err(
                        "DONE TASK-003 requires one exact formal second-UID CI PASS result"
                            .to_owned(),
                    );
                }
            }
        }
        _ => return Err("TASK-003 has an unsupported lifecycle status".to_owned()),
    }

    for required in [
        "TASK003-BLOCKER-001",
        "TASK003-BLOCKER-002",
        "TASK003-BLOCKER-003",
        "TASK003-BLOCKER-004",
        "TASK003-BLOCKER-005",
        "TASK003-BLOCKER-006",
        "TASK003-BLOCKER-007",
        "TASK003-BLOCKER-008",
        "TASK003-BLOCKER-009",
        "TASK003-BLOCKER-010",
        "TASK003-BLOCKER-011",
        "TASK003-BLOCKER-012",
        "## 5. Proposed exact wire contract",
        "### 5.1 Decode-depth enforcement",
        "## 6. Proposed bounded lifecycle",
        "## 7. Proposed opened-Library composition API",
        "## 8. Proposed configuration and runtime endpoint contract",
        "## 9. Proposed dependencies and reproducible code generation",
        "## 11. Proposed stable registry and start-record template",
        "| `MENGXIA_MAX_DECODE_DEPTH` | 64 |",
        "`prost` keeps its default recursion guard as defense in depth",
        "`safe_details` MUST be empty",
        "a peer negotiated to\n  1.0 always retains this terminal-close behavior",
        "every unfinished Tokio\n  task is explicitly aborted",
        "`TMPDIR` is an\n  explicitly declared untrusted source",
        "fixed `.mengxia.runtime-owner-v1.staging`",
        "A zero/partial staging file is never deleted, truncated,\n  overwritten or recreated automatically",
        "preserved operator-visible fail-closed state",
        "### 8.3 Exact TASK-003 CLI/daemon contract",
        "mengxiad serve [--library-root PATH] [--client-endpoint PATH]",
        "mengxia handshake [--client-endpoint PATH] [--max-frame-bytes ASCII_U64]",
        "MENGXIA_HANDSHAKE_OK protocol=1.0 request_id=<canonical UUIDv7>",
        "MENGXIA_ERROR code=<ERROR_CODE>",
        "connect/write/flush/read/reset or EOF before a complete response to generic\n  `IPC_TRANSPORT_ERROR`",
        "the server uses\n  `PROTOCOL_VERSION_UNSUPPORTED` only when a valid `ClientHello` has no common version",
        "Expiry of the one absolute client deadline is `DEADLINE_EXCEEDED`",
        "`IPC_TRANSPORT_ERROR`; source = local IPC connect/write/flush/read/close transport",
        "`PROTOCOL_VERSION_UNSUPPORTED`; source = authenticated local IPC version",
        "The first SIGINT or SIGTERM\n  starts exactly §6's",
        "`--help` is side-effect free",
        "finally-style error aggregation",
        "private `#[cfg(test)]` pure authorization seam",
        "private `#[cfg(test)]` listener fixture",
        "production-path connection fails at the OS boundary",
        "MENGXIA_TASK003_TEST_ROLE=second_uid_client",
        "MENGXIA_TASK003_TEST_ENDPOINT=<exact fixture path>",
        "task_003_real_second_uid_peer_is_rejected_before_frame",
        "mengxia-task003-ci",
        "/usr/bin/sudo -n -u mengxia-task003-ci --",
        "first unused decimal UID in the closed range 600..=699",
        "eUID 0 follows the same equality checks but receives no containment",
        "/bin/test -x <absolute-current-test-executable>",
        "cargo test -p mengxiad --bin mengxiad --locked --offline task_003_real_second_uid_peer_is_rejected_before_frame -- --exact --ignored --nocapture",
        "CONFLICT:\nSource A: Specification v1.1.14 says Option A",
        "CONFLICT:\nSource A: Specification v1.1.14 limits STORAGE_IO_ERROR",
        "TASK003_ERROR_TAXONOMY_CONFLICT: ACCEPTED",
        "manual/destructive Library migration\n  administration",
        "TASK003_AC_OWNERSHIP_CONFLICT: ACCEPTED",
        "TASK003_AC_029_TASK013_BRANCHES: PLUGIN_GRANT; AUDIT_EXPORT; MANUAL_MIGRATION_ADMIN",
        "TASK003_AC_028_TERMINAL_OWNER: TASK-013",
        "TASK003_AC_029_TERMINAL_OWNER: TASK-023",
        "`scripts/verify-task-003-formal-second-uid.sh` and\n`scripts/run-task-003-second-uid.sh`",
        "task003_run TEST-IPC-MACOS-001 -- ./scripts/run-task-003-second-uid.sh",
        "task003_run TEST-PROTO-001 -- cargo test",
        "comment-only fake map and a failing mapped command",
        "FORMAL_SECOND_UID_CI_REPOSITORY: XiaTian-X/MengXia",
        "REL-001; REL-006; CFG-001; CFG-003",
    ] {
        if !proposal.contains(required) {
            return Err(format!(
                "TASK-003 gate is missing required draft evidence: {required}"
            ));
        }
    }

    Ok(())
}

fn validate_task_004_active_contract(
    plan: &str,
    proposal: &str,
    definitions: &BTreeMap<String, PathBuf>,
) -> Result<(), String> {
    for marker in [
        "Status: **ACCEPTED / INCORPORATED BY CANONICAL SPECIFICATION v1.1.13**",
        "authorizes only the exact TASK-004 start record",
        "no custom SQLite VFS",
        "SQLITE_OPEN_NOFOLLOW",
        "third_party/libsqlite3-sys-0.38.2",
        "repository-explicit SQLite C defines are exactly",
        "SQLITE_OMIT_LOAD_EXTENSION",
        "sqlite-compile-options-allowlist.txt",
        "exact migration filename is `0000_store_bootstrap.sql`",
        "`migration_name` is `0000_store_bootstrap`",
        "ORDER BY migration_sequence ASC",
        ".mengxia.bootstrap-intent",
        "Names, file type, UID and mode alone never grant cleanup permission",
        "Complete recovery state table",
        "Lock only",
        "may be created only while descriptor-relative enumeration proves",
        "would permit split-brain",
        "`fsync` the lock file; `fsync` the",
        "post-lock snapshot",
        "owned by the daemon effective UID",
        "must be local APFS",
        "Every retained prefix directory",
        "MNT_IGNORE_OWNERSHIP",
        "`mengxia-platform-fs`",
        "accepted eighteenth canonical",
        "`mengxia-store-sqlite` keeps",
        "`#![forbid(unsafe_code)]`",
        "Apple ACL calls are absent from `libc` 0.2.189",
        "include/mengxia_acl_shim.h",
        "src/macos_acl_shim.c",
        "src/macos_acl_abi_probe.c",
        "No `cc` crate, shell, PATH lookup or response file participates",
        "macos-acl-ffi-toolchain-v1.toml",
        "Xcode `26.6` build `17F113`",
        "d2e4bf622758eee1bf7267c060497fb2c41e098d37b0fca8be73898dc7e14eda",
        "9511f84f0abe1e108e10979900d4fea8567534aef78f0984f7050c49f6c29ff7",
        "0d41e97fd26c5dd2a268ddb1a5c07b7f8f9e6f0cd28922d92b5b19aec7c42849",
        "`TASK004-BLOCKER-008`",
        "`TASK004-BLOCKER-009`",
        "current `.github/workflows/ci.yml` uses `runs-on: macos-15`",
        "`runs-on: macos-26`",
        "/usr/bin/sudo /usr/bin/xcode-select --switch\n  /Applications/Xcode_26.6.app/Contents/Developer",
        "runner label is discovery evidence, not proof",
        "`ImageOS`, `ImageVersion`",
        "before every Cargo invocation",
        "`/Applications` is the sole writable-\n  ancestor exception",
        "| `/Applications` | real directory",
        "UID `0`, GID `80` (`admin`), mode exactly `0775`",
        "OS root and members of GID 80 are privileged",
        "`/usr/bin/id -u`, `/usr/bin/id -g` and `/usr/bin/id -G`",
        "every repository/dependency subprocess\nlaunched with the build account's credentials",
        "malicious/concurrent root, admin\nor same-credential build process is out of scope",
        "`developer` is the default local build class",
        "`attested` is selected only by the formal CI/release verification command",
        "owner is UID `0` or the recorded build eUID",
        "same pure metadata-policy function",
        "never chmod, chown or replace real `/Applications`",
        "post-archive mutation",
        "Command::env_clear()",
        "`CC`, `CFLAGS`, `CPPFLAGS`, `CPATH`",
        "`MENGXIA_ACL_TESTING` is always rejected",
        "mengxia-acl-build-command-v1.json",
        "__MAC_OS_X_VERSION_MAX_ALLOWED < 101300",
        "struct mengxia_acl_summary_v1",
        "exactly 40 bytes with alignment 4",
        "0=OK",
        "6=ENTRY_LIMIT_EXCEEDED",
        "7=UNKNOWN_FLAG_BITS",
        "ACL_MAX_ENTRIES==128",
        "ACL_ENTRY_ONLY_INHERIT",
        "extern acl_t acl_get_fd_np",
        "extern acl_t acl_dup",
        "extern ssize_t acl_copy_ext",
        "acl_get_fd_np",
        "acl_get_tag_type",
        "acl_get_flagset_np",
        "acl_get_flag_np",
        "iterate entries separately",
        "`acl_flags` is read by calling `acl_get_flagset_np` on the `acl_t` itself",
        "`entry_flags_or` is\nproduced by a separate call on every `acl_entry_t`",
        "portable big-endian `acl_copy_ext`",
        "after 128 accepted entries",
        "16,384 bytes",
        "neither the ACL-object flag word nor any entry flag word contained",
        "private hidden C\nbackend table",
        "there is no production/test preprocessor branch",
        "Zero ACL\nentries is accepted",
        "ACL-object `DEFER_INHERIT` is\nforbidden",
        "the only permitted ACL-object bit is `NO_INHERIT`",
        "`entry_count == 0`, `acl_flags == 0`",
        "no ACE can be copied to the new root",
        "one private `macos_ffi` module",
        "no public unchecked constructor",
        "`FixedSqliteChildPath<'_>`",
        "This trait **does permit** any Rust holder to copy or\nformat the path",
        "Repository policy—not the Rust\ntype system",
        "must compile successfully and\nthen fail this repository architecture lint",
        "stock_sqlite_open",
        "Separate compile-fail fixtures cover only private",
        "`O_NOFOLLOW` on one `open` protects only",
        "creates a `ValidatedAbsolutePath` by walking from",
        "`ValidatedAbsolutePath::revalidate_chain()`",
        "Merely `fstat`-ing the old handles",
        "`SQLITE_OPEN_NOFOLLOW` is defense in",
        "root process or arbitrary process already running",
        "Invalid/truncated intent",
        ".library.sqlite3.bootstrap",
        "linkat",
        "exactly 256-byte",
        "SHA-256 over bytes `[0, 224)` only",
        "61d3132622fa1ef1e69b1062be3b1a0eb4af990ce36153a041f7a4dce8a180f7",
        "encode-to-golden",
        "STORAGE_BUSY",
        "StorageBusy",
        "storage_busy_total",
        "STORAGE_CONFIGURATION_ERROR",
        "StorageConfigurationError",
        "storage_configuration_errors_total",
        "shared-cache mode is disabled",
        "sqlite3_busy_timeout",
        "not a guaranteed minimum",
        "ID_GENERATION_UNAVAILABLE",
        "`NOMEM`; filesystem",
        "unknown primary code maps to `INTERNAL_ERROR`",
        "linearization point is successful insertion",
        "Shutdown is the sole",
        "Typed `StoreConfig` DTO and pure validation boundary",
        "precedence—CLI flag, then\nenvironment",
        "`MENGXIA_LIBRARY_ROOT`",
        "`ResolvedStoreConfig`",
        "never reads CLI arguments",
        "does not implement or test a substitute production resolver",
        "contains no layered-resolver\nfixture",
        "TASK-003 canonicalization must allocate and trace the IDs",
        "TASK-004 may complete its\nstore-only scope",
        "TEST-CONFIG-004",
        "MENGXIA_DB_BUSY_TIMEOUT_MS",
        "every\nfailure preceding any Library-root entry",
        "complete `sqlite_schema` row set exactly matches this allowlist",
        "no view, trigger, manual index",
        "BootstrapClock",
        "seconds and nanos must be byte-for-byte equal",
        "worker panic/join failure or invariant defect",
        "WAL and SHM expected-result matrix",
        "SHM is never treated as canonical database content",
        "Required WAL-reset concurrency regression",
        "writer A, writer B",
        "standalone test-only engine database",
        "wal_reset_probe",
        "production code cannot",
        "Every checkpoint call has a phase-specific allowed result",
        "SQLITE_CHECKPOINT_FULL",
        "SQLITE_CHECKPOINT_RESTART",
        "SQLITE_CHECKPOINT_TRUNCATE",
        "16 fixed deterministic schedule seeds",
        "full intent record written, before intent-file fsync",
        "| 23 | valid canonical",
        "SIGKILL visibility",
        "sealed `BootstrapFsOps` fault seam",
        "absence or rollback of a returned",
        "process-termination recovery only",
        "does not enable SQLite `fullfsync`",
        "`F_FULLFSYNC`",
        "power-loss or physical-media ordering claim",
        "`library_meta.created_at_seconds/nanos` exactly equal",
        "intent UUID/migration/timestamp mismatch",
        "TEST-WAL-004",
        "TEST-CORRUPTION-004",
        "AC-073",
        "TEST-PATH-004",
        "Required whole-prefix and FFI-boundary matrix",
        "SQLite-open seam is not called",
        "a conforming non-inheritable deny-only ancestor/final-parent ACL is not an error",
        "explicitly no production precedence PASS claim",
    ] {
        if !proposal.contains(marker) {
            return Err(format!("TASK-004 accepted contract is missing {marker}"));
        }
    }

    let task_done = plan.contains("| `TASK-004` SQLite/migration engine | `DONE` |");
    if !task_done && !plan.contains("| `TASK-004` SQLite/migration engine | `IN_PROGRESS` |") {
        return Err("accepted TASK-004 must be IN_PROGRESS or DONE".to_owned());
    }

    let implementation_scope = proposal
        .split("## 8. Exact authorized implementation scope")
        .nth(1)
        .and_then(|section| section.split("## 9. Stable acceptance registry").next())
        .ok_or_else(|| "TASK-004 exact implementation scope is missing".to_owned())?;
    for marker in [
        "`.github/workflows/ci.yml`",
        "arm64 `macos-26` runner",
        "fail-closed platform preflight before Cargo",
        "preserving all existing security and TASK-001 gates",
    ] {
        if !implementation_scope.contains(marker) {
            return Err(format!(
                "TASK-004 implementation scope is missing CI boundary: {marker}"
            ));
        }
    }

    let task_004_row = plan
        .lines()
        .find(|line| line.starts_with("| `TASK-004` SQLite/migration engine |"))
        .ok_or_else(|| "TASK-004 plan row is missing".to_owned())?;
    for required in ["CFG-001", "CFG-003", "BASE-015"] {
        if !extract_ids(task_004_row).iter().any(|id| id == required) {
            return Err(format!("TASK-004 plan row is missing {required}"));
        }
    }
    if !plan.contains("### TASK-004 start record") {
        return Err("active TASK-004 must have a canonical start record".to_owned());
    }
    if plan.contains("no blocker applies to TASK-001..TASK-005") {
        return Err("Phase 0 must not erase TASK-004's task-local blocker".to_owned());
    }
    if proposal.contains("## 11. Proposed start-record template")
        || proposal.contains("The proposed compile-time set is exactly:")
        || proposal.contains("SQLite `BUSY`/`LOCKED` after the configured busy budget")
        || proposal.contains("elapsed never exceeds busy upper bound")
        || proposal.contains("Every case fails before\nwriter/read admission")
        || proposal.contains("production constructor snapshots only")
        || proposal.contains("three TASK-004 database environment keys are captured")
        || proposal.contains("it adds no unsafe code")
        || proposal.contains("`macos_fs_security_ffi.rs` module in `mengxia-store-sqlite`")
        || proposal.contains("The crate changes from `forbid(unsafe_code)`")
        || proposal.contains("serialization or raw-path conversion")
        || proposal.contains("test-only layered\nresolver fixture")
        || proposal.contains("cc = { version = \"=1.2.62\"")
        || proposal.contains("macro-injected deterministic fakes")
        || proposal.contains("conversion to an owned/raw path, persistence, copying")
        || proposal.contains("Compile-fail and architecture tests reject token construction")
        || proposal.contains("parent/root/file allow, deny or inherited ACL")
        || proposal.contains("ownership-disabled volume or extended ACL fail")
        || proposal.contains("opens that parent as a directory\nwith no-follow semantics")
        || proposal.contains("| 3 | root empty or lock only")
        || proposal.contains("| 8 | intent absent")
        || proposal.contains("| 19 | staging only")
        || proposal.contains("restart-visibility uncertain")
        || proposal.contains("intent present or absent")
        || proposal.contains("selected bundle and every\n  retained ancestor must be root-owned")
    {
        return Err("TASK-004 contract contains a superseded contract".to_owned());
    }

    let checklist = proposal
        .split("## 11. Canonical start-record inputs")
        .nth(1)
        .and_then(|section| section.split("```text").nth(1))
        .and_then(|section| section.split("```").next())
        .ok_or_else(|| "TASK-004 canonical start inputs are missing".to_owned())?;
    if checklist.contains("..") || checklist.contains('/') {
        return Err("TASK-004 checklist must enumerate full stable IDs".to_owned());
    }

    for required in [
        "TASK-004",
        "TASK-002",
        "BASE-011",
        "BASE-013",
        "BASE-014",
        "BASE-015",
        "BASE-017",
        "DEC-017",
        "DEC-020",
        "DEC-021",
        "DEC-022",
        "ADR-0001",
        "ADR-0003",
        "ADR-0004",
        "ADR-0005",
        "ADR-0006",
        "FUNC-001",
        "DATA-001",
        "DATA-005",
        "DATA-006",
        "DATA-007",
        "DATA-011",
        "REL-001",
        "SEC-017",
        "SEC-020",
        "SEC-021",
        "CFG-001",
        "CFG-003",
        "AC-065",
        "AC-066",
        "AC-067",
        "AC-068",
        "AC-069",
        "AC-070",
        "AC-071",
        "AC-072",
        "AC-073",
        "TEST-SQLITE-004",
        "TEST-CONFIG-004",
        "TEST-BOOTSTRAP-004",
        "TEST-PATH-004",
        "TEST-MIGRATION-004",
        "TEST-LOCK-004",
        "TEST-QUEUE-004",
        "TEST-ERROR-004",
        "TEST-RECOVERY-004",
        "TEST-WAL-004",
        "TEST-CORRUPTION-004",
        "TEST-ARCH-004",
        "TEST-SUPPLY-004",
        "TEST-DOC-004",
    ] {
        if !extract_ids(checklist).iter().any(|id| id == required) {
            return Err(format!("TASK-004 checklist is missing full ID {required}"));
        }
    }

    let start = plan
        .split("### TASK-004 start record")
        .nth(1)
        .and_then(|section| section.split("```text").nth(1))
        .and_then(|section| section.split("```").next())
        .ok_or_else(|| "TASK-004 canonical start record is missing".to_owned())?;
    if start.contains("..") {
        return Err("TASK-004 start record must enumerate full stable IDs".to_owned());
    }
    validate_references(start, definitions)?;
    for id in extract_ids(checklist) {
        if namespace(&id).is_some() && !extract_ids(start).iter().any(|active| active == &id) {
            return Err(format!(
                "TASK-004 start record is missing accepted input {id}"
            ));
        }
    }

    if task_done {
        let completion = plan
            .split("### TASK-004 completion record")
            .nth(1)
            .and_then(|section| section.split("## 6. Phases and gates").next())
            .ok_or_else(|| "DONE TASK-004 lacks a completion record".to_owned())?;
        for required in [
            "AC-065",
            "AC-066",
            "AC-067",
            "AC-068",
            "AC-069",
            "AC-070",
            "AC-071",
            "AC-072",
            "AC-073",
            "TEST-SQLITE-004",
            "TEST-CONFIG-004",
            "TEST-BOOTSTRAP-004",
            "TEST-PATH-004",
            "TEST-MIGRATION-004",
            "TEST-LOCK-004",
            "TEST-QUEUE-004",
            "TEST-ERROR-004",
            "TEST-RECOVERY-004",
            "TEST-WAL-004",
            "TEST-CORRUPTION-004",
            "TEST-ARCH-004",
            "TEST-SUPPLY-004",
            "TEST-DOC-004",
            "SEC-017",
            "SEC-020",
            "SEC-021",
        ] {
            if !completion.contains(&format!("`{required}`: `PASS`")) {
                return Err(format!("DONE TASK-004 lacks PASS evidence for {required}"));
            }
        }
    }

    Ok(())
}

fn extract_ids(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut ids = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index].is_ascii_uppercase()
            && (index == 0 || !is_id_character(bytes[index.saturating_sub(1)]))
        {
            let start = index;
            while index < bytes.len() && is_id_character(bytes[index]) {
                index += 1;
            }
            if let Ok(candidate) = std::str::from_utf8(&bytes[start..index])
                && let Some(id) = parse_exact_id(candidate)
            {
                ids.push(id);
            }
        } else {
            index += 1;
        }
    }
    ids
}

fn is_id_character(byte: u8) -> bool {
    byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'-'
}

fn parse_exact_id(candidate: &str) -> Option<String> {
    let candidate = candidate.trim_matches('-');
    let (prefix, number) = candidate.rsplit_once('-')?;
    if !(3..=4).contains(&number.len()) || !number.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    if prefix
        .split('-')
        .any(|part| part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_uppercase()))
    {
        return None;
    }
    let first_namespace = prefix.split('-').next()?;
    NAMESPACES
        .contains(&first_namespace)
        .then(|| candidate.to_owned())
}

fn namespace(id: &str) -> Option<&str> {
    id.split('-').next()
}

fn split_id(id: &str) -> Result<(&str, u32), String> {
    let (prefix, number) = id
        .rsplit_once('-')
        .ok_or_else(|| format!("malformed stable ID {id}"))?;
    let number = number
        .parse()
        .map_err(|_| format!("malformed numeric suffix in {id}"))?;
    Ok((prefix, number))
}
