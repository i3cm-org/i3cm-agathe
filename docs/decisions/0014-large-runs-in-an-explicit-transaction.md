# 0014 — A large fee run is booked in portions, in one explicit transaction of the caller

- Status: accepted
- Date: 2026-12-24
- Note (2026-12-25): 25 memberships per call since 0.7.0, 50 before: on a busy server 50 took two thirds of
  the time a call has
- Amends: [0002](0002-fee-run-books-drafts-in-one-order.md), point 1

## Context

A fee run is booked completely or not at all (0002). Module code has 10 seconds per call, so a run of
some hundred memberships did not fit into one. Kernel 0.13 has explicit transactions: several requests
whose writes become valid together, and module operations that run as requests of one
(`POST /v1/modules/{name}/ops/{op}?transaction=<id>`).

## Decision

1. The caller opens the transaction, calls `run` with `portion: true` in it until it answers `done`, and
   ends it. Each call books the next 25 memberships, as before in the caller's identity and at the
   caller's desk. The button in the view of a fee run does this for every run, small or large.
2. Without `portion`, `run` books the whole run in one call, as before.
3. How far a run is stands in its attribute `bookedUpTo`, which only the transaction sees. The caller
   passes no position, so a repeated call books nothing twice and no position can be passed wrongly.
4. The hook `checkRun` (phase `transaction`) refuses to make a run valid while `bookedUpTo` is set
   (`agathe.run_incomplete`): neither a transaction ended too early nor a portion booked outside a
   transaction leaves a part of a run behind.
5. The status, and the end of the run's task, come with the last portion. Every portion expects the
   versions of the fee classes it books; the end of the transaction checks them and refuses a class
   changed meanwhile, so that one run books one fee per class.
6. `run` holds the fee run before it reads it. A version check alone (0007) would let a second caller book
   all of it in a transaction before the end refuses it.

## Alternatives considered

- **A transaction opened and ended by the module's code:** its end runs within the 10 seconds of the
  call that ends it, with all the checks of `accounting`, so large runs would fail there; an end by the
  route has minutes.
- **A job object and a drone or a schedule that books the portions:** it would book as the module's
  account, with more rights than the treasurer has.
- **Portions valid one by one:** a run that stops half way would leave some members billed and others not.

## Consequences

- From its first portion on the run is locked for everyone else until the transaction ends, is rolled
  back, or reaches its deadline (15 minutes unless the caller asks for more).
- A membership created while the run is being booked may be left out.
- Fee runs lie in the room `agathe`, where the module's account reads them; elsewhere `checkRun` refuses to
  create or change one.
- An error in a portion throws the whole run away, except the temporary conflicts the kernel names; the
  run then stands as planned as before. An end that runs into a lock (`order.retry`) leaves the
  transaction open; the button ends it again, up to five times in all.
- A run holds at most as many objects as a transaction takes (100 000; three per membership).
