# SigmaOS-postgresql Status and Development Rules

> Last inspected: 2026-12-10. The current code change passed formatting,
> clippy, build, unit, and CLI integration checks on Linux.

## Current status

- **Component:** `SigmaOS-postgresql`
- **Purpose:** Connection-profile storage and password-free connection URI
  generation. It does not establish database connections.
- **Declared maturity:** `Implemented` in `COMPONENT.toml`.
- **License:** GPL-3.0-or-later.
- **Language/build:** Rust; Cargo.
- **Tests:** 14 library tests, 10 CLI state tests, and 2 CLI integration tests.
- **CI:** Rust formatting, clippy, build, and test workflow.
- **Branch:** `main`; the tested security and persistence changes are merged.
- **Origin:** `https://github.com/AaryanSinghChauhan09/SigmaOS-postgresql.git`.

## Connections

- **Provides:** `postgresql_connection_config`, `postgresql_dsn_builder`.
- **Dependencies:** None declared.
- **Direct dependents:** None currently declare these interfaces.
- **Interconnect helper:** `tools-sigmaos.sh`.
- **Wiki staging:** `wiki/Home.md`, `wiki/postgresql_Wiki.md`.

## Agent and contributor rules

- Read `.agents/skills/sigmaos-postgresql-maintenance/SKILL.md` before
  modifying connection validation, URI rendering, persistence, CLI behavior,
  or tests.
- Keep passwords out of persisted config and output. External clients read
  `PGPASSWORD` from their own process environment.
- Preserve atomic replacement, private Unix permissions, fail-fast config
  errors, and password-free URI output.
- Keep contracts and status truthful; this component configures connections
  but does not connect to a server.
- Use Arrange-Act-Assert tests for success and invalid-input paths. Run the
  formatting, clippy, build, and test gates before merging.
- Use only `main` for routine work; feature branches are temporary and merge
  after checks pass. Never commit secrets.

## Development plan

1. Keep URI and persistence behavior covered by deterministic tests.
2. Add a client adapter only after its owner and contract are recorded in the
   central registry.

## Change log

- 2026-12-10: Removed passwords from generated URIs, encoded URI values,
  validated hosts, added private atomic config persistence, explicit corrupt
  state handling, CLI recovery, and a repo-scoped maintenance skill.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** Integrate configuration with a SigmaOS-owned database client
- **Test evidence:** cargo fmt --all -- --check; cargo clippy --all-targets --all-features -- -D warnings; cargo build; cargo test
- Declared next milestone: Integrate configuration with a SigmaOS-owned database client
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
