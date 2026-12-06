# 0008 — The treasurer holds a right in a room of another module

- Status: accepted
- Date: 2026-11-28

## Context

The booking part of a fee class lives with the fee class in the room `members`, which belongs to
another module. The treasurer must write it.

## Decision

1. The profile `agathe:treasurer` grants read and write on `agathe:FeeClassPosting` in the room
   `members`.
2. This is allowed because `agathe` requires `members`.

## Consequences

- A module may give rights in rooms of the modules it requires; the treasurer's right ends where the
  part ends.
- The treasurer writes only the part of `agathe`, not the fee class itself.
