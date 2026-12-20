# 0009 — The setup page only reads; views name the icons, types carry the weight

- Status: accepted; point 3 amended by [0010](0010-types-bring-a-default-view.md)
- Note (2026-12-16): on kernel 0.12.6 the server lists the page to holders of `agathe:treasurer`;
  its frame does not read that list yet and shows the page as a header button to everyone who uses
  the system. The server checks every request the page makes.
- Note (2026-12-20): from kernel 0.12.7 the frame reads the list and places the pages by level.
- Date: 2026-12-08

## Context

The kernel lets a module declare pages per level of its frame, and the colour scheme brings icons, a
colour per module and classes for states. The treasurer needs one place to see which fee
classes still lack a revenue account; a fee class carries the module's part `FeeClassPosting`, so
one object shows two types.

## Decision

1. One page, `setup`, at the level of module administration, shown to holders of
   `agathe:treasurer`. It lists the fee classes with their revenue accounts, those without one
   first, and links to the objects. It only reads; the account is set in the views.
2. No work page: the treasurer works in the views.
3. Each view names the icon of every type it shows, also for `members:FeeClass`, from the module's
   own files. `FeeRun` weighs 50, `FeeClassPosting` 10, so the posting's icon stands behind the fee
   class's.
4. The module's first colour on the scheme's circle is 19. No fixed colour values; the states get
   classes for states once the colour scheme names them.

## Alternatives considered

- **Setting the revenue account on the page:** a second way to write next to the views.
- **Relying on the icon of `members` for the fee class:** a view names icons only from its own
  package.

## Consequences

- The server lists the page to holders of `agathe:treasurer`; until the frame places pages from
  that list, it shows the page as a header button to everyone (see the note above).
- Icons, icon weights and the colour start number need kernel 0.12.6 or later.
