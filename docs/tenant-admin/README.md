# Setting up the agathe module in a tenant

## Activation

```sh
curl -X POST -H "Authorization: Bearer $TOKEN" $SERVER/v1/modules/agathe/activate
```

Activating needs the right to grant rights at the root room, and `members`, `accounting` and `tasks`
must be active. It creates the room `agathe`, the module's profiles and its own account `system`,
and puts the booking part `agathe:FeeClassPosting` on every existing fee class. This version needs
kernel 0.13.0-beta.1 or later (an older kernel refuses to install it), `members` 0.6.0,
`accounting` 0.9.0 and `tasks` 0.8.0-alpha.1 or later.

## Profiles

- `agathe:treasurer` (includes `members:reader` and `accounting:clerk`) reads, writes, creates and
  deletes fee runs in the room `agathe`, and reads and writes the booking part of fee classes
  (`agathe:FeeClassPosting`) in the room `members`, that is, assigns revenue accounts. The fee run
  books its drafts at the treasurer's accounting desk: the head of accounting creates a desk for the
  treasurer, and accounting gives the treasurer the desk's profile there. Without a desk the run
  refuses with `agathe.no_desk`. The treasurer is also the responsible role of a due fee run: the
  profile reads and writes `tasks:Task` in the room `agathe`, so its holders see the task of a fee
  run in the views of `tasks` ("Open", "By role") and work on it. Booking or cancelling the run ends
  the task, through the module's account. A planned fee run is deleted like
  any object, its task with it, or with the operation `cancel`.
- `agathe:system` is only for the module's own account. In the room `agathe` it reads and writes fee
  runs (it takes deleted drafts out of them and sets clones to planned), reads, creates, writes and deletes `tasks:Task`, and reads and deletes `tasks:Deadline`: it
  attaches the task to due fee runs, ends it when `run` books or `cancel` deletes the run, and
  cancels the reminder tasks of versions before 0.5.0.

A planned fee run that is not to be booked is deleted, also when it carries its task. The operation `cancel` does
the same and refuses a run changed meanwhile:

```sh
curl -X POST -H "Authorization: Bearer $TOKEN" -H "Content-Type: application/json" \
  -d '{"id": "<fee run>"}' $SERVER/v1/modules/agathe/ops/cancel
```

The module has one account of its own, `system`, with the profile `agathe:system`. It runs the
reminder schedule and ends the task of a fee run when the run is booked or cancelled.

Suggested group: "Treasurer" with `agathe:treasurer`, assigned without a room (at the root,
`profileRooms`): each right then acts at the room the profile names. At a room, every right would
act only there, and the rights of `accounting:clerk` on debtors in the root room would reach
nothing.

### Moving a tenant to kernel 0.12

The kernel does not carry over assignments of profiles that had a condition, directly or through
`includes`. `agathe:treasurer` includes `accounting:clerk`, so its assignments are not carried over:
after the switch, assign `agathe:treasurer` again, and have the head of accounting create a desk for
the treasurer. For `members` and `accounting`, see their tenant administration guides.

### Moving to 0.5.1

Nothing to assign anew and no data change. `agathe:treasurer` no longer detaches the task itself (no
`delete` on `tasks:Task`, no right on `tasks:Deadline`); the module's account `system` does it when
the run is booked or cancelled, and gets those rights. Deleting a planned fee run that carries its
task goes through the new operation `cancel`; a plain delete of such a run needs `delete` on every
type it carries. The kernel applies the changed profiles at the upgrade.

### Moving to 0.5.0

Nothing to assign anew. The reminder is now a task on the fee run for the role `agathe:treasurer`,
not a separate task assigned to whoever created the run. Separate reminder tasks of earlier versions
that are still open are cancelled by the daily runs of the reminder that attach no new task (at most
100 per run); the fee runs they concerned get the new task instead. `tasks` 0.7.0-alpha.7 or later
must be installed first.

## Page

The page "Revenue accounts of the fee classes" (`setup`, module administration) is listed by the
server to holders of `agathe:treasurer` (`GET /v1/ui/pages`). It shows each fee class with its
revenue account, those without one first; the account is set in the view "Fee classes and revenue
accounts". The frame shows `setup` under **Administration** in the tree, to holders of
`agathe:treasurer` and tenant administrators. The server checks every request the page makes.

## First steps

1. In `accounting`: the chart of accounts has a receivables account (marked with `openItems` if open
   items are wanted; fees with invoices need it) and a revenue account for membership fees, and the year to be billed has an open
   fiscal year.
2. Activate `agathe` and give the group "Treasurer" the profile `agathe:treasurer`. The head of
   accounting creates an accounting desk (`accounting:Desk`) for the treasurer.
3. As the treasurer: assign a revenue account to each fee class in the view "Fee classes and revenue
   accounts". The view "Fee classes without revenue account" shows what is left; a fee run stops on
   a fee class without one that a membership of its year uses.
4. Create a fee run for the year with posting date, reminder date and receivables account. From the
   reminder date on, at the next daily run of the reminder, the fee run carries a task for the role
   `agathe:treasurer`, due on the posting date. It names nobody: every holder of the profile sees it
   in the views "Open" and "By role" of `tasks`. Holders of `tasks:reader` or `tasks:worker` see it
   too.
   If the members get invoices, set `withInvoices` on the run before booking it: its drafts then wait
   for the invoice ([fees with invoices](../developer/operations.md#fees-with-invoices)).
5. Book the run with the button "Book fee run"; the drafts appear at the treasurer's desk, and the
   task ends. Check the drafts in accounting and finalize them; those of a run `withInvoices` are
   finalized when their invoice is issued, not by hand. A treasurer with several desks
   passes `desk` to `run`.

To make invoices for the fees, persons need the part `accounting:Debtor`, accounting needs an issuer,
and the revenue account a VAT category; see the accounting module's documentation.

