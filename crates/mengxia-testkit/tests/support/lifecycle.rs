use std::collections::BTreeMap;

const BROKER_FIELDS: &[&str] = &[
    "id",
    "owner",
    "status",
    "authority",
    "product_authority",
    "gate",
    "task007",
    "task008",
    "task009",
    "task010",
    "task011",
    "reviewed_foundation",
    "features",
    "requirements_policy",
    "requirements_evidence",
    "acceptance",
    "acceptance_contribution",
    "test",
    "accounting_test",
    "parent_completion",
    "local_evidence",
    "pr_head",
    "pr_run",
    "main_head",
    "main_run",
];

const PLAN_CONTRACT: &[(&str, &str)] = &[
    ("id", "PLAN_FOUNDATION"),
    ("owner", "TASK-015"),
    ("product_authority", "NONE"),
    ("gate", "ACCEPTED"),
    ("task009", "DONE"),
    ("features", "FUNC-005"),
    ("requirements", "REQ-006.SEC-017.CFG-003"),
    ("acceptance", "AC-112.AC-113.AC-114"),
    ("test_input", "TEST-PLAN-INPUT-001"),
    ("test_graph", "TEST-PLAN-GRAPH-001"),
    ("accounting_test", "TEST-PLAN-ACCOUNTING-001"),
    ("output", "NON_RUNNABLE_PLAN_CANDIDATE"),
    ("parent_completion", "NOT_CLAIMED"),
];
const PLAN_STATE: &[&str] = &[
    "status",
    "authority",
    "local_evidence",
    "pr_head",
    "pr_run",
    "main_head",
    "main_run",
];

// Closed subset: sections and quoted ASCII scalar values; no escapes, arrays,
// commands, paths or executable conditions. Deliberately no TOML dependency.
pub fn parse(text: &str) -> Result<BTreeMap<String, String>, String> {
    if text.len() > 4096 || !text.is_ascii() {
        return Err("lifecycle record is oversized or non-ASCII".into());
    }
    let allowed = [
        "versions.specification",
        "versions.decisions",
        "versions.review",
        "versions.plan",
        "versions.intake",
        "maintenance.id",
        "maintenance.status",
        "maintenance.authority",
        "maintenance.pr_head",
        "maintenance.pr_run",
        "maintenance.main_head",
        "maintenance.main_run",
    ];
    let reviewed_fields = [
        "id",
        "owner",
        "status",
        "authority",
        "product_authority",
        "gate",
        "task010",
        "task011",
        "features",
        "requirements",
        "acceptance_contribution",
        "test",
        "parent_completion",
        "local_evidence",
        "pr_head",
        "pr_run",
        "main_head",
        "main_run",
    ];
    let mut section = "";
    let mut sections = std::collections::BTreeSet::new();
    let mut result = BTreeMap::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') {
            if section == "plan_foundation" {
                return Err("plan foundation must be the final section".into());
            }
            section = match line {
                "[plan_foundation]" => "plan_foundation",
                "[versions]" => "versions",
                "[maintenance]" => "maintenance",
                "[reviewed_native_foundation]" => "reviewed_native_foundation",
                "[broker_foundation]" => "broker_foundation",
                _ => return Err("unknown lifecycle section".into()),
            };
            if !sections.insert(section) {
                return Err("duplicate lifecycle section".into());
            }
            continue;
        }
        let (key, value) = line.split_once('=').ok_or("missing scalar assignment")?;
        let key = format!("{section}.{}", key.trim());
        let reviewed_key = key.strip_prefix("reviewed_native_foundation.");
        let broker_key = key.strip_prefix("broker_foundation.");
        let plan_key = key.strip_prefix("plan_foundation.");
        if !allowed.contains(&key.as_str())
            && !plan_key.is_some_and(|key| {
                PLAN_STATE.contains(&key) || PLAN_CONTRACT.iter().any(|&(field, _)| key == field)
            })
            && !reviewed_key.is_some_and(|key| reviewed_fields.contains(&key))
            && !broker_key.is_some_and(|key| BROKER_FIELDS.contains(&key))
        {
            return Err(format!("unknown lifecycle field {key}"));
        }
        let value = value
            .trim()
            .strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
            .ok_or("lifecycle value must be quoted")?;
        if value.is_empty()
            || value.len() > 64
            || !value
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
        {
            return Err("invalid lifecycle scalar".into());
        }
        if result.insert(key, value.to_owned()).is_some() {
            return Err("duplicate lifecycle field".into());
        }
    }
    let has_reviewed = sections.contains("reviewed_native_foundation");
    let has_broker = sections.contains("broker_foundation");
    let has_plan = sections.contains("plan_foundation");
    let expected_len = allowed.len()
        + if has_plan {
            PLAN_CONTRACT.len() + PLAN_STATE.len()
        } else {
            0
        }
        + if has_broker { BROKER_FIELDS.len() } else { 0 }
        + if has_reviewed {
            reviewed_fields.len()
        } else {
            0
        };
    if result.len() != expected_len || allowed.iter().any(|key| !result.contains_key(*key)) {
        return Err("missing lifecycle fields".into());
    }
    for key in &allowed[..5] {
        let parts: Vec<_> = result[*key].split('.').collect();
        if parts.len() != 3
            || parts.iter().any(|p| {
                p.is_empty()
                    || !p.bytes().all(|b| b.is_ascii_digit())
                    || (p.len() > 1 && p.starts_with('0'))
            })
        {
            return Err("invalid document version".into());
        }
    }
    if result["maintenance.id"] != "MAINT-002" {
        return Err("wrong maintenance identity".into());
    }
    let expected_authority = match result["maintenance.status"].as_str() {
        "PENDING" | "DONE" => "NONE",
        "IN_PROGRESS" => "MAINT_002_CI_ONLY",
        _ => return Err("invalid maintenance status".into()),
    };
    if result["maintenance.authority"] != expected_authority {
        return Err("over-broad or stale authority".into());
    }
    for key in ["maintenance.pr_head", "maintenance.main_head"] {
        let v = &result[key];
        if v == "PENDING" && result["maintenance.status"] != "DONE" {
            continue;
        }
        if v.len() != 40
            || !v
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err("missing or invalid evidence commit".into());
        }
    }
    for key in ["maintenance.pr_run", "maintenance.main_run"] {
        let v = &result[key];
        if v == "PENDING" && result["maintenance.status"] != "DONE" {
            continue;
        }
        if v.starts_with('0') || v.parse::<u64>().ok().filter(|n| *n > 0).is_none() {
            return Err("missing or invalid evidence run".into());
        }
    }
    if has_reviewed {
        validate_reviewed_foundation(&result)?;
    }
    if has_broker {
        validate_broker_foundation(&result)?;
    }
    if has_plan {
        validate_plan_foundation(&result)?;
    }
    Ok(result)
}

