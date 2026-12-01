# rustix security update and license-path admission — 2026-12-01

Classification: `REPO_STALE`. PR #21 exposed two independent blockers:
the repository path allowlist predates the new license materials, and the
existing rustix 1.1.4 pin is affected by RUSTSEC-2026-0486. The user explicitly
authorized resolving both blockers and merging after validation. This is an
incident-specific maintenance patch under ADR-0016, not native qualification
or new product authority.

## Security patch

[RUSTSEC-2026-0486](https://rustsec.org/advisories/RUSTSEC-2026-0486.html)
identifies incorrect initialization of zero-length extended-attribute buffers.
[The upstream fix](https://github.com/bytecodealliance/rustix/commit/8e6aaa6713d2bb64b1fdd8c472e3a32a10a76d70)
handles empty buffers and adds separate size-query functions; 1.1.6 is the first
patched release in this series.

- Pin rustix to exactly 1.1.6 with unchanged workspace features. The lock change
  is limited to rustix's version and checksum; all dependency edges remain.
- Apply the same exact substitution to the token-forge and path-copy test
  workspaces' locks, which consume the platform crate's current dependency.
  Otherwise their locked compilation stops before the intended assertions.
  Their sources and original private-token/path-copy rejection checks remain.
- Move the existing exact rustix feature rule in deny.toml to 1.1.6 without
  changing its allowed features. No advisory ignore or security exception is added.
- Repository Rust sources do not call the affected xattr functions; no product
  API migration is needed. This does not justify retaining the affected package.
- Keep the frozen TASK-010 lock and historical delivery evidence unchanged.
  The current TASK-011 inventory accepts only the two exact later security
  substitutions: Tokio 1.53.3 and rustix 1.1.6. Version, checksum, dependency,
  source and unrelated-package changes remain rejected.
- Replace the current rustix notice directory and inventory entry with the
  checksum-verified 1.1.6 package material, retaining its original notices.

## Path admission

The naming guard admits the five explicit root license/rights files and only
the dependency manifest and defined license/notice filenames under
licenses/dependencies. It retains rejection of arbitrary code, unknown paths,
path traversal and private .yunxia state. Regression controls cover the
accepted root/nested notice layouts and denied alternatives. No directory-wide
code admission or CI skip is introduced.

## Verification

The retained naming and dependency-inventory tests, full local developer gate,
fresh shared supply check, license-snapshot/artifact verification and exact
PR/main CI are the validation obligations for this patch. Results and commit
bindings are recorded in [PR #21](https://github.com/XiaTian-X/MengXia/pull/21).
The license inventory describes source dependencies, not a product release
bill of materials or an independent legal assessment.
