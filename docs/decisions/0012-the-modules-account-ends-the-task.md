# 0012 — The module's account ends the task of a booked fee run

- Status: accepted
- Date: 2026-12-20
- Amends: point 3 of [0011](0011-the-task-is-a-part-of-the-fee-run.md)

## Context

In 0.5.0 `run` booked a fee run and detached its task in one order, both in the caller's identity;
the treasurer had `delete` on `tasks:Task` and on `tasks:Deadline` for it. `tasks` plans
(0.7.0-alpha.12) to reserve attaching and detaching the task part of an object that carries another
module's type: to that module's carrier, and to whoever may write the whole object. A module's
process should not depend on how wide that rule ends up, nor on what the caller happens to read of
the task.

The kernel lets an operation act as one of its module's carriers (`impersonates`,
`impersonate(...)`). The handle it gives writes in the same open order as the caller's: a failed
call aborts the whole order, also what the other handle wrote.

## Decision

1. `run` declares `impersonates: ["system"]`. It books in the caller's identity, with
   `expectVersions` on the run, then reads the run as `agathe:system` and, through that account,
   ends the task's links, detaches a deadline and detaches the task, in the same order.
2. `agathe:system` gets `delete` on `tasks:Task` and `read` and `delete` on `tasks:Deadline` in the
   room `agathe`; it already reads fee runs and reads, creates and writes `tasks:Task` there.
3. `agathe:treasurer` keeps `read` and `write` on `tasks:Task` to work on the task, and loses
   `delete` on it and its right on `tasks:Deadline`.
4. A new operation `cancel` (also `impersonates: ["system"]`) deletes a planned fee run: it ends the
   task as the module's account, exactly as `run` does, then deletes the run in the caller's
   identity, in the same order. It refuses booked runs. `agathe:system` gets no `delete` on
   `agathe:FeeRun`; the caller needs it.

## Alternatives considered

- **Keep detaching in the caller's identity:** passes the rule `tasks` keeps only while the caller
  may write the whole run, and depends on the caller reading the task and the deadline.
- **Let the treasurer keep `delete`:** not needed for booking once the module's account detaches.

## Consequences

- The booking and the end of the task are all or nothing; the module's account reads the run
  itself, so a caller who cannot read the task still books and the task still ends.
- Works with `tasks` 0.7.0-alpha.7 and later; the module's account passes the planned rule either
  way.
- The treasurer can no longer detach the task without booking. Deleting a planned fee run that
  carries its task goes through `cancel`; a plain delete of such a run needs `delete` on every type
  it carries.
- `typecat` does not warn: the operation grants nothing as the carrier.
