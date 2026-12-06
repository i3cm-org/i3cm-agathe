# 0001 — The link from fee class to revenue account lives in the customizing module

- Status: accepted
- Date: 2026-11-27

## Context

Membership fees are booked to revenue accounts. The members module knows fee classes, the accounting
module knows accounts; neither should depend on the other, because many tenants use one without the
other.

## Decision

1. `agathe` declares a part `FeeClassPosting` on `members:FeeClass` with a reference to an
   `accounting:Account`.
2. The part is imprinted on every fee class (`@imprintsOn`), so existing fee classes carry it from
   the activation on.
3. The revenue account is optional, because none is set at activation.

## Alternatives considered

- **A revenue account on the fee class in `members`:** `members` would require `accounting`.
- **A mapping object of its own:** one more object per fee class, and nothing ensures every fee
  class has one.

## Consequences

- `members` and `accounting` stay unchanged and independent.
- Fee classes without a revenue account are visible in a view of their own; a fee run stops on them.
