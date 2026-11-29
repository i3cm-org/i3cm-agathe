# i3cm-agathe

A customizing module of i3cm, namespace `agathe:`, for "Agathe", a fictitious
association. It builds on the modules `members` and `accounting`: fee classes point
to revenue accounts, and a fee run turns the active memberships of a year into
journal entries. A schedule reminds the treasurer beforehand with a task.

The package is meant to be signed with its own key rather than the i3cm-org key, to
show that anyone can build their own module and install it once the operator has
registered that key. Until then it is installed unsigned on development instances.

## Fee run and reminder

- The operation `run` (button "Book fee run") books a planned fee run in one order:
  one draft journal entry per membership active in the run's year, debiting the
  receivables account and crediting the revenue account of the fee class. Fee
  classes with an annual fee of zero are skipped. A fee class without a revenue
  account stops the run before anything is written (`agathe.no_revenue_account`);
  the view "Fee classes without revenue account" lists them. A run is booked once
  (`agathe.already_booked`).
- The daily schedule `remind` runs as the module's account. For each planned fee run
  whose reminder date has come, it creates one task (`origin` `agathe:remind`),
  assigned to whoever created the run, due on the posting date.

## Build

```sh
cd ops && cargo test -p agathe-logic
cargo build --release --target wasm32-wasip2 -p agathe-ops
```

## Layout

- `i3cm/module.ts` — module manifest
- `i3cm/types/` — types
- `i3cm/aspects/` — aspects
- `i3cm/i18n/{de,en}.ftl` — texts
- `i3cm/ui/<namespace>.html` — UI templates
- `ops/` — module code: `logic/` (testable without the kernel), `component/` (WebAssembly component), `wit/`

## License

Apache License 2.0, see [LICENSE](LICENSE).
