# Types and filters

All types live in the namespace `agathe:`. Source: `i3cm/types/agathe.ts`; the named filters are in `i3cm/module.ts`.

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

## Planned for kernel 0.12

**Planned:** no changes to the types. See [../architecture.md](../architecture.md#planned-for-kernel-012).
