# Security

## Current status

Warden is experimental and must not be used as a security boundary. The public
interfaces describe containment, authentication, durable audit, and payment
controls that are not yet backed by production implementations.

Unavailable security-sensitive operations return `Error::NotImplemented`.
Callers must propagate that error. They must never retry by dropping policy,
sandbox, egress, identity, or ledger requirements.

## Supported claims

The repository currently claims only the behavior covered by tests:

- fail-closed policy precedence
- chokepoint call ordering and short-circuiting
- redacted debug output
- bounded ACP id/barrier behavior
- pure identity, ledger-hash, and in-memory spend invariants

It does not claim OS, network, authentication, persistence, or payment-rail
security.

## Reporting

Report suspected vulnerabilities privately to the repository owner through
GitHub's security reporting channel when available. Do not include live secrets,
tokens, customer prompts, or exploit data in a public issue.
