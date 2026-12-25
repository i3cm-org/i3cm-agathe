# Operating the agathe module

## Requirements

- An i3cm instance with kernel 0.13.0-beta.1 or later (`minKernel` in `i3cm/module.ts`). Kernels
  0.12.2 to 0.13.0-alpha.1 cannot read a pre-release there and refuse the package with
  `module.bad_part`.
- The modules `members` (0.6.0 or later), `accounting` (0.9.0 or later) and `tasks` (0.8.0-alpha.1
  or later), the versions for kernel 0.13; `base` is always there. The kernel does not check the
  versions of required modules: install recent enough ones first. `accounting` 0.10.0 and later need
  kernel 0.13.0-alpha.3: update the kernel before installing it, an older kernel does not start with it.
- No settings, no secrets and no services of its own. The module's code runs inside the kernel as a
  WebAssembly component; its schedule runs daily in the kernel.

## Building

The code is a Cargo workspace in `ops/` with two crates:

| Crate | Content |
|---|---|
| `agathe-logic` | the operations and the schedule in plain Rust, written against a small `Host` trait and tested without the kernel |
| `agathe-ops` | the component for the kernel's WIT world `i3cm:module@0.13.0` (`ops/wit/module.wit`); it dispatches by operation name to the logic crate |

```sh
cd ops
cargo test -p agathe-logic
cargo build --release --target wasm32-wasip2 -p agathe-ops
```

The build needs Rust with the target `wasm32-wasip2`. The repository's CI runs the shared push
workflow of i3cm-org on every push (formatting, the type check, clippy, build and tests of `ops/`).
The type check runs against the kernel at `kernel-ref` with the published packages of `members`
0.5.1, `accounting` 0.11.0 and `tasks` 0.8.0-alpha.2 (`module-deps` in `.github/workflows/ci.yml`,
each with its SHA-256).

`ops/wit/module.wit` is a copy of the kernel's interface file at the kernel version named in its
first line (`i3cm:module@0.13.0`, kernel 0.13.0-alpha.2); it is not edited here. The module calls only
`get`, `query`, `order`, `may` (for `write` only), `blockers` and `impersonate` (only in `run`, `cancel` and the
hooks, for the carrier `system`). It relies on kernel 0.13.0-alpha.2 for one thing: the
`expectVersions` of an `order` inside the caller's transaction are checked at its end. The CI's lint step
(`.github/check-wit.sh`) fails unless the workflow's `kernel-ref` is `v<minKernel>`, the kernel
checkout is at that tag, the copy's header comment names that tag, and the copy from its `package`
line on equals `wit/module.wit` of the kernel at that tag. When `minKernel` rises, update the copy,
its header comment and `kernel-ref` together.

## Package

The type check and the package need the modules `agathe` builds on, given with `--module` as a
checkout, a package or a registry entry:

```sh
KERNEL=<checkout of i3cm-base>
(cd $KERNEL/tools/typecat && npm ci)        # once
node $KERNEL/tools/typecat/typecat.mjs check $KERNEL/types --module . \
     --module <members> --module <accounting> --module <tasks>
node $KERNEL/tools/typecat/pack.mjs $KERNEL/types . \
     --wasm ops/target/wasm32-wasip2/release/agathe_ops.wasm --version <version> --out dist \
     --module <members> --module <accounting> --module <tasks> [--key <signing key>]
```

The package holds the browser code of the page (`ui/agathe/`) and the checked icons of
`i3cm/ui/icons/` (`ui/agathe/icons/`, served under `/v1/ui/modules/agathe/icons/`). The server lists
the page (`GET /v1/ui/pages`), and the frame shows `setup` under **Administration** in the tree, to
holders of `agathe:treasurer` and tenant administrators.

## Signing and trust

`agathe` is meant to be signed with a key of its own, not with the key of the i3cm-org modules. The
key pair is made with `pack.mjs keygen`; the private key belongs in no repository, the public key will
be published with the module.

