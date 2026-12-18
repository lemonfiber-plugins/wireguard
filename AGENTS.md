# AGENTS.md — lemonfiber-plugins/wireguard

> **Start at the roadmap and board on [lemonfiber.app](https://lemonfiber.app),
> rendered from the report of where every unreleased version stands. Then the
> rules** every repository shares:
> [working in the repositories](https://github.com/lemonfiber/spec/blob/main/50-governance/working-in-the-repositories.md)
> and [the rules for agents](https://github.com/lemonfiber/spec/blob/main/50-governance/ai-contributors.md).
> This file holds only what is true of this repository.

## What this repo is

WireGuard as a first-party lemonfiber plugin: `plugin.toml` and the adapter that
speaks the `network.egress-guard@1` contract in front of a WireGuard guard. The
guard runs no control server, so the adapter runs inside the guard's network
namespace (`network = { fronted = true }`) and reads the tunnel's interface there
(`ARCH-R920`). The adapter is the Rust crate at the root, built on
`lemonfiber-adapter-kit` from the core at the commit `Cargo.toml` pins, into the
image the `Dockerfile` builds. `release.yml` publishes that image from every
commit on `main` and from the train's tag. `plugin.toml` runs
`ghcr.io/lemonfiber/wireguard`, built by `lemonfiber/lemonfiber-wireguard`, as
the guard, with the egress guard's shape, and the adapter inside it at the
digest its last published image has. The
[bundle contract](https://github.com/lemonfiber/spec/blob/main/20-architecture/contracts/bundle.md)
says how the catalogue pins this repository and how lemonfiber carries it.

## The rules you cannot break

- **The plugin id is the service's id** (`ARCH-R266`). The container, the
  configuration directory, the settings and the journal keep their names.
- **The guard is the service `wireguard`.** It speaks no contract. The adapter
  fronts it from inside its network namespace, publishes nothing itself and holds
  no privilege.
- **`up` is the tunnel's interface, read in the guard's namespace.** It is `true`
  only where `wg0` is listed in `/proc/net/dev` and the bytes it received grew
  within the last 210 seconds: WireGuard's reject-after time of 180, the
  persistent keepalive of 25 and the rekey timeout of 5. The counters are read
  every 5 seconds and at each question. A counter first read, or read lower than
  before, says nothing of when it grew.
- **`forwarded` answers none and `secure` answers at once** (`ARCH-R357`): the
  guard forwards no port and runs no control server to hold to a credential.
- **Every service declares `reaches` and `asks_for`** (`ARCH-R270`).
- **No Python here.** The reader is spec's `first-party-plugin` workflow's.
- **No `unwrap`, `expect`, `panic` or indexing** outside tests. The lints in
  `Cargo.toml` are the core's.
- **The core's crates move with the train.** The `rev` in `Cargo.toml` is the
  core commit `targets.toml` names, the same for every `lemonfiber-*` crate.
- **The adapter's releases are read from `plugin.toml`**, their one home:
  `build.rs` writes `RELEASES` from the `tag` and `digest` of the service an
  adapter service `fronts`, and none where no service fronts another. Moving the
  guard's digest moves its `tag` with it in the same change.
