# Security Policy

## Supported Versions

| Version | Supported |
|---------|-----------|
| 1.x     | Yes       |
| < 1.0   | No        |

## Reporting a Vulnerability

If you discover a security vulnerability, please report it privately — **do not** open a public GitHub issue:

1. **GitHub Security Advisories (preferred):** [Report a vulnerability privately](https://github.com/mcp-tool-shop-org/saints-mile/security/advisories/new)
2. **Email:** `64996768+mcp-tool-shop@users.noreply.github.com`
3. Include affected version, steps to reproduce, and an impact assessment.

### Response SLA

| Milestone | Target |
|-----------|--------|
| Acknowledge report | Within 48 hours |
| Triage and severity assessment | Within 72 hours |
| Release fix for confirmed vulnerabilities | Within 7 days (critical/high) or 30 days (moderate/low) |

## Threat Model

Saint's Mile is a single-player terminal game with no network access. Primary risks:

- **Save & settings file parsing:** RON deserialization of user-editable save and settings files (`SaveEnvelope`, `GameSettings`) and strict save-slot identifier validation. Mitigated by typed `serde` + `ron` deserialization, version checking, non-finite float clamping, path-traversal guards, `cargo-fuzz` coverage (`fuzz/`), and zero `unsafe` blocks.
- **Terminal escape sequences:** Managed by `crossterm` and `ratatui` libraries with established security track records.
- **No telemetry, no network, no secrets** — the game runs entirely offline.

See the [Threat Model section in README.md](README.md#threat-model) for full details.
