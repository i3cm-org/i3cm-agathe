# Interfaces

`agathe` offers no interface of its own to other modules; it uses the interfaces of the modules it
requires. This page lists what it relies on, so that changes to those modules can be checked
against it.

## What agathe uses

| Module | Uses |
|---|---|
| `members` (0.5.0 or later) | `members:FeeClass` (`name`, `annualFee`, `active`), on which it puts its part `FeeClassPosting`; `members:Membership` (`entryDate`, `exitDate`, `feeClass`, `member`); `members:Member` (`memberNumber`); the profile `members:reader` |
| `accounting` (0.9.0 or later) | `accounting:Desk` (`name`, `room`: the room the drafts are created in), `accounting:Account` (`number`, `name`), `accounting:FiscalYear` (`year`), `accounting:JournalEntry` with `documentDate`, `postingDate`, `documentNumber`, `text`, `status`, `dueDate`, `serviceStart`, `serviceEnd`, `invoiceState`, `fiscalYear`, `debtor`; `accounting:JournalLine` (`side`, `amount`, `account`, `entry`); `accounting:Debtor`; the profile `accounting:clerk` |
| `tasks` (0.8.0-alpha.1 or later) | `tasks:Task` as a part type attached to a fee run, with `subject`, `status`, `role` and `dueDate`; the ends `assignees`, `escalateTo`, `editor`, `concerns`, `series`, `occurrences`, `current` and `currentOf`, which `run` and `cancel` end before detaching; the facet `tasks:Deadline`, which they detach first; that `tasks` detaches its marker `tasks:Open` and its record `tasks:Escalation` (from 0.8.0-alpha.2) itself with the task; `origin` and `status` of the separate reminder tasks of versions before 0.5.0, which `remind` cancels. The rule of `tasks` that only the module's own account writes the role of its objects |

Its views name an icon for `members:FeeClass`, from its own files.

It introduces the reference ends `feeClasses` and `feeRuns` on `accounting:Account` and `feeRun` on
`accounting:JournalEntry`. Names of different modules may be equal; in paths a name is qualified
with its module where needed (see *Types* in the kernel's developer documentation).

## Through the API

The fee run is an operation; see [operations.md](operations.md). Fee runs and the booking parts of
fee classes are read and written through the kernel's API like any objects, for example:

```sh
curl -s -G -H "$H" $SERVER/v1/types/agathe:FeeClassPosting/objects --data-urlencode "where=@unassigned"
```

(`SERVER` is the base address, `H="Authorization: Bearer $TOKEN"`.)
