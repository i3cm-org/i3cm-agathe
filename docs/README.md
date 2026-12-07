# Documentation of the agathe module

The agathe module (namespace `agathe:`) is a customizing module for "Agathe", a fictitious
association. It links membership fees to accounting: fee classes point to revenue accounts, a fee
run turns the memberships active in a year into draft journal entries, and a daily schedule reminds
whoever planned a fee run with a task. It shows how a tenant's own module builds on modules of
others without changing them.

This documentation describes version 0.4.0 (last release v0.3.0). It requires `members` 0.3.0 and
`accounting` 0.4.0. This version needs kernel 0.12 with assignments as objects (`base:Assignment`),
placement rules (`placements`), `assign` on profiles and rights without a room in profiles; kernel
0.12 candidates without them refuse the module. What is not built yet is marked **Planned**.

| You want to | Read |
|---|---|
| Understand how the module is built | [architecture.md](architecture.md), then [decisions/](decisions/README.md) for why |
| Look up types, filters and views | [developer/types.md](developer/types.md), [developer/views.md](developer/views.md) |
| Look up the fee run, the reminder and errors | [developer/operations.md](developer/operations.md) |
| See how it uses the modules it builds on | [developer/interfaces.md](developer/interfaces.md) |
| Build, sign and install the package | [operator/README.md](operator/README.md) |
| Set up a tenant: activation, profiles, first steps | [tenant-admin/README.md](tenant-admin/README.md) |

Texts are available in English and German. The kernel's own documentation explains the concepts used
here: see the [i3cm-base documentation](https://github.com/i3cm-org/i3cm-base/tree/main/docs).
