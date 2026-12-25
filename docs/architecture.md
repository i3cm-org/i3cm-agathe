# Architecture

## Parts of the module

| Part | Path | Content |
|---|---|---|
| Manifest | `i3cm/module.ts` | name, colour start number, required modules, room, profiles, the module's own account, operations, schedule, named filters, the page `setup` |
| Types | `i3cm/types/agathe.ts` | `FeeClassPosting` (a part of every fee class) and `FeeRun` |
| Aspects | `i3cm/aspects/agathe.ts` | the views `feeRuns`, `feeClasses`, `unassigned`, with the icon of each type they show |
| Texts | `i3cm/i18n/{de,en}.ftl` | labels and error texts in German and English |
| UI templates | `i3cm/ui/agathe.html` | a snippet for a fee run, with the button "Book fee run"; the template of the page `setup` |
| Browser code | `i3cm/ui/agathe.ts` | the component of the page `setup`; it only reads |
| Icons | `i3cm/ui/icons/` | SVG icons of the types |
| Code | `ops/` | a Cargo workspace: `logic/` (the operations and the schedule in plain Rust, tested without the kernel) and `component/` (the WebAssembly component the kernel runs) |

## A module on top of other modules

`agathe` requires `members`, `accounting` and `tasks`. It changes none of their types or code; it
adds parts and reference ends of its own:

```
members:FeeClass ──(part)── agathe:FeeClassPosting ──revenueAccount──▶ accounting:Account
                                                                            ▲
agathe:FeeRun ──receivablesAccount─────────────────────────────────────────┘
  │   │ entries
  │   ▼
  │ accounting:JournalEntry (drafts, one per membership)
  │
  └─(part, from the reminder date until booked)── tasks:Task (role agathe:treasurer)
```

- The link from a fee class to its revenue account is a part that `agathe` puts on every
  `members:FeeClass` (`@imprintsOn`), also on fee classes that existed before the module was
  activated. Neither `members` nor `accounting` knows about the other
  ([decision 0001](decisions/0001-link-lives-in-the-customizing-module.md)).
- A fee run reads the memberships of a year through `members` and books them as draft entries of
  `accounting`, in the caller's identity, completely or not at all: in one order, or in portions within
  one explicit transaction ([decision 0002](decisions/0002-fee-run-books-drafts-in-one-order.md),
  [decision 0014](decisions/0014-large-runs-in-an-explicit-transaction.md)). From there `accounting`'s
  rules apply: finalizing, balance checks, open items, invoice data.
- A daily schedule, as the module's own account, attaches `tasks:Task` to each planned fee run whose
  reminder date has come, with the treasurer's role; booking the run detaches it, as the module's
  account in the same order ([decision 0011](decisions/0011-the-task-is-a-part-of-the-fee-run.md),
  [decision 0012](decisions/0012-the-modules-account-ends-the-task.md)).
- A hook keeps a booked fee run from being deleted or set back to planned
  ([decision 0013](decisions/0013-a-booked-run-stays.md)).

## Rooms

| Room | Holds |
|---|---|
| `agathe` | fee runs, with their tasks; the separate reminder tasks of versions before 0.5.0 |

The booking part of a fee class lives with the fee class in the room `members`; the entries of a
fee run are created in the room of the caller's accounting desk
([decision 0005](decisions/0005-fee-run-books-at-a-desk.md)).

## Rights and the module's own account

The profile `agathe:treasurer` (`assign: "person"`) includes `members:reader` and
`accounting:clerk`, so the fee run works with the treasurer's rights in both modules. Like every
clerk, the treasurer books at an accounting desk: accounting assigns its profile `accounting:desk`
at the desk's room, and the treasurer reaches the entries there, not those of other desks. The
treasurer also reads and writes the booking part of fee classes in the room `members`, and reads and
writes the task of a fee run in the room `agathe`: `agathe:treasurer` is the role the task names. No
profile of `agathe` places or removes objects; `agathe` moves nothing. The module's own account
`system` (profile `agathe:system`, `assign: "account"`) runs the reminder schedule and ends the task
when `run` books or `cancel` deletes a run (both impersonate it in the same order): in the room
`agathe` it reads fee runs, reads, creates (attaches), writes and deletes (detaches) `tasks:Task`,
and reads and deletes `tasks:Deadline`. Only this account writes the role of a task on a fee run;
`tasks` refuses the role from anyone else. The module attaches and detaches the task only through
this account; a holder of `tasks:worker` can still do so by hand. `tasks` plans to reserve attaching
and detaching the task part of a module's object (0.7.0-alpha.12, not released yet): to that
module's account and to whoever may write the whole object. The module's account passes either way.

## Signing

The package is meant to be signed with a key of its own, not with the key of the i3cm-org modules:
a module written for one tenant is vouched for by its author, and the operator decides whom to trust
([decision 0004](decisions/0004-signed-with-its-own-key.md)). See
[operator/README.md](operator/README.md#signing-and-trust).

## Dependencies in detail

Requires `base`, `members`, `accounting` and `tasks`.

- `members`: memberships, members and fee classes; `agathe:FeeClassPosting` is a part of
  every `members:FeeClass`.
- `accounting`, from version 0.5.0: accounts, fiscal years, desks, journal entries and
  lines; the fee entries use its attributes `dueDate`, `serviceStart` and `serviceEnd`
  and its type `accounting:Debtor`.
- `members`, from version 0.3.0.
- `tasks`, from version 0.7.0-alpha.7: the reminder is the part type `tasks:Task` with a role,
  attached to the fee run; from that version only the module's own account writes the role.

## Frozen entries

With accounting 0.4.0, finalized entries are frozen by accounting. No type of `agathe` is frozen.
A fee run stays linked to its entries after they are finalized: the link is held by the fee run,
so freezing an entry does not touch it.

## Planned

Releases from 0.6.0 on are for kernel 0.13; the states for earlier kernels stay at the existing tags.

**Planned:** classes for the states once the colour scheme names them; `@displays(tasks:Task)` with
the action `run` on `agathe:FeeRun` once the kernel knows display kinds (kernel 0.13.0-alpha.2 does not).

**Planned:** the module's own signature: the package signature stays, and the author keeps a signed list in
addition (see [operator/README.md](operator/README.md#signing-and-trust)).
