# i3cm-agathe

Due to limitations in my Claude plan, work on the next milestone is paused: this repo contains the current implementation plus the spec and decisions for the next milestone; its implementation will be delivered soon.

**i3cm brings agentic work to systems of record.** AI agents are fast, flexible and productive.
Business software has to be traceable, true to its data and reliable. i3cm joins the two. Every
change is a transaction and creates a new version, nothing is overwritten, and every state can
be traced and restored. That makes it safe to let agents work directly on the data a business
depends on. The same base scales from one person's knowledge store to replacing an ERP.

**Agents work the way they already do.** Today's agents are at home with Unix tools and file
systems: `ls`, `cat`, `grep`, `find`, editors and pipes. i3cm meets them there instead of
inventing a protocol of their own. The data appears as a file system, and Unix tools read and
write it, with the same rights and the same versioning as the API. Agents need no adapter and no
training on a new interface, so they work at full speed; our current tests confirm this.

**From notes to an application — if you want one.** Agents like to work in plain Markdown files:
notes, decisions, task lists. In i3cm such a working folder is data from the first line — every
file is an object with a type and a history — and it can stay that way: flexible, changed by
agents and people as the work requires. When a way of working has proven itself, it can be
turned into an application with rights, checks and a user interface, while the files remain the
same objects. An existing wiki is brought in with one tool, and a mere pile of documents is
first turned into such a wiki the way agents already do well.