An operator installs a package signed this way after adding its public key to the instance's
trusted keys (`--trusted` on `i3cm-server module install`, `I3CM_TRUSTED_KEYS` or
`I3CM_TRUSTED_KEYS_FILE`). The installer refuses a package whose signature matches none of the
trusted keys; only an instance started with `I3CM_ALLOW_DEVELOPMENT` also installs a package
without a signature or signed by an unknown key, with a warning.

Releases so far are not signed: until the module's own key is set up, its packages are installed
only on development instances. **Planned:** releases are signed with the module's own key, and the
module's author keeps a signed list of its releases in addition; a tenant trusts that list by
adding its certificate. The package signature stays. See
*Packaging and signing* in the kernel's
[module documentation](https://github.com/i3cm-org/i3cm-base/blob/main/docs/developer/modules.md)
for making a key and signing a package.

## Installing

From the directory of the instance's compose files (in the kernel's `deploy/`), with the package
and its signature file `agathe-<version>.tar.gz.sig` side by side:

```sh
docker compose -f deploy/compose.yaml run --rm server module install agathe-<version>.tar.gz
```

Install `members`, `accounting` and `tasks` first. See the kernel's
[operator documentation](https://github.com/i3cm-org/i3cm-base/blob/main/docs/operator/README.md)
for trusted keys, development instances, module sync and upgrades. A tenant administrator then
activates the module per tenant ([../tenant-admin/README.md](../tenant-admin/README.md)).

## Upgrades

The module has no upgrade hook and no upgrade steps to run by hand.

**To 0.5.0:** install `tasks` 0.7.0-alpha.7 or later first, on kernel 0.12.8 or later. The reminder
then attaches `tasks:Task` to the fee runs instead of creating tasks of its own. The separate
reminder tasks of earlier versions (`origin` `agathe:remind`) that are still open are cancelled by
the daily schedule `remind`, at most 100 per run, in runs that attach no task and in an order of
their own; nothing runs at the upgrade itself, so the upgrade cannot hold up a tenant. The profile
`agathe:system` no longer includes `tasks:worker`: the module's account reaches only tasks in the
room `agathe`.

**To 0.5.1:** no data change. Only the profiles change: `agathe:system` gets `delete` on
`tasks:Task` and `read` and `delete` on `tasks:Deadline` in the room `agathe`, `agathe:treasurer`
loses `delete` on `tasks:Task` and its right on `tasks:Deadline`, and `run` ends the task as the
module's account (`impersonates: ["system"]`), as does the new operation `cancel`. Works with
`tasks` 0.7.0-alpha.7 and later. From 0.7.0-alpha.12 on `tasks` reserves attaching and detaching the
task part of a module's object to that module's account and to whoever may write the whole object;
the module's account passes.

**To 0.5.2:** no data change and no change of rights; a new hook refuses to
delete booked fee runs or to set them back.

**To 0.6.0:** kernel 0.13.0-alpha.2 or later first (0.13.0-alpha.1 refuses the package), then
`members` 0.5.0, `accounting` 0.6.0 and `tasks` 0.8.0-alpha.1 or later. No change of rights;
`agathe:FeeRun` gets the attribute `bookedUpTo`, empty in every valid state. Programs that book large fee runs switch to
[portions](../developer/operations.md#large-runs); calls without `portion` work as before.

**To 0.7.0:** `accounting` 0.9.0 or later first. No change of rights; `agathe:FeeRun` gets the optional
attribute `withInvoices`; no data change.

**To 0.8.0:** together with the kernel, right after it reaches 0.13.0-beta.1, and `members` 0.6.0 first. On that
kernel 0.7.0 still books fee runs, but a draft of a fee run cannot be deleted (`object.referenced`), and a
clone of a fee run fails or is wrong. `agathe:system` gets `write` on `agathe:FeeRun`; no data change.

When a tenant moves to kernel 0.12, the kernel does not carry over assignments of
`agathe:treasurer`, because it includes `accounting:clerk`; the tenant administrator assigns it
again ([../tenant-admin/README.md](../tenant-admin/README.md#moving-a-tenant-to-kernel-012)). The
head of accounting creates an accounting desk for the treasurer; without one the fee run refuses
with `agathe.no_desk`.
