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
  ends its links (`assignees`, `escalateTo`, `editor`, `concerns`) and detaches it: the task ends
  with the booking. The kernel refuses to detach a type whose references are still linked, hence
  the links first. Detaching needs `delete` on `tasks:Task` in the room `agathe`, which
  `agathe:treasurer` gives.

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
- A run that already carries `tasks:Task` gets nothing, whatever the task's status: marking the
  task done does not book the run, and the reminder does not open it again. The task ends when the
  run is booked (`run` detaches it); a fee run that is not to be booked is deleted.

One run of the schedule attaches the task to at most 100 fee runs, looking at up to 10,000 due fee
runs (those that carry a task included); the rest follows the next day.

It also cancels the separate reminder tasks of versions before 0.5.0 that are still open: tasks with
`origin` `agathe:remind` and a status other than `done` and `cancelled`, not frozen, at most 100 per
run (`status` becomes `cancelled`; `tasks` sets `doneAt`). Their links stay as they were.

Everything is written in one order. The answer is `{ "reminded": [...], "cancelled": [...] }`: the
IDs of the fee runs that got a task and of the old tasks cancelled.

## Errors

Errors of the module carry `error_id`, `description`, `hint`, `params` and an HTTP
`status`. An operation name the component does not know answers
`agathe.unknown_operation` (404).

## Planned

Once the kernel knows display kinds (`@displayKind`, `@displays`), `agathe:FeeRun` declares that it
displays `tasks:Task` with the action `run`, so that a fee run in the lists of tasks is booked from
its row. Kernel 0.12.8 does not know these declarations.

The cancelling of old reminder tasks is to go once no tenant can hold one any more.
