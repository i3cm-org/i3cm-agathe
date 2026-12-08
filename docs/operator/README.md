# Operating the agathe module

## Requirements

- An i3cm instance (kernel 0.12) with the modules `members` (0.3.0 or later), `accounting` (0.4.0 or
  later) and `tasks` installed; `base` is always there. This version needs kernel 0.12 with
  assignments as objects (`base:Assignment`), placement rules (`placements`), `assign` on profiles
  and rights without a room in profiles; kernel 0.12 candidates without them refuse the module.
- No settings, no secrets and no services of its own. The module's code runs inside the kernel as a
  WebAssembly component; its schedule runs daily in the kernel.

## Building

The code is a Cargo workspace in `ops/` with two crates:

| Crate | Content |
|---|---|
| `agathe-logic` | the operation and the schedule in plain Rust, written against a small `Host` trait and tested without the kernel |
| `agathe-ops` | the component for the kernel's WIT world `i3cm:module` (`ops/wit/module.wit`); it dispatches by operation name to the logic crate |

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
first line; it is not edited here.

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

The package holds the browser code of the page (`ui/agathe/`) and the icons (`i3cm/ui/icons/`,
served as `ui/icons/`). Pages, icons on views, icon weights on types and the colour start need a
kernel later than 0.12.0: kernel 0.12.0 has no pages (`pages`, `GET /v1/ui/pages`), its type check
refuses `icons` and `@iconWeight`, and its packer does not take `i3cm/ui/icons/` into the package.
This state is therefore checked and packed only against a kernel that has them. The server of such a
kernel lists the pages (`GET /v1/ui/pages`); its frame opens only a module's page `main`.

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
