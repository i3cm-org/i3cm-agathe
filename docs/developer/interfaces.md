# Interfaces

`agathe` offers no interface of its own to other modules; it uses the interfaces of the modules it
requires. This page lists what it relies on, so that changes to those modules can be checked
against it.

## What agathe uses

| Module | Uses |
|---|---|
| `members` | `members:FeeClass` (`name`, `annualFee`, `active`), on which it puts its part `FeeClassPosting`; `members:Membership` (`entryDate`, `exitDate`, `feeClass`, `member`); `members:Member` (`memberNumber`); the profile `members:reader` |
| `accounting` (0.4.0 or later) | `accounting:Desk` (`name`, `room`: the room the drafts are created in), `accounting:Account` (`number`, `name`), `accounting:FiscalYear` (`year`), `accounting:JournalEntry` with `documentDate`, `postingDate`, `documentNumber`, `text`, `status`, `dueDate`, `serviceStart`, `serviceEnd`, `fiscalYear`, `debtor`; `accounting:JournalLine` (`side`, `amount`, `account`, `entry`); `accounting:Debtor`; the profile `accounting:clerk` |
| `tasks` | `tasks:Task` with `subject`, `status`, `origin`, `due`, `concerns`, `assignees`, and the opposite end `relatedTasks` of `concerns` to find existing reminders; the profile `tasks:worker` |
| `base` | `base:Carrier`, read to assign the reminder to the creator of a fee run |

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
