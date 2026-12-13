# JSON security fixes and withdrawn Cargo releases — 2026-12-13

Classification: `REPO_STALE`. The [PR #23 supply check](https://github.com/XiaTian-X/MengXia/actions/runs/49077347482/job/150964317841)
rejected the existing main lock. The maintainer authorized a separate repair
commit in PR #23 under SEC-020 and ADR-0016.

The locked serde_json 1.0.150 is affected by
[missing RawValue validation](https://rustsec.org/advisories/RUSTSEC-2026-0649.html),
[a nesting limit bypass](https://rustsec.org/advisories/RUSTSEC-2026-0650.html)
and [invalid error text for boolean map keys](https://rustsec.org/advisories/RUSTSEC-2026-0659.html).
Version 1.0.157 covers all three advisories. The registry also withdrew
serde, serde_core and serde_derive 1.0.229 and pin-project-lite 0.2.17.

## Scope and checks

- Pin serde to 1.0.230 and serde_json to 1.0.157. Move the existing
  exact feature rules to those releases and serde_derive 1.0.230.
  Keep the ban on yanked packages and all advisory checks in effect.
- Lock serde_core and serde_derive to 1.0.230 and pin-project-lite to
  0.2.19. The root lock changes only five versions and checksums. The
  marker-mismatch fixture needs the same three transitive replacements
  for locked offline builds with a fresh cache.
- Keep the TASK-010 lock fixture unchanged. The TASK-011 inventory accepts
  only the five exact replacements above in addition to the previously
  reviewed Tokio and rustix updates. Regression checks reject individual
  rollbacks and altered historical versions.
- All five replacement crates retain their upstream license expressions.
  Their ten license files match the previous texts byte for byte. Record
  the current paths and archive hashes in the dependency manifest.

The [PR #23 checks](https://github.com/XiaTian-X/MengXia/pull/23/checks)
cover the updated source, supply policy and dependency review. The local
developer gate and the source archive check complement those results.
