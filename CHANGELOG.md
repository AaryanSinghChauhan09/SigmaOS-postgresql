# Changelog

## [Unreleased]

### Security
- Keep passwords out of printed connection URIs.
- Write config with owner-only Unix permissions and atomic replacement.
- Reject symlink config files and tighten permissions on existing config.
- Fail clearly on malformed state instead of treating it as an empty config.

### Fixed
- Percent-encode URI fields and bracket IPv6 host literals.
- Validate host and username values at construction and load time.

### Added
- Deterministic tests for URI handling, secure persistence, config recovery, and CLI behavior.

## [0.1.0] - 2026-12-02

### Added
- Initial SigmaOS SigmaOS-postgresql component
