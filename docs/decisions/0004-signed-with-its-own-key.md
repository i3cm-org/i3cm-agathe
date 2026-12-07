# 0004 — The module is signed with a key of its own

- Status: accepted
- Date: 2026-11-27

## Context

Instances install only signed module packages from keys the operator trusts. A customizing module is
written by or for one tenant, not by the publisher of the standard modules.

## Decision

1. `agathe` is signed with a key of its own, not with the key of the i3cm-org modules.
2. The private key belongs in no repository; the public key is to be published with the module.
3. An operator who wants the module adds that public key to the instance's trusted keys.

## Alternatives considered

- **Signing with the organisation's key:** would hide that anyone can build and sign a module, and
  would make the organisation vouch for a tenant's module.

## Consequences

- Shows the path every third-party module takes.
- Until the key is set up, packages are unsigned and install only on development instances.
- Open question: how the signature is distributed on kernel 0.12 (package signature, a signed list
  kept by the module's author, or both).

Note (2026-12-07): decided for kernel 0.12: both. The package signature stays, and the module's
author keeps a signed list in addition.
