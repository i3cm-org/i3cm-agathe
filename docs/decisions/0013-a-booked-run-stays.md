# 0013 — A booked fee run stays

- Status: accepted
- Date: 2026-12-24

## Context

`cancel` refuses a booked fee run, but a plain delete did not, and the treasurer may write the status
of a run. A run set back to `planned` could be booked a second time, and a deleted one left its journal
entries without the record of where they came from.

## Decision

1. A `before` hook refuses to delete a booked fee run and to change its status.
2. It reads the run as the module's account, so it does not depend on what the caller reads.

## Alternatives considered

- **Freezing the run when it is booked:** the run would show its entries as they were at the booking,
  as drafts, also after they are finalized.
- **One run per year:** a second run for the same year can be wanted, for example for members who
  joined late.

## Consequences

- The same run is never booked twice. Two runs for the same year remain possible; the treasurer
  watches that.
- A run set to `booked` by hand stays booked; plan a new one.
- Limit: the hook looks at the status written under `agathe:FeeRun`. A module that declares a subtype
  of it could write the status under its own type past the hook; no such type is known.
