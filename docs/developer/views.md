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

## Planned for kernel 0.12

**Planned:** pages per level as the kernel's frame offers them, and an icon for the module.
