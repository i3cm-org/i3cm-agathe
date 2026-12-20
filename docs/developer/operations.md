# Operations and schedules

The operation and the schedule are code in `ops/` (a WebAssembly component); they are declared
in `i3cm/module.ts`. The operation runs with the caller's rights.

## Fee run

`POST /v1/modules/agathe/ops/run` with `{ "id": "<fee run>", "desk"?: "<desk>" }`, or the button
"Book fee run" on a fee run, books a planned fee run in one order, at an accounting desk:

- The drafts are created in the room of an accounting desk (`accounting:Desk`, its end `room`), in
  the caller's identity. With `desk`, that desk; without it, the one desk the caller can read.
  The caller needs the clerk's rights: `accounting:clerk` (assigned without a room, normally through
  `agathe:treasurer`) and the desk's profile, which accounting assigns to the desk's clerk.

- It takes the memberships active in the run's year: entry on or before 31 December,
  and no exit or an exit on or after 1 January of that year.
- For each of them it creates one journal entry with status `draft` and two lines over
  the annual fee of the membership's fee class: debit on the run's receivables account,
  credit on the revenue account of the fee class.
- The entry gets the run's posting date as document date and posting date, the document
  number `FEE-<year>-<member number>` and the text
  `<bookingText> <year> <member number>`, with `Membership fee` in place of an empty
  booking text. If the member cannot be read or is not a `members:Member`, the ID of the
  membership stands in place of the member number. The entry is linked to the fiscal year of
  that year and to the run (`entries`), and created in the room of the desk.
- The entry is due on the run's posting date (`dueDate`), and its service period is the
  run's year: `serviceStart` 1 January, `serviceEnd` 31 December.
- If the member's person object carries `accounting:Debtor` (billing data), the entry
  is linked to it as its `debtor`. Entries of members without it get no debtor.
- Memberships whose fee class has an annual fee of zero are skipped and counted in `skipped`.
  Memberships without a fee class are left out without being counted.
- The run's status becomes `booked`, also when no membership was active in the year. A run is
  booked once.
