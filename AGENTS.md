# AGENTS.md — SigmaOS-postgresql

## Component Purpose

PostgreSQL connection configuration manager and password-free URI builder.
This component stores connection settings but does not establish database
connections.

## Build & Test

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

## Rules

- Single `main` branch; feature branches are for tested changes and merge back
  after all checks pass.
- No unsafe code, hardcoded credentials, or secrets in logs and output.
- Keep passwords out of config files and generated URIs; clients read
  `PGPASSWORD` from their process environment.
- Persist config with owner-only permissions and atomic replacement.
- Reject symlink config files and tighten permissions on existing state.
- Treat malformed state and invalid connection fields as errors; do not silently
  replace them with defaults.
- Keep `COMPONENT.toml`, registry metadata, README, status, changelog, CI, and
  Wiki staging consistent.
- Read `.agents/skills/sigmaos-postgresql-maintenance/SKILL.md` before changing
  connection validation, URI rendering, config persistence, CLI behavior, or
  tests.

## Repository Skill

- Read `.agents/skills/sigmaos-postgresql-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-cli-coreutils-maintenance/SKILL.md` (domain-specific rules).
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.
