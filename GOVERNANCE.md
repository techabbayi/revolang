# REVOLANG Governance

## Maintainer & Organization
- **Lead Maintainer & Author:** [techabbayi](https://github.com/techabbayi)
- **Organization:** Sr Digital Telugu — Telugu Developer Community
- **On behalf of:** [AI Lab School India](https://github.com/AI-LAB-SCHOOL-INDIA)
- **Copyright:** © 2026 techabbayi | Sr Digital Telugu — Telugu Developer Community (on behalf of [AI Lab School India](https://github.com/AI-LAB-SCHOOL-INDIA))

## Decision Process
1. Bug fixes and documentation improvements may be submitted directly via Pull Request.
2. Language syntax, type-system, or runtime-semantic changes require an Architecture Decision Record (ADR) under `docs/adr/` and alignment with [STABILITY-POLICY.md](docs/spec/STABILITY-POLICY.md).
3. All merged PRs must pass CI formatting, Clippy (`-D warnings`), workspace tests, and conformance checks across engines.

## Releases
Releases follow Semantic Versioning 2.0 (`v0.x` during pre-1.0 development, `v1.0+` after stability criteria are met) and are built automatically via `.github/workflows/release.yml` when pushing a `v*` tag.
