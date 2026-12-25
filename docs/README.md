# Documentation of the agathe module

The agathe module (namespace `agathe:`) is a customizing module for "Agathe", a fictitious
association. It links membership fees to accounting: fee classes point to revenue accounts, a fee
run turns the memberships active in a year into draft journal entries, and a daily schedule puts a
task for the treasurer's role on each fee run that is due for booking. It shows how a tenant's own
module builds on modules of others without changing them.

This documentation describes version 0.6.0. It requires `members` 0.3.0 or later, `accounting`
0.5.0 or later and `tasks` 0.7.0-alpha.7 or later, and kernel 0.13.0-alpha.2 or later (`minKernel`); an
older kernel refuses to install the package. `members` 0.3.1 or later and `accounting` 0.5.1 or
later are recommended. What is not built yet is marked **Planned**.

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
