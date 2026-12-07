# Setting up the agathe module in a tenant

## Activation

```sh
curl -X POST -H "Authorization: Bearer $TOKEN" $SERVER/v1/modules/agathe/activate
```

Activating needs the right to grant rights at the root room, and `members`, `accounting` and `tasks`
must be active. It creates the room `agathe`, the module's profiles and its own account `system`,
and puts the booking part `agathe:FeeClassPosting` on every existing fee class.

## Profiles

- `agathe:treasurer` (includes `members:reader` and `accounting:clerk`) reads, writes,
  creates and deletes fee runs in the room `agathe`, and reads and
  writes the booking part of fee classes (`agathe:FeeClassPosting`) in the room
  `members`, that is, assigns revenue accounts. Through `accounting:clerk` the treasurer
  for now reaches every journal entry in the room `accounting`, not only the entries of
  their fee runs; rooms per desk in accounting will narrow this again.
- `agathe:system` (includes `tasks:worker`) is only for the module's own account. It
  reads fee runs in the room `agathe` and carriers in the root room, so that it can
  assign each reminder task to whoever created the fee run.

The module has one account of its own, `system`, with the profile `agathe:system`. It
runs the reminder schedule.

Suggested group: "Treasurer" with `agathe:treasurer`.

### Moving a tenant to kernel 0.12

The kernel does not carry over assignments of profiles that had a condition, directly or through
`includes`. `agathe:treasurer` includes `accounting:clerk`, so its assignments are not carried over:
after the switch, assign `agathe:treasurer` again. For `members` and `accounting`, see their tenant
administration guides.

## First steps

1. In `accounting`: the chart of accounts has a receivables account (marked with `openItems` if open
   items are wanted) and a revenue account for membership fees, and the year to be billed has an open
   fiscal year.
2. Activate `agathe` and give the group "Treasurer" the profile `agathe:treasurer`.
3. As the treasurer: assign a revenue account to each fee class in the view "Fee classes and revenue
   accounts". The view "Fee classes without revenue account" shows what is left; a fee run stops on
   a fee class without one that a membership of its year uses.
4. Create a fee run for the year with posting date, reminder date and receivables account. From the
   reminder date on, its creator gets a task at the next daily run of the reminder.
5. Book the run with the button "Book fee run", check the drafts in accounting and finalize them.

To make invoices for the fees, persons need the part `accounting:Debtor`, accounting needs an issuer,
and the revenue account a VAT category; see the accounting module's documentation.

## Planned

**Planned** (a proposal; open question: desk per clerk or one shared draft room): the head of
accounting creates a desk for the treasurer in accounting; the fee run books its drafts there.
