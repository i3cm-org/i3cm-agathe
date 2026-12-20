# 0011 — The task is a part of the fee run, for the treasurer's role

- Status: accepted
- Date: 2026-12-20
- Supersedes: [0003](0003-reminders-as-tasks.md)

## Context

Up to version 0.4, the daily schedule created a task object of its own for each due fee run, linked
it to the run (`concerns`) and assigned it to whoever created the run. That made two states of one
process: the fee run says whether it is booked, the task whether someone ticked it off, and nothing
kept them in step. A booked run kept its open task, and the task went to one person, not to whoever
does the treasurer's work at the time.

Since 0.7.0-alpha.1, `tasks` lets a module attach `tasks:Task` to the object of its own process,
with a responsible role, the name of one of the module's profiles. Since 0.7.0-alpha.7 the module's
own account may write that role, and only it.

## Decision

1. The schedule `remind` attaches the part type `tasks:Task` to each planned fee run whose reminder
   date has come and that carries none yet: `subject` "Fee run <year> is due for booking", `status`
   `open`, `role` `agathe:treasurer`, `dueDate` the posting date. No assignees, no `concerns`, no
   `recurrence`, no parent.
2. Booking the run (`run`) ends the task's links and detaches it in the same order as the booking.
   The task ends only by detaching; the module never sets it `done`. A run that carries a task gets
   no second one, whatever its status.
3. Only the module's own account writes the role. `agathe:treasurer` reads, writes and deletes
   (detaches) `tasks:Task` in the room `agathe`; `agathe:system` reads, creates and writes it there
   and no longer includes `tasks:worker`.
4. The separate reminder tasks of earlier versions that are still open are cancelled by `remind`,
   bounded per run, not by an upgrade hook.
5. `agathe:FeeRun` is to declare `@displays(tasks:Task)` with the action `run` once the kernel knows
   display kinds; kernel 0.12.8 does not.

## Alternatives considered

- **Keep separate tasks and close them on booking:** two objects for one state, and `run` would
  need rights on tasks it did not create.
- **Assign the task to the run's creator as well:** the role already says who is responsible; the
  holders of the profile find the task through it. Assignees would go stale when the treasurer
  changes.
- **An upgrade hook that cancels the old tasks and attaches the new ones:** it would run once, with
  no bound but the number of old tasks, and a failure there could hold up the upgrade of a tenant.
  The daily schedule does the same bounded and repeats until nothing is left.
- **Delete the old tasks:** cancelling keeps them in the history and needs only `write`.
- **Detach the task as the module's account (an operation that impersonates):** `run` books in the
  caller's identity; giving the treasurer `delete` on `tasks:Task` in the room `agathe` is narrower
  than letting a booking act as the module.

## Consequences

- The module needs `tasks` 0.7.0-alpha.7 or later. Kernel 0.12.8 does not check versions of
  required modules, so the requirement is documented.
- A holder of `agathe:treasurer` may detach the task without booking, or mark it done; the run then
  stays planned without a reminder. Deleting a fee run that is not to be booked removes its task
  with it.
- If someone links an account the treasurer cannot read as an assignee of the task, `run` still ends
  that link: unlinking a lookup end needs no right on its other end.
- The cancelling of old reminder tasks stays in `remind` until no tenant can hold one; it costs one
  query a day.
