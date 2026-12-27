# Security Policy — SigmaOS-cli-router

## Reporting

Report suspected vulnerabilities privately to the repository maintainers via
GitHub Security Advisories on `AaryanSinghChauhan09/SigmaOS-cli-router`.
Do not open public issues for unpatched security bugs.

## Scope

This component records session and command audit events. Log injection,
audit-trail tampering, and privilege exposure of session records are in scope.

## Practices

- No hardcoded secrets; credentials via env vars or the SigmaOS secret manager.
- Secure defaults: append-only or hash-chained journal where feasible, least-privilege log files (0600/0640), atomic writes.
- `#![forbid(unsafe_code)]` enforced at crate root.
