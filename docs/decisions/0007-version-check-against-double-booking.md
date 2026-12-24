# 0007 — Double booking is prevented by a version check, not a lock

- Status: accepted
- Date: 2026-11-28
- Note (2026-12-24): since 0.6.0 `run` also holds the fee run before it reads it
  ([0014](0014-large-runs-in-an-explicit-transaction.md), point 6).

## Context

Two people could press "Book fee run" at the same time.

## Decision

1. The run reads the fee run, books everything in one order and sets its status to `booked` with
   the version it read. If the fee run changed in between, the order fails and nothing is booked.
2. A run that is not `planned` is refused.

## Alternatives considered

- **A lock with a lease on the fee run:** an extra step and a lease to release, for a case the
  version check already covers.

## Consequences

- The second caller gets a conflict or `agathe.already_booked`, never a second set of entries.
