# Operating the agathe module

## Requirements

- An i3cm instance with kernel 0.12.6 or later (`minKernel` in `i3cm/module.ts`; an older kernel
  refuses to install the package, `module.kernel_too_old`) and the modules `members` (0.3.0 or
  later), `accounting` (0.5.0 or later) and `tasks` installed; `base` is always there.
  `members` 0.3.1 or later and `accounting` 0.5.1 or later, which need kernel 0.12.8, are
  recommended: with them the registrar may rebuild the groups, a tax advisor's access to the chart
  of accounts ends with the last mandate, and several departments, fiscal years or desks can be
  created in one order.
- No settings, no secrets and no services of its own. The module's code runs inside the kernel as a
  WebAssembly component; its schedule runs daily in the kernel.

## Building

The code is a Cargo workspace in `ops/` with two crates:

| Crate | Content |
|---|---|
| `agathe-logic` | the operation and the schedule in plain Rust, written against a small `Host` trait and tested without the kernel |
| `agathe-ops` | the component for the kernel's WIT world `i3cm:module@0.11.0` (`ops/wit/module.wit`); it dispatches by operation name to the logic crate |

```sh
cd ops
cargo test -p agathe-logic
cargo build --release --target wasm32-wasip2 -p agathe-ops
```

The build needs Rust with the target `wasm32-wasip2`. The repository's CI runs the shared push
workflow of i3cm-org on every push (formatting, clippy, build and tests of `ops/`). The type check
against the kernel needs the packages of the required modules and is switched on in CI once they are
published.

`ops/wit/module.wit` is a copy of the kernel's interface file at the kernel version named in its
first line (`i3cm:module@0.11.0`, kernel 0.12.6); it is not edited here. The module calls only
`get`, `query`, `ends` and `order`, whose meaning did not change since the interface it was built
against before (`i3cm:module@0.6.6`). The CI's lint step (`.github/check-wit.sh`) fails unless the
workflow's `kernel-ref` is `v<minKernel>`, the kernel checkout is at that tag, the copy's header
comment names that tag, and the copy from its `package` line on equals `wit/module.wit` of the
kernel at that tag. When `minKernel` rises, update the copy, its header comment and `kernel-ref`
together.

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
the page (`GET /v1/ui/pages`). From kernel 0.12.7 the frame reads that list and shows `setup` under
**Administration** in the tree, to holders of `agathe:treasurer` and tenant administrators. The
frame of kernel 0.12.6 does not read the list: it shows a header button for the page to everyone who
uses the system.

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

The module has no upgrade steps.

When a tenant moves to kernel 0.12, the kernel does not carry over assignments of
`agathe:treasurer`, because it includes `accounting:clerk`; the tenant administrator assigns it
again ([../tenant-admin/README.md](../tenant-admin/README.md#moving-a-tenant-to-kernel-012)). The
head of accounting creates an accounting desk for the treasurer; without one the fee run refuses
with `agathe.no_desk`.
