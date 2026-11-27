# i3cm-agathe

A customizing module of i3cm, namespace `agathe:`, for "Agathe", a fictitious
association. It builds on the modules `members` and `accounting`: fee classes point
to revenue accounts, and a fee run turns the active memberships of a year into
journal entries. A schedule reminds the treasurer beforehand with a task.

The package is signed with its own key rather than the i3cm-org key. It shows that
anyone can build their own module and install it, once the operator has registered
that key.

This repository will hold the declarative part of the module (types, aspects, views,
texts) and, later, its code (`ops/`, a WebAssembly component).

## Layout

- `i3cm/module.ts` — module manifest
- `i3cm/types/` — types
- `i3cm/aspects/` — aspects
- `i3cm/i18n/{de,en}.ftl` — texts
- `i3cm/ui/<namespace>.html` — UI templates
- `ops/` — module code (later)

## License

Apache License 2.0, see [LICENSE](LICENSE).
