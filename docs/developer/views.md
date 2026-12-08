# Views and UI templates

Source: `i3cm/aspects/agathe.ts` and `i3cm/ui/agathe.html`.

| View | Shows |
|---|---|
| `feeRuns` ("Fee runs") | fee runs grouped by year, with year, posting date, reminder date, status, booking text and number of entries; the receivables account and the entries (document number, status) in tabs |
| `feeClasses` ("Fee classes and revenue accounts") | fee classes with name, annual fee and active flag; the revenue account (number, name) in a tab |
| `unassigned` ("Fee classes without revenue account") | fee classes matching `@unassigned`; a fee run stops on those used by a membership active in its year |

UI snippet (`i3cm/ui/agathe.html`): a fee run in `feeRuns` shows status, posting date
and number of entries, and the button "Book fee run", which runs `run` for that fee run.

Texts are available in English and German.

## Page

Declared in `pages` of `i3cm/module.ts`; its body is the template
`<template data-page="agathe" data-name="setup">` in `i3cm/ui/agathe.html`, its title the text
`agathe-page-setup`. The browser code is `i3cm/ui/agathe.ts`.

| Page | Level | `requires` | Component | Reads |
|---|---|---|---|---|
| `setup` | `moduleadmin` | profile `treasurer` | `<agathe-setup>` | the list of `agathe:FeeClassPosting` and the end `revenueAccount` of each |

The page only reads; fee classes without a revenue account come first. Names link to the object in
the frame (`objectHref`), where the revenue account is set. The server of a kernel later than 0.12.0
lists it (`GET /v1/ui/pages`); its frame does not read that list yet and opens only a module's page
`main`.

## Icons

Each view names an icon per type it shows; an object with several types shows the icons side by
side, ordered by the types' icon weight ([types.md](types.md#icon-weights)). The files are in
`i3cm/ui/icons/`.

| View | `icons` |
|---|---|
| `feeRuns` | `agathe:FeeRun` `fee-run.svg` |
| `feeClasses` | `agathe:FeeClassPosting` `fee-class-posting.svg`, `members:FeeClass` `fee-class.svg` |
| `unassigned` | `agathe:FeeClassPosting` `fee-class-posting.svg`, `members:FeeClass` `fee-class.svg` |

The node of each view has an icon of its own, `view-<view>.svg`; the kernel has no field to name it
yet. The files use only the elements and attributes the kernel allows for icons, no references
outside the file, and as colour only `currentColor` and `none`.

## Colour

`color = { start: 19 }` in `i3cm/module.ts`: the module's first colour on the colour circle of the
tenant's scheme. Templates and icons carry no fixed colour values. **Planned:** the states get the
signal classes of the colour scheme once it names them: a fee run `planned` as in progress and
`booked` as done, a fee class without a revenue account as a warning.

Pages, icons on views, icon weights on types and the colour start need a kernel later than 0.12.0:
kernel 0.12.0 has no pages (`pages`, `GET /v1/ui/pages`), its type check refuses `icons` and
`@iconWeight`, and its packer does not take `i3cm/ui/icons/` into the package. This state is
therefore checked and packed only against a kernel that has them.