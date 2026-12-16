# 0010 — Types bring a default view with their icon

- Status: accepted
- Date: 2026-12-16

## Context

Decision [0009](0009-setup-page-only-reads.md) let the views name the icons and gave the types an
icon weight. Kernel 0.12.6 lets a type declare a default view (`@defaultView`): its icon, a
description and the views it opens in. Search hits and mixed lists show objects by their default
view, and the search leaves out types without one unless the caller asks for all types. An icon a
view names for a type replaces the type's own one inside that view. The kernel has no icon for a
view's node.

## Decision

1. `agathe:FeeRun` and `agathe:FeeClassPosting` declare a default view with their icon and the view
   whose entry they are (`feeRuns`, `feeClasses`).
2. The views keep their `icons`, also for `members:FeeClass`.
3. Icon weights stay: 50 for `FeeRun`, 10 for `FeeClassPosting`; the kernel orders icons highest
   first, so the posting's icon stands behind the fee class's (50 in `members`).
4. The icon files for views' nodes are dropped.

## Alternatives considered

- **Icons only on the views:** fee runs would not be found by the search unless the caller asks for
  all types, and would show without an icon in lists.

## Consequences

- Each type needs the text `agathe-<Type>--view-description` in every language that names it.
- The module needs kernel 0.12.6 or later.
