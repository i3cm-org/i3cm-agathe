# 0005 — The fee run books its drafts at an accounting desk

- Status: accepted
- Date: 2026-12-05

## Context

On kernel 0.12 accounting keeps drafts in the rooms of desks, and clerks reach drafts only there.
Drafts created elsewhere would be out of the treasurer's reach.

## Decision

1. `run` takes an optional `desk`. The drafts are created in the room of that desk, still in the
   caller's identity.
2. Without `desk`, the run uses the one desk the caller can read. With none it refuses with
   `agathe.no_desk`; with several it refuses with `agathe.desk_ambiguous` and names the desks.

## Alternatives considered

- **Always the room `accounting`:** only the head of accounting would reach the drafts.
- **One shared draft room of accounting:** every clerk would reach every draft; not chosen,
  accounting keeps one desk per clerk.

## Consequences

- The head of accounting creates a desk for the treasurer before the first run.
- The treasurer and the module's account no longer place or remove objects.

Note (2026-12-07): placing and removing are already gone on `main`.
Note (2026-12-07, later): accepted and built as decided with version 0.4.0. The desk's room is its
end `room`; the caller no longer reads the room of the receivables account. Two more errors cover a
`desk` that is not a readable desk (`agathe.not_a_desk`) and a desk without a visible room
(`agathe.desk_without_room`).
