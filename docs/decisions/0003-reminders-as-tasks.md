# 0003 — Reminders are tasks, created by a daily schedule

- Status: superseded by [0011](0011-the-task-is-a-part-of-the-fee-run.md)
- Date: 2026-11-28

## Context

A planned fee run should not be forgotten. The tenant already has a tasks module where people see
what they have to do.

## Decision

1. A daily schedule, running as the module's own account, creates one task for each planned fee run
   whose reminder date has come.
2. The task concerns the fee run, is due on its posting date and is assigned to whoever created the
   run.
3. A run that already has such a task gets no second one; one run of the schedule creates a bounded
   number of tasks, the rest follows the next day.

## Alternatives considered

- **A notification of its own:** a second place to look for work.
- **Assigning the task to a treasurer group:** would need a setting per tenant naming the group.

## Consequences

- The module needs an account of its own with the rights of a task worker, and nothing more.