- If the run carries a task (`tasks:Task`, attached by the [reminder](#reminder)), the same order
  ends its links and detaches it: the task ends with the booking. The kernel refuses to detach a
  type while a reference that needs it is still linked, so the order first ends every link at the
  ends `assignees`, `escalateTo`, `editor`, `concerns`, `series`, `current`, `occurrences` and
  `currentOf`, also links the module never makes; `tasks` refuses `parent` and `subtasks` for a
  task with a role. A deadline (`tasks:Deadline`, a facet that requires the task) is detached
  first. Detaching needs `delete` on both types in the room `agathe`, which `agathe:treasurer`
  gives. Ending the links needs `write` on the task part only. The exception is the ends
  `occurrences` and `currentOf`: there the links belong to the other tasks. If someone made the
  run's task the template or the current occurrence of a series, and the caller may not write
  those tasks, the kernel refuses the booking.
- `run` learns whether the run carries a task from the object as the caller reads it: the kernel
  lists only the parts the caller may read. A caller who cannot read `tasks:Task` books the run and
  leaves the task attached; it then has to be detached by hand. A caller who reads `tasks:Task` but
  not `tasks:Deadline` cannot book a run whose task carries a deadline: the kernel refuses to detach
  the task while the deadline needs it. `agathe:treasurer` reads both types.

The answer is `{ "id", "booked", "skipped", "withoutDebtor", "entries" }`: the number
of entries booked, the number of memberships skipped for a zero fee, the number of
entries booked without a debtor link, and the IDs of the entries.

Nothing is written before all memberships are read, and everything is written in one
order. The kernel carries out an order all or nothing, so a run is booked completely or not at
all; an order is bound by the kernel's limits (see *Limits* in the kernel's API documentation). The order also fails if the run was
changed after the operation read it.

| Error | Status | When |
|---|---|---|
| `agathe.missing_id` | 400 | no `id` given |
| `agathe.not_a_fee_run` | 404 | the object is not a fee run |
| `agathe.no_desk` | 422 | no `desk` given and the caller reads no accounting desk; the head of accounting creates one |
| `agathe.desk_ambiguous` | 422 | no `desk` given and the caller reads several desks; `params.desks` names them (`id`, `name`, at most 10) |
| `agathe.not_a_desk` | 404 | `desk` is not an accounting desk the caller can read |
| `agathe.desk_without_room` | 409 | the desk has no room the caller can see |
| `agathe.already_booked` | 409 | the run is not `planned` |
| `agathe.no_fiscal_year` | 422 | accounting has no fiscal year for the run's year |
| `agathe.no_revenue_account` | 422 | the fee class of a membership active in the run's year has no revenue account, also when its fee is zero; `params` name the fee class. A fee class no such membership uses does not stop the run. The view "Fee classes without revenue account" lists all fee classes without one. |
| `agathe.internal` | 500 | data the run relies on is missing, e.g. a fee run without posting date or receivables account |

Errors of the kernel and of `accounting` from the order itself (for example a missing right) are
passed on as they are.

The entries are ordinary drafts of `accounting`, and its rules apply to them (see the
accounting module's documentation): a closed
fiscal year refuses the run with `accounting.year_closed`, and the drafts are finalized
with its operation `finalize`. When a fee entry is finalized and the receivables account
is marked for open items (`openItems`), `accounting` creates the open item of the fee,
due on the entry's `dueDate` and with its debtor. Its operation `invoiceData` then
answers the data of an invoice for the fee; it needs the debtor, an issuer, and a VAT
category on the revenue account. Which VAT category applies to membership fees is the
tenant's decision. A fee entry has no VAT line: receivable and revenue are the same
amount. `invoiceData` adds the VAT of the category and rate to the revenue and compares
the sum with the receivable, so with a revenue account of category `S` it answers
`accounting.invoice_mismatch` for a fee entry.

## Reminder

The schedule `remind` runs daily (`FREQ=DAILY`) as the module's account. It looks at the fee runs
that are `planned`, whose `reminderDate` is today or earlier and that are not frozen
(`status = 'planned' and reminderDate <= today() and _frozen = false`), and attaches the part type
`tasks:Task` to each that does not carry it yet:

```json
{"op": "attach", "id": "<fee run>", "type": "tasks:Task",
 "values": {"subject": "Fee run 2026 is due for booking", "status": "open",
            "role": "agathe:treasurer", "dueDate": "2026-02-01"}}
```

- `subject` names the run's year; `dueDate` is the run's posting date (left out if the run has
  none).
- `role` is the responsible role, the treasurer's profile. The module names no assignees, links
  nothing to `concerns` and sets no `recurrence` and no parent: the task is the fee run itself.
  Whoever holds `agathe:treasurer` reads and works on it.
- Only the module's own account writes the role: on an object that carries a type of `agathe`,
  `tasks` (0.7.0-alpha.7 or later) refuses a role written by anyone else (`tasks.role_reserved`).
- A run that already carries `tasks:Task` gets nothing, whatever the task's status. From `tasks`
  0.7.0-alpha.8 on, a task with a role cannot be set `done` or `cancelled`
  (`tasks.status_reserved`): it ends only when the run is booked (`run` detaches it). With
  0.7.0-alpha.7 a holder of the task's rights can still close it; that does not book the run, and
  the reminder does not open it again. A fee run that is not to be booked is deleted, and its task
  with it.

One run of the schedule attaches the task to at most 100 fee runs, looking at up to 10,000 due fee
runs (those that carry a task included); the rest follows the next day. The order expects the
versions of the runs it read (`expectVersions`): if a run changed meanwhile, the whole order fails
with `version.changed`, nothing is attached, and the next day's run tries again.

### Old reminder tasks

Versions before 0.5.0 created separate reminder tasks. `remind` cancels those that are still open:
tasks with `origin` `agathe:remind` and a status other than `done` and `cancelled`, not frozen, at
most 100 per run (`status` becomes `cancelled`; `tasks` sets `doneAt`). Their links stay as they
were.

- It does so only in a run that attaches no task, in an order of its own after the query. The
  kernel has no savepoints: a call that fails aborts the whole order, also what earlier calls of
  the run wrote. Kept apart this way, an old task that cannot be cancelled never holds up a new
  reminder.
- It asks first (`may`, `write@tasks:Task`) and leaves out the tasks it may not write; they are
  named in `skipped` and do not count towards the 100; it looks at up to 1,000 open old tasks per
  run.

The answer is `{ "reminded": [...], "legacyDeferred": true, "cancelled": [] }` in a run that
attached tasks, else `{ "reminded": [], "cancelled": [...], "skipped": [...] }`: the IDs of the fee
runs that got a task, of the old tasks cancelled and of those left out.

## Errors

Errors of the module carry `error_id`, `description`, `hint`, `params` and an HTTP
`status`. An operation name the component does not know answers
`agathe.unknown_operation` (404).

## Planned

Once the kernel knows display kinds (`@displayKind`, `@displays`), `agathe:FeeRun` declares that it
displays `tasks:Task` with the action `run`, so that a fee run in the lists of tasks is booked from
its row. Kernel 0.12.8 does not know these declarations.

The cancelling of old reminder tasks is to go once no tenant can hold one any more, and with it the
`write` of `agathe:system` on `tasks:Task`.
