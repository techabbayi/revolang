# REVOLANG Package Registry REST API Specification (v1)

**Status:** Draft specification for the public package registry (`revo.lock` + `revo install` / `revo publish`).

## Base URL

```text
https://registry.revolang.dev/api/v1
```

## Endpoints

| Method | Path | Auth | Description |
|---|---|---|---|
| `GET` | `/packages?q=<query>&page=<n>` | Public | Search packages by name or keyword |
| `GET` | `/packages/{name}` | Public | Package metadata, owners, and available versions |
| `GET` | `/packages/{name}/{version}` | Public | Exact version metadata, dependencies, `sha256`, and optional signature |
| `GET` | `/packages/{name}/{version}/download` | Public | Download immutable `.tar.gz` package tarball |
| `PUT` | `/packages/{name}/{version}/publish` | Bearer token | Publish a signed package tarball (immutable; rejects overwrites) |
| `POST` | `/packages/{name}/{version}/yank` | Bearer token | Mark a version yanked (still downloadable for existing lockfiles) |

## Integrity & Supply-Chain Guarantees

1. Every published tarball MUST include a valid `revo.toml` manifest matching `{name}` and `{version}`.
2. Server computes and stores the authoritative lowercase hex **SHA-256** digest.
3. Optional **Ed25519 / Sigstore** signature stored alongside metadata and verified by `revo install`.
4. Published versions are **immutable** — overwriting an existing version returns `409 Conflict`.
5. All API tokens are scoped (`publish:pkg`, `yank:pkg`) and read strictly from environment variables (`REVO_REGISTRY_TOKEN`).

## Local Verification Today

Projects using `revo.lock` can verify local package integrity offline today:

```bash
revo verify-lock revo.lock
```
