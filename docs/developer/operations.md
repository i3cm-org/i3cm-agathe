# Operations and schedules

The operations and the schedule are code in `ops/` (a WebAssembly component); they are declared in
`i3cm/module.ts`. The operation `run` books with the caller's rights and ends the run's task as the
module's account (`cancel` likewise deletes the run with the caller's rights); the schedule runs as
the module's account.

## Fee run

`POST /v1/modules/agathe/ops/run` with `{ "id": "<fee run>", "desk"?: "<desk>" }` books a planned fee run
in one order, at an accounting desk; with `"portion": true` it books the next part of one, see
[Large runs](#large-runs). The button "Book fee run" on a fee run books in portions.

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
- With `withInvoices` on the run, every entry gets `invoiceState: pending`: see
  [Fees with invoices](#fees-with-invoices).
- Memberships whose fee class has an annual fee of zero are skipped and counted in `skipped`.
  Memberships without a fee class are left out without being counted.
- The run's status becomes `booked`, also when no membership was active in the year. A run is
  booked once.
- If the run carries a task (`tasks:Task`, attached by the [reminder](#reminder)), the task ends
  with the booking, in the same order. `run` declares `impersonates: ["system"]`: after the booking,
  in the caller's identity, it reads the run again as the module's account `agathe:system` and,
  through that account, ends the task's links and detaches it. `tasks` reserves attaching and
  detaching the task part of a module's object to that module's account and to whoever may write the
  whole object.
- The booking and the cleanup are one order: both handles write in the kernel's open order of the
  operation, and any failed call aborts the whole order, also what the other handle wrote. A run is
  never booked with its task left over, nor its task removed without the booking. The booking
  keeps `expectVersions` on the run.
- The kernel refuses to detach a type while a reference that needs it is still linked, so the
  account first ends every link at the ends `assignees`, `escalateTo`, `editor`, `concerns`,
  `series`, `current`, `occurrences` and `currentOf`, also links the module never makes; `tasks`
  refuses `parent` and `subtasks` for a task with a role. A deadline (`tasks:Deadline`, a facet that
  requires the task) is detached first. The account needs `write` on `tasks:Task` to end the links
  and `delete` on both types to detach them, in the room `agathe`. The exception is the ends
  `occurrences` and `currentOf`: there the links belong to the other tasks, so unlinking them needs
  `write` on those tasks, in the account's rights, which reach the room `agathe` only. If someone
  made the run's task the template or the current occurrence of a series whose other tasks lie in
  another room, the booking fails; from `tasks` 0.7.0-alpha.10 on this cannot
  arise, since a task with a role is neither a series nor an occurrence. The marker `tasks:Open`
  and the record `tasks:Escalation` go with the task: `tasks` detaches them itself in the same order,
  so `agathe:system` needs no rights on them as long as the account of `tasks` reads the run. A facet of another module that requires `tasks:Task`
  would block the detach (`type.precondition`); none exists today.
- What the caller may read of the task does not matter: the module's account reads the run itself.

The answer is `{ "id", "done", "booked", "skipped", "withoutDebtor", "entries" }`: whether the run is
booked to its end (always `true` without `portion`), and of this call the number of entries booked, the number of memberships skipped for a zero fee, the number of
entries booked without a debtor link, and the IDs of the entries. A run with invoices also answers
`missingDebtor`: `[{ "entry", "memberNumber" }]` for the entries without a debtor link.

Without `portion`, nothing is written before all memberships are read, and everything is written in one
order. The kernel carries out an order all or nothing, so a run is booked completely or not at
all; an order is bound by the kernel's limits (see *Limits* in the kernel's API documentation). The order also fails if the run was
changed after the operation read it.

### Fees with invoices

A run with `withInvoices: true` prepares its entries for a module that issues invoices. `agathe` does
not need such a module and names none.

- Every entry is marked `invoiceState: pending` (`accounting` 0.9.0 or later). `accounting` refuses to
  finalize it until the invoice is issued; whoever issues it sets number, date and due date, marks it
  `issued` and finalizes it. `FEE-<year>-<member number>` is the document number until then.
- The entry has what an invoice needs from the run: the text, the service period of the year, one debit
  line on the receivables account, one credit line on the revenue account of the fee class.
- It has no VAT line: the fee is booked as it is. The revenue account (`kind: revenue`) therefore needs a
  VAT category without an amount of tax, with its `exemptionReason` where the category asks for one. Fees
  with VAT are not supported; the invoicing module leaves such an entry out.
- The receivables account has to be marked for open items (`openItems`), and `accounting` needs a complete
  issuer. The member needs `accounting:Debtor` with name, street, postcode and city, and an e-mail address
  if invoices go out by e-mail.
- Entries of members without `accounting:Debtor` are booked and marked too, and named in `missingDebtor`:
  add the billing data, set the person as the entry's `debtor`, and the invoice can be issued.
  `missingDebtor` says nothing about incomplete billing data; the invoicing module names what is missing. To book such a fee without an invoice, clear `invoiceState` of the draft.
- The flag counts when the run is booked; changing it later changes no entry.

Decision: [0015](../decisions/0015-fees-with-invoices.md).

### Large runs

Module code has 10 seconds per call, enough for a run of roughly 100 memberships on a server with nothing else to do. A larger one is booked in
portions within one [explicit transaction](https://github.com/i3cm-org/i3cm-base/blob/main/docs/developer/transactions.md)
of the caller:

1. `POST /v1/transactions` with `{}`; it answers the `id` of the transaction.
2. `POST /v1/modules/agathe/ops/run?transaction=<id>` with `{ "id": "<fee run>", "portion": true }`, and
   `desk` where needed, again and again until the answer has `"done": true`. Each call books the next 25
   memberships; the counts and `entries` are those of the call.
3. `POST /v1/transactions/<id>/end` with `{}`: only now everything becomes valid, at once, and the checks of
   `accounting` run. An end refused with `order.retry` ran into a lock and leaves the transaction open:
   end it again. `POST /v1/transactions/<id>/rollback` throws all of it away.

- How far the run is stands in `bookedUpTo` of the fee run, the last membership read. Only the
  transaction sees it; the last call empties it, sets the status to `booked` and ends the task.
- `run` holds the fee run before it reads it, with or without `portion`: of two callers at once one books,
  the other gets `lock.held` or `agathe.already_booked`.
- The hook `checkRun` runs at the end of every order and transaction that created or changed a fee run and
  refuses a run whose `bookedUpTo` is set (`agathe.run_incomplete`). So a transaction ended before
  `done`, or a portion of a larger run booked without a transaction, leaves nothing behind.
- Each call expects the versions of the fee classes it books: a class changed by others between two calls
  refuses the end (`version.changed`), so one run books one fee per class.
- A membership others create while the run is being booked may be left out; the run covers those that
  existed when it began.
- Until the transaction ends, others cannot change the fee run (`lock.held`), nor delete the accounts,
  members and the fiscal year its entries point to. A transaction nobody ends is rolled back at its
  deadline, after 15 minutes unless `ttl` says otherwise. The button sets no `ttl`. On a
  shared test machine with kernel 0.13.0-alpha.3 a run of 320 memberships took 22 to 27 seconds for
  its seven portions and 17 to 19 seconds for the end.
- An `end` whose answer is lost may still succeed. Ask `GET /v1/transactions/<id>` until its `state` is
  no longer `ending`. The button asks for up to ten minutes; if it cannot learn the outcome, it says so
  and rolls nothing back.
- An error of a call throws the whole transaction away, except the temporary conflicts (`lock.held`,
  `order.retry`, `tenant.busy`), after which the same call can be made again.

Decision: [0014](../decisions/0014-large-runs-in-an-explicit-transaction.md).

| Error | Status | When |
|---|---|---|
| `agathe.missing_id` | 400 | no `id` given |
| `agathe.not_a_fee_run` | 404 | the object is not a fee run |
| `agathe.run_incomplete` | 409 | an order or a transaction ends with the run booked only in part |
| `agathe.not_checkable` | 409 | the module's account cannot read a fee run created or changed, because it lies outside the room `agathe` |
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

## Cancelling a fee run

`POST /v1/modules/agathe/ops/cancel` with `{ "id": "<fee run>" }` deletes a planned fee run that is
not to be booked. The rights follow the caller: it needs `delete` on `agathe:FeeRun` in the room
`agathe`, which `agathe:treasurer` gives.

- A booked run is not cancelled (`agathe.already_booked`); its entries are reversed in
  `accounting`.
- If the run carries a task, `cancel` (`impersonates: ["system"]`) first ends it as the module's
  account, exactly as `run` does, and then deletes the run in the caller's identity, in the same
  order: both happen or neither. The account does not delete fee runs; it has no `delete` on
  `agathe:FeeRun`.
- The first write expects the version of the run as the caller read it (`expectVersions`): the end
  of the task if there is one, the delete otherwise. A run changed meanwhile fails with
  `version.changed`.

The answer is `{ "id", "cancelled": true, "taskEnded" }`.

| Error | Status | When |
|---|---|---|
| `agathe.missing_id` | 400 | no `id` given |
| `agathe.not_a_fee_run` | 404 | the object is not a fee run |
| `agathe.already_booked` | 409 | the run is not `planned` |

### Booked runs stay

The hook `guardRun` runs before a fee run is deleted (or its type detached) or updated, for every
identity, administrators included. It reads the run as the module's account. A booked run is the
record of its booking: it is not deleted, and its status does not change any more, whoever set it to
`booked`. Its other attributes stay writable. A booking is corrected in `accounting`: drafts are
deleted, finalized entries reversed. The hook does not look for other runs of the same year.

| Error | Status | When |
|---|---|---|
| `agathe.booked_run_stays` | 409 | a booked run is to be deleted, or its status changed |
| `agathe.not_checkable` | 409 | the module's account cannot read the run, because it lies outside the room `agathe` |

A caller who cannot read the run gets the kernel's error instead.

### Deleting a draft of a fee run

A draft booked by a fee run is deleted in `accounting` like any other. The hook `releaseEntry` runs after
the delete and takes the entry out of the run's `entries` as the module's account, in the same order; whoever
deletes the draft need not see the run. The run stays `booked` and does not book the fee again.

### Cloning a fee run

A clone of a fee run takes over the year, posting and reminder date, receivables account, `bookingText` and
`withInvoices`; not the status, `bookedUpTo` and the entries. The hook `planClone` sets it to `planned` as
the module's account, whatever the status of its source. Change the year and the dates, in the `types` of the
clone or later.

The source stays while the clone links to it: `cancel` and a delete of a cloned planned run answer 409
`object.referenced` with the clone in `blockers` (field `clonedFrom`). Unlink `clonedFrom` at the clone first.

Decision: [0016](../decisions/0016-deleted-drafts-and-cloned-runs.md).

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
  `tasks` refuses a role written by anyone else (`tasks.role_reserved`).
- A run that already carries `tasks:Task` gets nothing, whatever the task's status. A task with a role
  cannot be set `done` or `cancelled` (`tasks.status_reserved`): it ends only when the run is booked
  or cancelled (`run` and `cancel` detach it as the module's account). A fee run that is
  not to be booked is [cancelled](#cancelling-a-fee-run). A plain delete of a run that carries its
  task is refused for the treasurer: the kernel asks `delete` on every type an object carries, and
  `agathe:treasurer` has none on `tasks:Task`.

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
its row. Kernel 0.13.0-alpha.2 does not know these declarations.

The cancelling of old reminder tasks is to go once no tenant can hold one any more.
