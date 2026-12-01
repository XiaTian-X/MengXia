use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

pub fn validate_task_011_supply(root: &Path) -> Result<(), String> {
    let root_manifest = fs::read_to_string(root.join("Cargo.toml")).map_err(display)?;
    let host =
        fs::read_to_string(root.join("crates/mengxia-plugin-host/Cargo.toml")).map_err(display)?;
    let proto =
        fs::read_to_string(root.join("crates/mengxia-plugin-proto/Cargo.toml")).map_err(display)?;
    let testkit =
        fs::read_to_string(root.join("crates/mengxia-testkit/Cargo.toml")).map_err(display)?;

    for dependency in [
        "mengxia-plugin-host",
        "mengxia-plugin-package",
        "mengxia-plugin-proto",
    ] {
        let marker =
            format!("{dependency} = {{ path = \"crates/{dependency}\", version = \"=0.1.0\" }}");
        require_once(&root_manifest, &marker)?;
    }
    for marker in [
        "mengxia-plugin-package.workspace = true",
        "mengxia-plugin-proto.workspace = true",
        "mengxia-types.workspace = true",
        "tokio.workspace = true",
    ] {
        require_once(&host, marker)?;
    }
    for forbidden in [
        "mengxia-app",
        "mengxia-ports",
        "rusqlite",
        "serde",
        "std::process",
    ] {
        if host.contains(forbidden) {
            return Err(format!("host contains forbidden edge: {forbidden}"));
        }
    }
    for marker in [
        "mengxia-framing.workspace = true",
        "prost.workspace = true",
        "tokio.workspace = true",
        "prost-build.workspace = true",
        "prost-types.workspace = true",
        "sha2.workspace = true",
    ] {
        if !proto.contains(marker) {
            return Err(format!("proto edge missing: {marker}"));
        }
    }
    for marker in [
        "mengxia-plugin-host.workspace = true",
        "mengxia-plugin-proto.workspace = true",
        "prost.workspace = true",
        "prost-types.workspace = true",
        "tokio.workspace = true",
    ] {
        if !testkit.contains(marker) {
            return Err(format!("testkit dev edge missing: {marker}"));
        }
    }

    validate_task_011_lock_inventory(
        &fs::read_to_string(root.join("Cargo.lock")).map_err(display)?,
        &fs::read_to_string(
            root.join("crates/mengxia-testkit/tests/fixtures/task_011/Cargo.task-010.lock"),
        )
        .map_err(display)?,
    )
}

pub fn validate_task_011_lock_inventory(current: &str, historical: &str) -> Result<(), String> {
    let current = third_party_lock_blocks(current);
    let mut expected = third_party_lock_blocks(historical);
    // Preserve the immutable TASK-010 evidence and all dependency edges. Only
    // these exact incident-specific security updates are accepted; see the
    // Tokio and rustix security-update records in docs/development/.
    replace_security_release(
        &mut expected,
        "tokio",
        "1.53.1",
        "202caea871b69668250d242070849eb495be178ed697a3e98aebce5bc81a0bed",
        "1.53.3",
        "ce3335fa71841cda333a58d7615b03901380ecf09d59b3296d21f8bbac0dde4e",
    )?;
    replace_security_release(
        &mut expected,
        "rustix",
        "1.1.4",
        "b6fe4565b9518b83ef4f91bb47ce29620ca828bd32cb7e408f0062e9930ba190",
        "1.1.6",
        "e5e76742e5294153d4dde1207dbec5bdd81eef6fabdc0d2118babadabfd858aa",
    )?;
    if current != expected {
        return Err(
            "third-party inventory differs from TASK-011 plus the exact security updates"
                .to_owned(),
        );
    }
    Ok(())
}

fn replace_security_release(
    expected: &mut BTreeSet<String>,
    name: &str,
    old_version: &str,
    old_checksum: &str,
    new_version: &str,
    new_checksum: &str,
) -> Result<(), String> {
    let old = expected
        .iter()
        .find(|block| block.starts_with(&format!("name = \"{name}\"\n")))
        .ok_or_else(|| format!("historical {name} record missing"))?
        .clone();
    let version_line = format!("\nversion = \"{old_version}\"\n");
    let checksum_line = format!("\nchecksum = \"{old_checksum}\"\n");
    if old.matches(&version_line).count() != 1 || old.matches(&checksum_line).count() != 1 {
        return Err(format!("historical {name} identity changed"));
    }
    let patched = old
        .replace(&version_line, &format!("\nversion = \"{new_version}\"\n"))
        .replace(
            &checksum_line,
            &format!("\nchecksum = \"{new_checksum}\"\n"),
        );
    expected.remove(&old);
    expected.insert(patched);
    Ok(())
}

fn require_once(text: &str, marker: &str) -> Result<(), String> {
    if text.matches(marker).count() != 1 {
        return Err(format!("expected exactly one manifest edge: {marker}"));
    }
    Ok(())
}

fn third_party_lock_blocks(lock: &str) -> BTreeSet<String> {
    lock.split("[[package]]")
        .skip(1)
        .filter(|block| block.lines().any(|line| line.starts_with("source = ")))
        .map(|block| block.trim().to_owned())
        .collect()
}

fn display(error: std::io::Error) -> String {
    error.to_string()
}
