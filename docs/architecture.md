# Architecture

## Parts of the module

| Part | Path | Content |
|---|---|---|
| Manifest | `i3cm/module.ts` | name, colour start, required modules, room, profiles, the module's own account, operations, schedule, named filters, the page `setup` |
| Types | `i3cm/types/agathe.ts` | `FeeClassPosting` (a part of every fee class) and `FeeRun` |
| Aspects | `i3cm/aspects/agathe.ts` | the views `feeRuns`, `feeClasses`, `unassigned`, with the icon of each type they show |
| Texts | `i3cm/i18n/{de,en}.ftl` | labels and error texts in German and English |
| UI templates | `i3cm/ui/agathe.html` | a snippet for a fee run, with the button "Book fee run"; the template of the page `setup` |
| Browser code | `i3cm/ui/agathe.ts` | the component of the page `setup`; it only reads |
| Icons | `i3cm/ui/icons/` | SVG files for the views and types |
| Code | `ops/` | a Cargo workspace: `logic/` (the operation and the schedule in plain Rust, tested without the kernel) and `component/` (the WebAssembly component the kernel runs) |

## A module on top of other modules

`agathe` requires `members`, `accounting` and `tasks`. It changes none of their types or code; it
adds a part and reference ends of its own:

```
members:FeeClass ──(part)── agathe:FeeClassPosting ──revenueAccount──▶ accounting:Account
                                                                            ▲
agathe:FeeRun ──receivablesAccount─────────────────────────────────────────┘
      │ entries
      ▼
accounting:JournalEntry (drafts, one per membership)      tasks:Task (reminder, concerns the run)
```

- The link from a fee class to its revenue account is a part that `agathe` puts on every
  `members:FeeClass` (`@imprintsOn`), also on fee classes that existed before the module was
  activated. Neither `members` nor `accounting` knows about the other
  ([decision 0001](decisions/0001-link-lives-in-the-customizing-module.md)).
- A fee run reads the memberships of a year through `members` and books them as draft entries of
  `accounting`, in one order, in the caller's identity
  ([decision 0002](decisions/0002-fee-run-books-drafts-in-one-order.md)). From there `accounting`'s
  rules apply: finalizing, balance checks, open items, invoice data.
- A daily schedule creates reminder tasks of `tasks`, as the module's own account
  ([decision 0003](decisions/0003-reminders-as-tasks.md)).

## Rooms

| Room | Holds |
|---|---|
| `agathe` | fee runs and their reminder tasks |

The booking part of a fee class lives with the fee class in the room `members`; the entries of a
fee run are created in the room of the caller's accounting desk
([decision 0005](decisions/0005-fee-run-books-at-a-desk.md)).

## Rights and the module's own account

The profile `agathe:treasurer` (`assign: "person"`) includes `members:reader` and
`accounting:clerk`, so the fee run works with the treasurer's rights in both modules. Like every
clerk, the treasurer books at an accounting desk: accounting assigns its profile `accounting:desk`
at the desk's room, and the treasurer reaches the entries there, not those of other desks. The
treasurer also reads and writes the booking part of fee classes in the room `members`. No profile of
`agathe` places or removes objects; `agathe` moves nothing. The module's own account `system`
(profile `agathe:system`, `assign: "account"`) only runs the reminder schedule.

## Signing

The package is meant to be signed with a key of its own, not with the key of the i3cm-org modules:
a module written for one tenant is vouched for by its author, and the operator decides whom to trust
([decision 0004](decisions/0004-signed-with-its-own-key.md)). See
[operator/README.md](operator/README.md#signing-and-trust).

## Dependencies in detail

Requires `base`, `members`, `accounting` and `tasks`.

- `members`: memberships, members and fee classes; `agathe:FeeClassPosting` is a part of
  every `members:FeeClass`.
- `accounting`, from version 0.4.0: accounts, fiscal years, desks, journal entries and
  lines; the fee entries use its attributes `dueDate`, `serviceStart` and `serviceEnd`
  and its type `accounting:Debtor`.
- `members`, from version 0.3.0.
- `tasks`: the reminder is a `tasks:Task`.

## Frozen entries

With accounting 0.4.0, finalized entries are frozen by accounting. No type of `agathe` is frozen.
A fee run stays linked to its entries after they are finalized: the link is held by the fee run,
so freezing an entry does not touch it.

## Planned

Releases are for kernel 0.12 only: the state for kernel 0.11 stays at the existing tags.

**Planned:** the kernel's support for icons, icon weights and the colour start, and a field for the
icon of a view's node; signal classes for the states once the colour scheme names them; the page
`setup` reachable once the frame opens pages other than `main`.

**Planned:** the module's own signature: the package signature stays, and the author keeps a signed list in
addition (see [operator/README.md](operator/README.md#signing-and-trust)).
