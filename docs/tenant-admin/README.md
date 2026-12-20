# Setting up the agathe module in a tenant

## Activation

```sh
curl -X POST -H "Authorization: Bearer $TOKEN" $SERVER/v1/modules/agathe/activate
```

Activating needs the right to grant rights at the root room, and `members`, `accounting` and `tasks`
must be active. It creates the room `agathe`, the module's profiles and its own account `system`,
and puts the booking part `agathe:FeeClassPosting` on every existing fee class. This version needs
kernel 0.12.6 or later; an older kernel refuses to install it. `members` 0.3.1 or later and
`accounting` 0.5.1 or later, which are recommended, need kernel 0.12.8.

## Profiles

- `agathe:treasurer` (includes `members:reader` and `accounting:clerk`) reads, writes,
  creates and deletes fee runs in the room `agathe`, and reads and
  writes the booking part of fee classes (`agathe:FeeClassPosting`) in the room
  `members`, that is, assigns revenue accounts. The fee run books
  its drafts at the treasurer's accounting desk: the head of accounting creates a desk for the
  treasurer, and accounting gives the treasurer the desk's profile there. Without a desk the
  run refuses with `agathe.no_desk`.
- `agathe:system` (includes `tasks:worker`) is only for the module's own account. It
  reads fee runs in the room `agathe` and carriers in the root room, so that it can
  assign each reminder task to whoever created the fee run.

The module has one account of its own, `system`, with the profile `agathe:system`. It
runs the reminder schedule.

Suggested group: "Treasurer" with `agathe:treasurer`, assigned without a room (at the root,
`profileRooms`): each right then acts at the room the profile names. At a room, every right would
act only there, and the rights of `accounting:clerk` on debtors in the root room would reach
nothing.

### Moving a tenant to kernel 0.12

The kernel does not carry over assignments of profiles that had a condition, directly or through
`includes`. `agathe:treasurer` includes `accounting:clerk`, so its assignments are not carried over:
after the switch, assign `agathe:treasurer` again, and have the head of accounting create a desk for
the treasurer. For `members` and `accounting`, see their tenant administration guides.

## Page

The page "Revenue accounts of the fee classes" (`setup`, module administration) is listed by the
server to holders of `agathe:treasurer` (`GET /v1/ui/pages`). It shows each fee class with its
revenue account, those without one first; the account is set in the view "Fee classes and revenue
accounts". From kernel 0.12.7 the frame reads that list and shows `setup` under **Administration**
in the tree, to holders of `agathe:treasurer` and tenant administrators. The frame of kernel 0.12.6
does not read the list: it shows a header button for the page to everyone who uses the system. The
server checks every request the page makes, so a caller without the treasurer's rights sees an error
or an empty list there.

## First steps

1. In `accounting`: the chart of accounts has a receivables account (marked with `openItems` if open
   items are wanted) and a revenue account for membership fees, and the year to be billed has an open
   fiscal year.
2. Activate `agathe` and give the group "Treasurer" the profile `agathe:treasurer`. The head of
   accounting creates an accounting desk (`accounting:Desk`) for the treasurer.
3. As the treasurer: assign a revenue account to each fee class in the view "Fee classes and revenue
   accounts". The view "Fee classes without revenue account" shows what is left; a fee run stops on
   a fee class without one that a membership of its year uses.
4. Create a fee run for the year with posting date, reminder date and receivables account. From the
   reminder date on, its creator gets a task at the next daily run of the reminder.
5. Book the run with the button "Book fee run"; the drafts appear at the treasurer's desk. Check them
   in accounting and finalize them. A treasurer with several desks passes `desk` to `run`.

To make invoices for the fees, persons need the part `accounting:Debtor`, accounting needs an issuer,
and the revenue account a VAT category; see the accounting module's documentation.

