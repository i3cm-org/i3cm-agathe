# 0006 — The fee run bills the full annual fee

- Status: accepted
- Date: 2026-11-28

## Context

Members join and leave during the year. Billing parts of a year needs rules (by month, by day,
rounding) that differ between associations.

## Decision

1. Every membership active in the run's year is billed the full annual fee of its fee class.
2. Fee classes with an annual fee of zero are skipped.
3. A fee class without revenue account, or a missing fiscal year, stops the whole run.

## Alternatives considered

- **Pro rata fees:** rules differ per association; left to a later version or to the tenant.

## Consequences

- Corrections for partial years are made by hand, as credit entries in accounting.
