# WireGuard for lemonfiber

**Routes torrent traffic through your own WireGuard tunnel and blocks it if the tunnel drops.**
Without it: Your home IP is visible to every peer.

## How lemonfiber carries it

The default bundle in
[lemonfiber-plugins](https://github.com/lemonfiber/lemonfiber-plugins) pins this
repository by a revision and the digests of its manifest and its tree, and
lemonfiber compiles that tree in. `plugin.toml` runs WireGuard from
linuxserver.io's image, named by its digest. The adapter that speaks lemonfiber's
`network.egress-guard@1` contract in front of it is built from this repository,
and its image is published from every commit on `main` and from the release
train's tag; `plugin.toml` does not run it yet. The catalogue's pin moves by a
reviewed pull request.

The guard runs no control server, so nothing answers whether its tunnel is up. The
adapter is built to run inside the guard's network namespace, with no privilege of
its own, and to read the tunnel's interface there: the tunnel is up only where `wg0` exists
and the bytes it received grew within the last 210 seconds, WireGuard's
reject-after time of 180 seconds, the persistent keepalive of 25 and the rekey
timeout of 5. It forwards no port.

## What is here

| Path | What it is |
| --- | --- |
| `plugin.toml` | The part's manifest |
| `Cargo.toml`, `src/` | The adapter, built on `lemonfiber-adapter-kit` |
| `Dockerfile` | The adapter's image |
| `targets.toml` | The lemonfiber its checks run against |
| `proofs.json` | What those checks said, committed |

## Checks

The plugin verdict is one job of spec's
[`first-party-plugin`](https://github.com/lemonfiber/spec/blob/main/.github/workflows/first-party-plugin.yml)
workflow: the manifest as the lemonfiber `targets.toml` names reads it and every
pinned digest. `rust.yml` holds the adapter to its
format, lints, tests, every line covered and its dependency policy. This repository
holds no Python of its own. `just ci` runs the gates that need nothing but this tree.

## Licence

The data in this repository is under the licence in `LICENSE`. WireGuard is under
GPL-2.0 and is not distributed here: this repository names an image, it does not
contain one.
