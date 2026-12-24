# 0002 — A fee run books drafts, in one order, in the caller's identity

- Status: accepted
- Date: 2026-11-27
- Note (2026-12-20): since 0.5.1 `run` still books in the caller's identity but ends the run's task
  as the module's account ([0012](0012-the-modules-account-ends-the-task.md)).
- Note (2026-12-24): since 0.6.0 a run can be booked in several calls within one explicit transaction
  ([0014](0014-large-runs-in-an-explicit-transaction.md)); it is still booked completely or not at all.

## Context

A fee run turns the memberships of a year into journal entries. A run that stops half way would
leave some members billed and others not; entries booked with more rights than the treasurer has
would bypass the rules of accounting.

## Decision

1. The run reads all memberships active in the year first and writes everything in one order: the
   entries, their lines, their links, and the run's status. It is booked completely or not at all,
   and only once.
2. The entries are drafts; the treasurer finalizes them with accounting's own operation, and
   accounting's checks apply.
3. The run acts in the caller's identity; the module needs no account of its own for it.

## Alternatives considered

- **Finalized entries straight away:** no chance to check them before they are fixed.
- **Booking as the module's account:** the run could do more than the treasurer may.

## Consequences

- A missing revenue account or fiscal year stops the whole run with an error that names it.
- Very large associations are limited by the size of one order.
