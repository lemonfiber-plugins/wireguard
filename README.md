# WireGuard for lemonfiber

**Routes torrent traffic through your own WireGuard tunnel and blocks it if the tunnel drops.**
Without it: Your home IP is visible to every peer.

## What it is

The egress guard of a lemonfiber stack standing in for Gluetun:
[`lemonfiber/lemonfiber-wireguard`](https://github.com/lemonfiber/lemonfiber-wireguard)'s
image, linuxserver.io's WireGuard writing its tunnel and a kill switch as it
starts, which everything torrent-shaped is routed through, and the adapter
that speaks lemonfiber's `network.egress-guard@1` contract for it. The adapter
is built from this repository, and its image is published from every commit on
`main` and from the release train's tag.

The guard runs no control server, so nothing answers whether its tunnel is up. The
adapter runs inside the guard's network namespace (`network = { fronted = true }`),
with no privilege of its own, and reads the tunnel's interface there: the tunnel
is up only where `wg0` exists and the bytes it received grew within the last 210
seconds, WireGuard's reject-after time of 180 seconds, the persistent keepalive of
25 and the rekey timeout of 5. It forwards no port.

## What it is handed

| Setting or secret | Variable | What it is |
| --- | --- | --- |
| `wireguard:address` | `WG_ADDRESS` | This end's addresses inside the tunnel, comma-separated, each with its prefix length |
| `wireguard:peer-key` | `WG_PEER_PUBLIC_KEY` | The peer's public key |
| `wireguard:endpoint` | `WG_ENDPOINT` | The peer's address and port: `203.0.113.7:51820`, or `[2001:db8::7]:51820` |
| `wireguard:dns` | `WG_DNS` | The resolvers to ask, through the tunnel |
| `wireguard:allowed-ips` | `WG_ALLOWED_IPS` | What goes through the tunnel; everything, `0.0.0.0/0, ::/0`, unless it says otherwise |
| `wireguard:preshared` | `WG_PRESHARED` | `on` where your provider gave you a preshared key; `off`, the default, otherwise |
| secret `private-key` | `WG_PRIVATE_KEY` | This end's private key |
| secret `preshared-key` | `WG_PRESHARED_KEY` | The key shared with the peer, asked for only while `wireguard:preshared` is `on` |

The endpoint is an address, never a host name: looking a name up would leave
outside the tunnel. Where your provider gives a name, look it up yourself and
enter the address it answers with.

A preshared key is a second secret some providers give beside the peer's public
key, held by both ends. Leave `wireguard:preshared` off unless your provider gave
you one. The image does not read `WG_PRESHARED`: it only decides whether the key
is asked for.

The image refuses everything leaving the guard's network namespace but through
the tunnel before it brings the tunnel up, and keeps refusing it where the tunnel
fails or goes away, so nothing routed through the guard leaves outside it. Where
something it needs is missing or not in the shape expected, it writes no tunnel,
says which, and the kill switch stays.

The manifest names `/etc/lemonfiber/last-rules` as the file the image runs after its
own rules. lemonfiber writes it and starts the guard's network closed: until those
rules have run, no packet from that network lives beyond this machine, whatever else
runs in it.

This machine itself can be reached from there meanwhile. Where a resolver runs on it,
such as Pi-hole, a container you put in that network yourself can have names asked
through it, outside the VPN, for as long as the guard is starting. The services
lemonfiber runs in there start only after the guard has closed the network, so none of
them asks it anything; start a container of your own only once the guard is healthy.

## What is here

| Path | What it is |
| --- | --- |
| `plugin.toml` | The guard and the adapter in front of it |
| `recordings/`, `conformance/` | What the guard and the adapter answered, recorded |
| `Cargo.toml`, `src/` | The adapter, built on `lemonfiber-adapter-kit` |
| `tests/` | What holds the recordings to the judge the core reads them with, the manifest to the pinned core, and the core crates to the commit `targets.toml` names |
| `Dockerfile` | The adapter's image |
| `targets.toml` | The lemonfiber its checks run against |
| `proofs.json` | What those checks said, committed |

## Checks

The plugin verdict is one job of spec's
[`first-party-plugin`](https://github.com/lemonfiber/spec/blob/main/.github/workflows/first-party-plugin.yml)
workflow: the manifest as the lemonfiber `targets.toml` names reads it, every
proof against its recording, and every pinned digest. `rust.yml` holds the adapter to its
format, lints, tests, every line covered and its dependency policy. This repository
holds no Python of its own. `just ci` runs the gates that need nothing but this tree.

## Licence

The data in this repository is under the licence in `LICENSE`. WireGuard is under
GPL-2.0 and is not distributed here.
