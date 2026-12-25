# 0015 — A fee run may prepare its entries for invoices

- Status: accepted
- Date: 2026-12-25

## Context

Some associations send their members an invoice for the annual fee. Issuing invoices, with numbers and
documents, is the work of another module; `accounting` lets a draft wait for its invoice
(`invoiceState: pending`) and refuses to finalize it before.

## Decision

1. A fee run has the switch `withInvoices`, off if empty. With it `run` marks every entry it books
   `invoiceState: pending` and does nothing else: no number, no document, no call of another module.
2. Entries of members without billing data are booked and marked as well, and the answer names them
   (`missingDebtor`).

## Alternatives considered

- **`agathe` requires the invoicing module and calls it:** ties an association that needs no invoices to
  it, and the booking would fail for reasons of single invoices.
- **Entries without billing data stay unmarked:** they could be finalized without an invoice, and nobody
  would notice that a member never got one.
- **Refuse the run while billing data are missing:** one member would hold up all others.

## Consequences

- Drafts of such a run cannot be finalized by hand before the invoice is issued or the mark is cleared.
- Who issues the invoices needs rights at the desk the run was booked at.
