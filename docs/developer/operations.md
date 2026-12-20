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

The schedule `remind` runs daily (`FREQ=DAILY`) as the module's account. For each fee
run that is `planned` and whose `reminderDate` is today or earlier, it creates one task
in the room `agathe`:

- `subject` `Book fee run <year>`, `status` `open`, `origin` `agathe:remind`;
- `due` on the run's posting date (00:00 UTC);
- `concerns` the fee run, and assigned (`assignees`) to whoever created the run.

A fee run that already has a task with `origin` `agathe:remind` gets no second one; it
is skipped and does not count towards the limit. One run of the schedule creates at
most 100 reminder tasks, looking at up to 10,000 due fee runs; the rest follows the
next day. The answer is `{ "reminded": [...] }`
with the IDs of the fee runs that got a task.

## Errors

Errors of the module carry `error_id`, `description`, `hint`, `params` and an HTTP
`status`. An operation name the component does not know answers
`agathe.unknown_operation` (404).

## Planned

The reminder keeps creating its tasks in the room `agathe`. **Planned:** how they are assigned
follows the tasks module on kernel 0.12.

