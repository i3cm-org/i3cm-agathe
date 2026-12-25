# Types and filters

All types live in the namespace `agathe:`. Source: `i3cm/types/agathe.ts`; the named filters are in `i3cm/module.ts`.

| Type | Attributes | References (opposite end) |
|---|---|---|
| `agathe:FeeClassPosting` | — | `revenueAccount?` → `accounting:Account` (`feeClasses`) |
| `agathe:FeeRun` | `year` (Int, indexed), `postingDate` (LocalDate, indexed), `reminderDate` (LocalDate, indexed), `status` (`planned`, `booked`; indexed), `bookingText?` (string), `withInvoices?` (boolean), `bookedUpTo?` (string) | `receivablesAccount` → `accounting:Account` (`feeRuns`), `entries` → `accounting:JournalEntry[]` (`feeRun`) |

- `FeeClassPosting` is the booking part of a fee class: the revenue account its fees
  are credited to. It requires `members:FeeClass` and is imprinted on it, so every fee
  class carries it, also those that existed before the module was activated. It lives
  with the fee class in the room `members`.
- A `FeeRun` stands for one year and lives in the room `agathe`. `postingDate` is the posting date
  of its entries, `reminderDate` the day from which it carries a task (`tasks:Task`, attached by the
  reminder) for the treasurer's role, until it is booked ([operations.md](operations.md#reminder)).
  `bookingText` is the text of its entries before year and member number, in the association's
  language; "Membership fee" if it is empty. `withInvoices` marks its entries as waiting for their
  invoice ([operations.md](operations.md#fees-with-invoices)). `bookedUpTo` is the last membership read while a
  transaction books the run in portions ([operations.md](operations.md#large-runs)); it is empty in
  every valid state and written by `run` only.

Named filters: `@planned` (fee runs with `status = 'planned'`) and `@unassigned` (fee
classes without a revenue account, `revenueAccount.empty()`).

## Icon weights

Each type has a default view (`@defaultView`) with its icon and its view
([views.md](views.md#icons)); a view may name another icon for a type inside it. A type carries its
icon weight (`@iconWeight`, 0 to 1000), by which the icons of an object with several
types are ordered, the heaviest first: `agathe:FeeRun` 50, a standalone object;
`agathe:FeeClassPosting` 10, a part of the fee class, whose icon it stands behind.
