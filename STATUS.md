# SigmaOS-mv — Current Working & Connection Status

## Component

- **Name:** SigmaOS-mv
- **Description:** mv(1)-compatible file move/rename
- **Manifest:** `COMPONENT.toml`
- **Agent rules:** `AGENTS.md`

## Working status

- Implementation: Rust crate (`src/lib.rs` + `src/main.rs`), real working code — no stubs.
- Verification gates: `cargo build`, `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check`.
- Tests: AAA-pattern integration tests under `tests/`; where the component mirrors a standard Unix tool, output is verified byte-identical against the reference implementation.

## Contract

- Provides:  `mv`
- Depends on:  
- Interconnect hook: `tools-sigmaos.sh`

## Connection status

- Part of the SigmaOS multi-repository component ecosystem; single `main` branch per repository.
- Cross-component wiring is declared in `COMPONENT.toml` ([contract] provides/depends_on) and exercised through `tools-sigmaos.sh`.
- Gaps and next milestones are tracked in `COMPONENT.toml` ([maturity]) and the project wiki.

## AI agent rules for future development

See `AGENTS.md` — it is the authoritative rule set (build/test gates, no-unsafe, AAA tests,
GPL-3.0-or-later, SigmaOS identity, no upstream references, fail-fast, secure defaults).

## Debian-Track Readiness (Debian/Mint-style stability)

`sigmaos-mv` moves/renames files used by Debian-track packaging flows:

- [ ] Signed `.deb` publish into `trixie-sigmaos` via `SigmaOS-pkgs-deb/scripts/publish-deb.sh` (maintainer GPG key `SIGMAOS_DEB_SIGN_KEY` from CI secrets).
- [ ] Repo served over HTTPS at `SIGMAOS_DEB_REPO_URL`; referenced when building the Debian live image.
- [ ] Installed-system verification on clean trixie: `apt install sigmaos-mv`; `piuparts` install/upgrade and `autopkgtest` smoke green in CI.
- [ ] mv behavior byte-identical to Debian `coreutils` mv on trixie (-i/-f/-n/-v, --backup, exit codes).

## Maintenance & R&D (Debian-like stability)

- Track Debian `coreutils` stable releases and backport safe move semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every mv flag vs. Debian reference behavior, with exit-code fidelity notes.
- Regression watch: run mv tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: reproducible move output for deterministic package-relocation fixtures.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Test evidence:** cargo test
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