**Quickstart.** One command starts i3cm on your machine: `podman run --rm -it -v $XDG_RUNTIME_DIR/podman/podman.sock:/run/podman.sock ghcr.io/i3cm-org/i3cm-start:<version> up single`. Details, Docker, macOS and Windows, and the start prompts for agents are in [i3cm-start](https://github.com/i3cm-org/i3cm-start) ([start prompts](https://github.com/i3cm-org/i3cm-start/tree/main/prompts)).

**Under heavy development.** i3cm is young and moves fast. Interfaces, data formats and module
contracts are not stable yet, and by design they will change until 1.0. Pin exact versions and
expect breaking changes.

**Built with agentic software engineering.** Agents write most of the code, tests and
documentation. People set the direction, make the decisions and are responsible for the result.
Agents built on other models than the one that wrote a change review it, and every design
decision is recorded.

**Free as a base, open for business.** We believe that base software like this should be free:
it opens up many possibilities and leaves users in control of their own systems. That is why
i3cm is open source under Apache-2.0. We invite everyone to contribute general-purpose modules
as open source too, and we also want specialised software on top of i3cm to be offered under
commercial licenses. Apache-2.0 allows both, and its explicit patent grant protects everyone who
uses or contributes to i3cm.

**Contributions welcome.** Ideas, questions, bug reports and code are all welcome. Topics where
help is especially wanted are collected in the
[Discussions](https://github.com/i3cm-org/i3cm-base/discussions). The
[documentation](https://github.com/i3cm-org/i3cm-base/tree/main/docs) explains the concepts.

**This repository** is the `agathe` module of [i3cm](https://github.com/i3cm-org/i3cm-base).
Modules bring the business functions, such as tasks, documents and mail. The kernel provides
objects, versions, rights and the interfaces for people and agents.

## About this module

A customizing module of i3cm, namespace `agathe:`, for "Agathe", a fictitious association. It links
membership fees to accounting: fee classes point to revenue accounts, and a fee run turns the
memberships active in a year into draft journal entries. From its reminder date on, a planned fee
run carries a task for the treasurer's role, which ends when the run is booked. The module is meant
to be signed with a key of its own, to show that anyone can build and sign their own module.

It requires `base`, `members` (0.6.0 or later), `accounting` (0.9.0 or later) and `tasks`
(0.8.0-alpha.1 or later), and changes none of them. The module itself needs kernel 0.13.0-beta.1 or
later (`minKernel`). This repository holds the declarative part (types, views,
texts) and the code (`ops/`, a WebAssembly component).

## Fee runs at a desk

Accounting 0.5.0 keeps drafts in rooms per desk. A fee run books its drafts in the room of an
accounting desk, in the caller's identity: `run` takes `{"id": "<fee run>", "desk"?: "<desk>"}`.
Without `desk` it uses the one desk the caller can read; with none it refuses with `agathe.no_desk`
(422), with several with `agathe.desk_ambiguous` (422), naming the desks in `params.desks`. The head
of accounting creates the treasurer's desk; the treasurer's profile includes `accounting:clerk`, and
clerk and desk belong together.

## Pages, icons and colour

Beside its views the module declares one page, `setup` ("Revenue accounts of the fee classes"), at
the level of module administration, for holders of `agathe:treasurer`. It lists every fee class with
its revenue account, those without one first, each a link to the object; the account is set in the
views. The page only reads. The server lists the pages a caller may see (`GET /v1/ui/pages`), and
the frame shows `setup` under **Administration** in the tree, to holders of `agathe:treasurer` and
tenant administrators. The server checks every request the page makes. The generic page
for profiles the kernel plans, not in its frame yet, is to offer `agathe:treasurer`.

Both types have a default view with their icon (`@defaultView`), so they show with it in search
hits and mixed lists and link to their view. Each view also names an icon per type it shows
(`icons`), including `members:FeeClass`; inside the view it replaces the type's own one. The files
are in `i3cm/ui/icons/`, drawn in `currentColor` only; the packer carries them in the package. The
icon weight orders an object's icons, highest first: 50 for `agathe:FeeRun`, 10 for
`agathe:FeeClassPosting`, which stands behind the icon of the fee class. The module's first colour
on the scheme's circle is 19 (`color.start`). Marking the states of fee runs and fee classes without
a revenue account waits for classes for states: the kernel's colour scheme names none yet.

## Changes in 0.8.0

- **Deleting a draft of a fee run** works on a kernel that protects references: the module takes the entry out
  of the run, which stays booked ([operations](docs/developer/operations.md#deleting-a-draft-of-a-fee-run)).
- **Deleting a planned fee run that carries its task** works directly, no longer only through `cancel`: the kernel asks
  `delete` on the type the run was created with.
- **Cloning a fee run** gives a planned run without entries, whatever the source had booked
  ([decision 0016](docs/decisions/0016-deleted-drafts-and-cloned-runs.md)).
- **Kernel 0.13.0-beta.1 or later** (`minKernel`) and `members` 0.6.0. `agathe:system` gets `write` on
  `agathe:FeeRun`; no data change.

## Changes in 0.7.0

- **Fees with invoices.** A fee run with `withInvoices` marks its entries as waiting for their invoice
  (`invoiceState: pending` of `accounting`), so that a module that issues invoices takes them over;
  `run` names the entries of members without billing data (`missingDebtor`). Off if empty: runs work as
  before ([operations](docs/developer/operations.md#fees-with-invoices), [decision
  0015](docs/decisions/0015-fees-with-invoices.md)).
- **Smaller portions:** a call with `portion` books 25 memberships instead of 50, which leaves room on a
  busy server. Callers go on until `done`, as before.
- **`accounting` 0.9.0 or later** is required.

## Changes in 0.6.0

- **Fee runs of any size.** A run too large for one call is booked in portions within one explicit
  transaction of the caller, still completely or not at all: `run` takes `portion: true` and answers
  `done`. The button "Book fee run" works this way for every run and shows its progress. Without
  `portion`, `run` books the whole run in one call as before
  ([operations](docs/developer/operations.md#large-runs), [decision
  0014](docs/decisions/0014-large-runs-in-an-explicit-transaction.md)).
- **Fee runs stay in the room `agathe`:** creating or changing one the module's account cannot read is
  refused (`agathe.not_checkable`).
- **New attribute** `bookedUpTo` of `agathe:FeeRun`, empty in every valid state; no data change.
- **Kernel 0.13** (`minKernel` 0.13.0-alpha.2): module operations within a transaction, whose
  expected versions are checked at its end, and hooks of the phase `transaction`. With it come the
  versions of the required modules for kernel 0.13: `members` 0.5.0, `accounting` 0.6.0 and `tasks`
  0.8.0-alpha.1 or later.

## Changes in 0.5.2

A booked fee run stays as the record of its booking: it can no longer be deleted, also not with a
plain delete, and its status can no longer be set back (`agathe.booked_run_stays`, 409), so the same
run is never booked twice. Planned runs are changed, cancelled and deleted as before. The module
still does not check whether another run exists for the same year ([decision
0013](docs/decisions/0013-a-booked-run-stays.md)). Nothing to do at the upgrade, no data change and no change of rights.

## Changes in 0.5.1

- **The module's account ends the task.** `run` still books in the caller's identity, and then, in
  the same order, ends the task of the run as the module's account `agathe:system` (`impersonates:
  ["system"]`): it ends the task's links, detaches a deadline put on it and detaches the task. The
  booking and the end of the task stay all or nothing. From 0.7.0-alpha.12 on `tasks` reserves
  attaching and detaching the task part of a module's object to that module's account and to whoever
  may write the whole object. The module's account passes, and what the caller reads of the task no
  longer matters ([decision
  0012](docs/decisions/0012-the-modules-account-ends-the-task.md)).
- **Rights.** `agathe:system` gets `delete` on `tasks:Task` and `read` and `delete` on
  `tasks:Deadline` in the room `agathe`. `agathe:treasurer` keeps `read` and `write` on `tasks:Task`
  and loses `delete` on it and its right on `tasks:Deadline`.
- **Cancelling a fee run.** The new operation `cancel` deletes a planned fee run in the caller's
  identity and ends its task as the module's account first, in the same order; booked runs are
  refused. Deleting a planned run that carries its task goes through `cancel`; a plain delete of
  such a run needs `delete` on every type it carries.
- **Requirements** unchanged: `tasks` 0.7.0-alpha.7 or later, kernel 0.12.8 or later.

### Upgrading to 0.5.1

Nothing to do by hand and no data change; the kernel applies the changed profiles at the upgrade.

## Changes in 0.5.0

- **The reminder is a task on the fee run.** The daily schedule `remind` no longer creates a task
  object of its own. It attaches the part type `tasks:Task` to each planned fee run whose reminder
  date has come: `subject` "Fee run <year> is due for booking", `status` `open`, `role`
  `agathe:treasurer` (the responsible role, the treasurer's profile) and `dueDate` the run's posting
  date; no assignees. Whoever holds `agathe:treasurer` finds it in the views of open tasks and of
  tasks by role of `tasks`. Booking the run (`run`) detaches the task in the same order: the task
  ends with the booking ([decision 0011](docs/decisions/0011-the-task-is-a-part-of-the-fee-run.md)).
- **Rights.** `agathe:treasurer` reads, writes and deletes (detaches) `tasks:Task` and reads and
  deletes `tasks:Deadline` in the room `agathe`. `agathe:system` no longer includes `tasks:worker`
  and no longer reads carriers: it reads fee runs and reads, creates and writes `tasks:Task` in the
  room `agathe`. Only the module's own account writes the role, as `tasks` requires.
- **Requirements.** `tasks` 0.7.0-alpha.7 or later: from that version only a module's own account
  writes the role of a task on its objects (0.7.0-alpha.6, withdrawn, refused that account too), and
  kernel 0.12.8 or later, which `members` 0.3.2 and `accounting` 0.5.2 need too. The code is built
  against the interface of kernel 0.12.8 (`i3cm:module@0.12.0`). The CI now checks the types against
  the published packages of `members`, `accounting` and `tasks`.

### Upgrading to 0.5.0

Nothing to do by hand. Separate reminder tasks of earlier versions (`origin` `agathe:remind`, in the
room `agathe`) that are still open are cancelled by `remind`, at most 100 per run and only in runs
that attach no task; closed ones stay as they are. Planned fee runs whose reminder date has come get
their task at the next daily run. The module has no upgrade hook: nothing runs at the upgrade that
could hold up the tenant.

## Changes in 0.4.1

The code was built against the interface of kernel 0.12.6 (`i3cm:module@0.11.0`); 0.4.0 was built
against `i3cm:module@0.6.6`. Nothing else changed.

## Upgrading from 0.3

After the tenant moves to kernel 0.12, assign `agathe:treasurer` again (the kernel does not carry it
over), and have the head of accounting create a desk for the treasurer. See
[setting up a tenant](docs/tenant-admin/README.md#moving-a-tenant-to-kernel-012).

## Documentation

The reference documentation is in [docs/](docs/README.md):

- [Architecture](docs/architecture.md) and [decisions](docs/decisions/README.md)
- [Types and filters](docs/developer/types.md), [fee run, reminder and errors](docs/developer/operations.md),
  [interfaces](docs/developer/interfaces.md), [views](docs/developer/views.md)
- [Operating the module](docs/operator/README.md): build, package, signing, installation
- [Setting up a tenant](docs/tenant-admin/README.md): activation, profiles, first steps

## Layout

- `i3cm/module.ts` — module manifest
- `i3cm/types/` — types
- `i3cm/aspects/` — aspects
- `i3cm/i18n/{de,en}.ftl` — texts
- `i3cm/ui/<namespace>.html` — UI templates and the template of the page
- `i3cm/ui/<namespace>.ts` — browser code of the page
- `i3cm/ui/icons/` — icons of the types (SVG)
- `ops/` — module code: `logic/` (testable without the kernel), `component/` (WebAssembly component), `wit/`
- `docs/` — reference documentation

## License

Apache License 2.0, see [LICENSE](LICENSE).
