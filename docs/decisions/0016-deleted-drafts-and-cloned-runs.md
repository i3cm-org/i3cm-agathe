# 0016 — A deleted draft leaves its fee run, a cloned fee run starts planned

- Status: accepted
- Date: 2026-12-25

## Context

From 0.13.0-beta.1 on the kernel no longer ends links silently when their target is deleted: an object
that another one refers to is not deleted (`object.referenced`). A fee run holds the links to its
entries, so a draft booked by a run could no longer be deleted, although `accounting` allows it, and
who deletes a draft need not see the fee run. The same kernel clones objects. A clone of a booked
fee run would say `booked` and share the entries of its source.

## Decision

1. A hook after the delete of an `accounting:JournalEntry` takes it out of its fee run, as the module's
   account and in the same order. `agathe:system` gets `write` on `agathe:FeeRun` for it.
2. The run stays booked, with one entry less. Whoever deletes a draft decides that this fee is not
   charged; the run is not booked again for it.
3. A clone takes over the year, the dates, the account, the text and `withInvoices`, but not `status`,
   `bookedUpTo` and `entries` (`@noClone`). A hook sets the clone to `planned`.
4. A clone keeps its source: the kernel links it to the source (`clonedFrom`), and a planned run that was cloned
   is deleted or cancelled only after that link was ended at the clone (`unlink`). The module does not end it
   by itself.

## Alternatives considered

- **Drafts of a run cannot be deleted:** correcting a single fee would need the fee run's right, and
  `accounting` would refuse something its own documentation allows.
- **Fee runs cannot be cloned:** a clone of last year's run is the obvious start for the next one.
- **`cancel` ends `clonedFrom`:** the kernel protects the source on purpose; the module would switch that off
  without anyone noticing.

## Consequences

- Finalized entries are not deleted; `accounting` refuses that as before.
- The receivables account of a fee run and the revenue account of a fee class stay as long as they are used.
- A clone of a fee class has no revenue account when whoever clones the class may not read the booking part, as
  the registrar; an administrator's clone keeps it. The view "Fee classes without revenue account" lists it.
- A fee run is cloned within the room `agathe`; elsewhere it is refused like any other run there
  (`agathe.not_checkable`).
- The year of a clone is that of its source until it is changed; the module does not check for a second run
  in a year ([0013](0013-a-booked-run-stays.md)).