fn validate_plan_foundation(record: &BTreeMap<String, String>) -> Result<(), String> {
    let value = |key: &str| {
        record
            .get(&format!("plan_foundation.{key}"))
            .map(String::as_str)
            .ok_or_else(|| format!("missing plan foundation {key}"))
    };
    for &(key, expected) in PLAN_CONTRACT {
        if value(key)? != expected {
            return Err(format!("invalid plan foundation {key}"));
        }
    }
    let done = match (
        value("status")?,
        value("authority")?,
        value("local_evidence")?,
    ) {
        ("IN_PROGRESS", "PLAN_FOUNDATION_ONLY", "PENDING") => false,
        ("DONE", "NONE", "LOCAL_PASS") => true,
        _ => return Err("inconsistent plan foundation lifecycle".into()),
    };
    for (key, kind) in [
        ("pr_head", "head"),
        ("main_head", "head"),
        ("pr_run", "run"),
        ("main_run", "run"),
    ] {
        let evidence = value(key)?;
        if !done && evidence == "PENDING" {
            continue;
        }
        let valid = if kind == "head" {
            evidence.len() == 40
                && evidence.bytes().any(|b| b != b'0')
                && evidence
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        } else {
            !evidence.starts_with('0') && evidence.parse::<u64>().is_ok_and(|run| run > 0)
        };
        if !done || !valid {
            return Err(format!("invalid plan foundation evidence {key}"));
        }
        // A different job role does not make another scope's evidence reusable.
        let own = format!("plan_foundation.{key}");
        let suffix = format!("_{kind}");
        if record
            .iter()
            .any(|(other, v)| *other != own && other.ends_with(&suffix) && v == evidence)
        {
            return Err(format!("duplicate plan foundation evidence {key}"));
        }
    }
    Ok(())
}

