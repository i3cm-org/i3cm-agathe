# Architecture decisions

Decisions that shape the agathe module, in the format of MADR (Markdown Architectural Decision
Records). A record is never rewritten in substance: a later decision supersedes it and the old record
points to its successor. New records start from [the template](0000-template.md).

| Record | Decision | Status |
|---|---|---|
| [0001](0001-link-lives-in-the-customizing-module.md) | The link from fee class to revenue account lives in the customizing module | accepted |
| [0002](0002-fee-run-books-drafts-in-one-order.md) | A fee run books drafts, in one order, in the caller's identity | accepted; point 1 amended by 0014, see the note on 0012 |
| [0003](0003-reminders-as-tasks.md) | Reminders are tasks, created by a daily schedule | superseded by 0011 |
| [0004](0004-signed-with-its-own-key.md) | The module is signed with a key of its own | accepted |
| [0005](0005-fee-run-books-at-a-desk.md) | The fee run books its drafts at an accounting desk (kernel 0.12) | accepted |
| [0006](0006-full-annual-fee.md) | The fee run bills the full annual fee | accepted |
| [0007](0007-version-check-against-double-booking.md) | Double booking is prevented by a version check, not a lock | accepted |
| [0008](0008-right-in-a-room-of-another-module.md) | The treasurer holds a right in a room of another module | accepted |
| [0009](0009-setup-page-only-reads.md) | The setup page only reads; views name the icons, types carry the weight | accepted, point 3 amended by 0010 |
| [0010](0010-types-bring-a-default-view.md) | Types bring a default view with their icon | accepted |
| [0011](0011-the-task-is-a-part-of-the-fee-run.md) | The task is a part of the fee run, for the treasurer's role | accepted, point 3 amended by 0012 |
| [0012](0012-the-modules-account-ends-the-task.md) | The module's account ends the task of a booked fee run | accepted |
| [0013](0013-a-booked-run-stays.md) | A booked fee run stays | accepted |
| [0014](0014-large-runs-in-an-explicit-transaction.md) | A large fee run is booked in portions, in one explicit transaction of the caller | accepted |
| [0015](0015-fees-with-invoices.md) | A fee run may prepare its entries for invoices | accepted |
| [0016](0016-deleted-drafts-and-cloned-runs.md) | A deleted draft leaves its fee run, a cloned fee run starts planned | accepted |
