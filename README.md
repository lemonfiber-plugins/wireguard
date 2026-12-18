# WireGuard for lemonfiber

**Routes torrent traffic through your own WireGuard tunnel.**
Without it: Your home IP is visible to every peer.

## What it is

The egress guard of a lemonfiber stack standing in for Gluetun: linuxserver.io's
WireGuard image, which everything torrent-shaped is routed through, and the
adapter that speaks lemonfiber's `network.egress-guard@1` contract for it. The
adapter is built from this repository, and its image is published from every
commit on `main` and from the release train's tag.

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
| secret `private-key` | `WG_PRIVATE_KEY` | This end's private key |
| secret `preshared-key` | `WG_PRESHARED_KEY` | The key shared with the peer, where it asks for one |

The endpoint is an address, never a host name: looking a name up would leave
outside the tunnel. Where your provider gives a name, look it up yourself and
enter the address it answers with.

linuxserver.io's image reads none of these: it brings up a tunnel only from the
configuration files it finds as it starts, so as pinned here no tunnel comes up
and the adapter answers that it is not up.

## What is here

| Path | What it is |
| --- | --- |
| `plugin.toml` | The guard and the adapter in front of it |
| `recordings/`, `conformance/` | What the guard and the adapter answered, recorded |
| `Cargo.toml`, `src/` | The adapter, built on `lemonfiber-adapter-kit` |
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