fn validate_broker_foundation(record: &BTreeMap<String, String>) -> Result<(), String> {
    let value = |key: &str| {
        record
            .get(&format!("broker_foundation.{key}"))
            .map(String::as_str)
            .ok_or_else(|| format!("missing broker foundation {key}"))
    };
    for (key, expected) in [
        ("id", "BROKER_FOUNDATION"),
        ("owner", "TASK-013"),
        ("product_authority", "NONE"),
        ("gate", "ACCEPTED"),
        ("task007", "DONE"),
        ("task008", "DONE"),
        ("task009", "DONE"),
        ("task010", "DONE"),
        ("task011", "DONE"),
        ("reviewed_foundation", "DONE"),
        ("features", "FUNC-006.FUNC-007"),
        (
            "requirements_policy",
            "SEC-001.SEC-003.SEC-004.SEC-005.SEC-006.SEC-008",
        ),
        (
            "requirements_evidence",
            "SEC-010.SEC-012.SEC-016.SEC-017.SEC-019.SEC-021.SEC-022.CFG-003",
        ),
        ("acceptance", "AC-109.AC-110.AC-111"),
        (
            "acceptance_contribution",
            "AC-024.AC-026.AC-028.AC-105.AC-106",
        ),
        ("test", "TEST-BROKER-FOUNDATION-001"),
        ("accounting_test", "TEST-BROKER-ACCOUNTING-001"),
        ("parent_completion", "NOT_CLAIMED"),
    ] {
        if value(key)? != expected {
            return Err(format!("invalid broker foundation {key}"));
        }
    }
    // Parsing already validates this dependency's complete evidence, not just its label.
    for (key, expected) in [("status", "DONE"), ("authority", "NONE")] {
        if record
            .get(&format!("reviewed_native_foundation.{key}"))
            .map(String::as_str)
            != Some(expected)
        {
            return Err("broker foundation requires completed reviewed foundation".into());
        }
    }
    let done = match value("status")? {
        "IN_PROGRESS" => false,
        "DONE" => true,
        _ => return Err("invalid broker lifecycle".into()),
    };
    if value("authority")?
        != if done {
            "NONE"
        } else {
            "BROKER_FOUNDATION_ONLY"
        }
    {
        return Err("broker authority must match lifecycle".into());
    }
    match value("local_evidence")? {
        "LOCAL_PASS" => {}
        "PENDING" if !done => {}
        _ => return Err("broker local evidence missing".into()),
    }
    for key in ["pr_head", "main_head"] {
        let digest = value(key)?;
        if digest == "PENDING" && !done {
            continue;
        }
        if digest.len() != 40
            || !digest
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err("broker needs exact evidence commit".into());
        }
    }
    for key in ["pr_run", "main_run"] {
        let run = value(key)?;
        if run == "PENDING" && !done {
            continue;
        }
        if run.starts_with('0') || run.parse::<u64>().ok().filter(|n| *n > 0).is_none() {
            return Err("broker needs positive evidence run".into());
        }
    }
    Ok(())
}

fn validate_reviewed_foundation(record: &BTreeMap<String, String>) -> Result<(), String> {
    let value = |key: &str| {
        record
            .get(&format!("reviewed_native_foundation.{key}"))
            .map(String::as_str)
            .ok_or_else(|| format!("missing reviewed foundation {key}"))
    };
    for (key, expected) in [
        ("id", "REVIEWED_NATIVE_FOUNDATION"),
        ("owner", "TASK-012"),
        ("product_authority", "NONE"),
        ("gate", "ACCEPTED"),
        ("task010", "DONE"),
        ("task011", "DONE"),
        ("features", "FUNC-006.FUNC-007"),
        (
            "requirements",
            "SEC-003.SEC-008.SEC-010.SEC-016.SEC-017.SEC-022",
        ),
        ("acceptance_contribution", "AC-104.AC-105.AC-106"),
        ("test", "TEST-REVIEWED-CONTRACT-001"),
        ("parent_completion", "NOT_CLAIMED"),
    ] {
        if value(key)? != expected {
            return Err(format!("reviewed foundation {key} must be {expected}"));
        }
    }
    let done = match value("status")? {
        "IN_PROGRESS" => false,
        "DONE" => true,
        _ => return Err("invalid reviewed foundation status".into()),
    };
    let authority = if done {
        "NONE"
    } else {
        "REVIEWED_NATIVE_FOUNDATION_ONLY"
    };
    if value("authority")? != authority {
        return Err("reviewed foundation authority does not match lifecycle".into());
    }
    match value("local_evidence")? {
        "LOCAL_PASS" => {}
        "PENDING" if !done => {}
        _ => return Err("reviewed foundation local evidence missing".into()),
    }
    for key in ["pr_head", "main_head"] {
        let digest = value(key)?;
        if digest == "PENDING" && !done {
            continue;
        }
        if digest.len() != 40
            || !digest
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err("reviewed foundation needs an exact evidence commit".into());
        }
    }
    for key in ["pr_run", "main_run"] {
        let run = value(key)?;
        if run == "PENDING" && !done {
            continue;
        }
        if run.starts_with('0') || run.parse::<u64>().ok().filter(|n| *n > 0).is_none() {
            return Err("reviewed foundation needs a positive evidence run".into());
        }
    }
    // These fields reference reviewed evidence; syntax alone cannot attest a CI run.
    Ok(())
}
