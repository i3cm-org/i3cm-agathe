# Views and UI templates

Source: `i3cm/aspects/agathe.ts` and `i3cm/ui/agathe.html`.

| View | Shows |
|---|---|
| `feeRuns` ("Fee runs") | fee runs grouped by year, with year, posting date, reminder date, status, booking text and number of entries; the receivables account and the entries (document number, status) in tabs |
| `feeClasses` ("Fee classes and revenue accounts") | fee classes with name, annual fee and active flag; the revenue account (number, name) in a tab |
| `unassigned` ("Fee classes without revenue account") | fee classes matching `@unassigned`; a fee run stops on those used by a membership active in its year |

UI snippet (`i3cm/ui/agathe.html`): a fee run in `feeRuns` shows status, posting date
and number of entries, and, unless the run is booked, the button "Book fee run" (`<agathe-run>` in
`i3cm/ui/agathe.ts`). It opens a transaction, runs `run` in portions, showing how many entries are
booked so far, and ends the transaction; on an error, or when the browser leaves the page, it rolls it back
([operations.md](operations.md#large-runs)).

Texts are available in English and German.

## Page

Declared in `pages` of `i3cm/module.ts`; its body is the template
`<template data-page="agathe" data-name="setup">` in `i3cm/ui/agathe.html`, its title the text
`agathe-page-setup`. The browser code is `i3cm/ui/agathe.ts`.

| Page | Level | `requires` | Component | Reads |
|---|---|---|---|---|
| `setup` | `moduleadmin` | profile `treasurer` | `<agathe-setup>` | the list of `agathe:FeeClassPosting` and the end `revenueAccount` of each |

The page only reads; fee classes without a revenue account come first. Names link to the object in
the frame (`objectHref`), where the revenue account is set. The server lists it to holders of the
profile (`GET /v1/ui/pages`), and the frame shows `setup` under **Administration** in the tree, to
holders of `agathe:treasurer` and tenant administrators. The module declares no `work` page, so it
needs no `main`.

## Icons

Each type has a default view (`@defaultView`, [types.md](types.md#icon-weights)) with its icon and
its view; search hits and mixed lists show it, with the description
`agathe-<Type>--view-description`:

| Type | Default view icon | Opens in |
|---|---|---|
| `agathe:FeeRun` | `fee-run.svg` | `feeRuns` |
| `agathe:FeeClassPosting` | `fee-class-posting.svg` | `feeClasses` |

Each view also names an icon per type it shows; inside the view it replaces the type's own one. An
object with several types shows the icons side by side, ordered by the types' icon weight, highest
first. The files are in `i3cm/ui/icons/`; the packer carries them in the package as
`ui/agathe/icons/`.

| View | `icons` |
|---|---|
| `feeRuns` | `agathe:FeeRun` `fee-run.svg` |
| `feeClasses` | `agathe:FeeClassPosting` `fee-class-posting.svg`, `members:FeeClass` `fee-class.svg` |
| `unassigned` | `agathe:FeeClassPosting` `fee-class-posting.svg`, `members:FeeClass` `fee-class.svg` |

A view's node has no icon of its own in the kernel. The files use only the elements and attributes
the kernel allows for icons, no references outside the file, and as colour only `currentColor` and
`none`.

## Colour

`color = { start: 19 }` in `i3cm/module.ts`: the module's first colour on the colour circle of the
tenant's scheme. Templates and icons carry no fixed colour values. **Planned:** the states get
classes for states once the kernel's colour scheme names them (it names none yet): a fee run
`planned` as in progress and `booked` as done, a fee class without a revenue account as a warning.

Pages, default views, icons, icon weights and the colour start number need kernel 0.12.6 or later;
the module as a whole needs kernel 0.13.0-alpha.2 or later (`minKernel` in `i3cm/module.ts`).

## The task of a fee run

A due fee run carries the part type `tasks:Task` ([operations.md](operations.md#reminder)). The
views of `tasks` show it: "Open" and "By role" (role `agathe:treasurer`) to everyone who may read
the task part: holders of `agathe:treasurer`, and holders of `tasks:reader` or `tasks:worker`, whose
rights act from the root room; the views by date show it by its `dueDate`. The module's own views
show the fee run as before. **Planned:** once the kernel knows display kinds (`@displayKind`,
`@displays`), `agathe:FeeRun` declares that it displays `tasks:Task` with the action `run` ("Book
fee run"), so that the row of a fee run in the lists of tasks books it; kernel 0.13.0-alpha.2 does not
know these declarations yet.
