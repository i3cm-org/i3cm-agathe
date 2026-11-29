# i3cm-agathe

A customizing module of i3cm, namespace `agathe:`, for "Agathe", a fictitious
association. Package version 0.3.0. It links membership fees to accounting: fee classes point to
revenue accounts, and a fee run turns the memberships active in a year into draft
journal entries. A schedule reminds whoever created a fee run beforehand
with a task.

The package is signed with a key of its own, not with the key of the i3cm-org modules,
to show that anyone can build and sign their own module. An operator installs it after
adding that public key to the instance's trusted keys (`--trusted` on
`i3cm-server module install`, `I3CM_TRUSTED_KEYS` or `I3CM_TRUSTED_KEYS_FILE`). The
installer refuses a package whose signature matches none of the trusted keys; only an
instance started with `I3CM_ALLOW_DEVELOPMENT` also installs a package without a
signature or signed by an unknown key, with a warning.

This repository holds the declarative part of the module (types, views, texts) and its
code (`ops/`, a WebAssembly component).

## Dependencies

Requires `base`, `members`, `accounting` and `tasks`.

- `members`: memberships, members and fee classes; `agathe:FeeClassPosting` is a part of
  every `members:FeeClass`.
- `accounting`, from version 0.3.0: accounts, fiscal years, journal entries and
  lines; the fee entries use its attributes `dueDate`, `serviceStart` and `serviceEnd`
  and its type `accounting:Debtor`.
- `tasks`: the reminder is a `tasks:Task`.

## Types

| Type | Attributes | References (opposite end) |
|---|---|---|
| `agathe:FeeClassPosting` | — | `revenueAccount?` → `accounting:Account` (`feeClasses`) |
| `agathe:FeeRun` | `year` (Int, indexed), `postingDate` (LocalDate, indexed), `reminderDate` (LocalDate, indexed), `status` (`planned`, `booked`; indexed), `bookingText?` (string) | `receivablesAccount` → `accounting:Account` (`feeRuns`), `entries` → `accounting:JournalEntry[]` (`feeRun`) |

- `FeeClassPosting` is the booking part of a fee class: the revenue account its fees
  are credited to. It requires `members:FeeClass` and is imprinted on it, so every fee
  class carries it, also those that existed before the module was activated. It lives
  with the fee class in the room `members`.
- A `FeeRun` stands for one year and lives in the room `agathe`. `postingDate` is the
  posting date of its entries, `reminderDate` the day from which its creator is
  reminded with a task. `bookingText` is the text of its entries before year and member
  number, in the association's language; "Membership fee" if it is empty.

Named filters: `@planned` (fee runs with `status = 'planned'`) and `@unassigned` (fee
classes without a revenue account, `revenueAccount.empty()`).

## Profiles

- `agathe:treasurer` (includes `members:reader` and `accounting:clerk`) reads, writes,
  creates, deletes, places and removes fee runs in the room `agathe`, and reads and
  writes the booking part of fee classes (`agathe:FeeClassPosting`) in the room
  `members`, that is, assigns revenue accounts.
- `agathe:system` (includes `tasks:worker`) is only for the module's own account. It
  reads fee runs in the room `agathe` and carriers in the root room, so that it can
  assign each reminder task to whoever created the fee run.

The module has one account of its own, `system`, with the profile `agathe:system`. It
runs the reminder schedule.

## Operations and schedules

### Fee run

`POST /v1/modules/agathe/ops/run` with `{ "id": "<fee run>" }`, or the button "Book fee
run" on a fee run, books a planned fee run in one order:

- It takes the memberships active in the run's year: entry on or before 31 December,
  and no exit or an exit on or after 1 January of that year.
- For each of them it creates one journal entry with status `draft` and two lines over
  the annual fee of the membership's fee class: debit on the run's receivables account,
  credit on the revenue account of the fee class.
- The entry gets the run's posting date as document date and posting date, the document
  number `FEE-<year>-<member number>` and the text
  `<bookingText> <year> <member number>`, with `Membership fee` in place of an empty
  booking text. If the member cannot be read or is not a
  `members:Member`, the ID of the membership stands in place of the member number. It is linked to the fiscal year of that year and to the run (`entries`), and
  created in the room of the receivables account.
- The entry is due on the run's posting date (`dueDate`), and its service period is the
  run's year: `serviceStart` 1 January, `serviceEnd` 31 December.
- If the member's person object carries `accounting:Debtor` (billing data), the entry
  is linked to it as its `debtor`. Entries of members without it get no debtor.
- Memberships whose fee class has an annual fee of zero are skipped.
- The run's status becomes `booked`. A run is booked once.

The answer is `{ "id", "booked", "skipped", "withoutDebtor", "entries" }`: the number
of entries booked, the number of memberships skipped for a zero fee, the number of
entries booked without a debtor link, and the IDs of the entries.

Nothing is written before all memberships are read, and everything is written in one
order, so a run is booked completely or not at all. The order also fails if the run was
changed after the operation read it.

| Error | Status | When |
|---|---|---|
| `agathe.missing_id` | 400 | no `id` given |
| `agathe.not_a_fee_run` | 404 | the object is not a fee run |
| `agathe.already_booked` | 409 | the run is not `planned` |
| `agathe.no_fiscal_year` | 422 | accounting has no fiscal year for the run's year |
| `agathe.no_revenue_account` | 422 | the fee class of a membership active in the run's year has no revenue account, also when its fee is zero; `params` name the fee class. A fee class no such membership uses does not stop the run. The view "Fee classes without revenue account" lists all fee classes without one. |
| `agathe.internal` | 500 | data the run relies on is missing, e.g. a fee run without posting date or receivables account |

The entries are ordinary drafts of `accounting`, and its rules apply to them: a closed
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

### Reminder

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

### Errors

Errors of the module carry `error_id`, `description`, `hint`, `params` and an HTTP
`status`. An operation name the component does not know answers
`agathe.unknown_operation` (404).

## Views

| View | Shows |
|---|---|
| `feeRuns` ("Fee runs") | fee runs grouped by year, with year, posting date, reminder date, status, booking text and number of entries; the receivables account and the entries (document number, status) in tabs |
| `feeClasses` ("Fee classes and revenue accounts") | fee classes with name, annual fee and active flag; the revenue account (number, name) in a tab |
| `unassigned` ("Fee classes without revenue account") | fee classes matching `@unassigned`; a fee run stops on those used by a membership active in its year |

UI snippet (`i3cm/ui/agathe.html`): a fee run in `feeRuns` shows status, posting date
and number of entries, and the button "Book fee run", which runs `run` for that fee run.

Texts are available in English and German.

## Build

```sh
cd ops && cargo test -p agathe-logic
cargo build --release --target wasm32-wasip2 -p agathe-ops
```

`agathe-logic` holds the operations in plain Rust, written against a small `Host` trait
and tested without the kernel. `agathe-ops` is the component for the kernel's WIT world
`i3cm:module` (`ops/wit/module.wit`); it dispatches by operation name to the logic
crate.

## Layout

- `i3cm/module.ts` — module manifest
- `i3cm/types/` — types
- `i3cm/aspects/` — aspects
- `i3cm/i18n/{de,en}.ftl` — texts
- `i3cm/ui/<namespace>.html` — UI templates
- `ops/` — module code: `logic/` (testable without the kernel), `component/` (WebAssembly component), `wit/`

## License

Apache License 2.0, see [LICENSE](LICENSE).
