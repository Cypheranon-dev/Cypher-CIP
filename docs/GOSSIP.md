# Gossip and peer scoring

**Status: partial. Not a public gossip network.**

## Implemented

- Hello with network identifier.
- Work-based block sync.
- Announcement: version 1, network id, signature over `network id || block id`, exactly one block, 1 MiB cap.
- `serve_one` applies a valid announcement with `ingest_announce` (`append` or `consider`).
- Replay: a block id already on the chain is rejected.
- Peer score: `note_good` increments (cap 100), `note_bad` decrements by 5.
- Ban threshold: score below -10. `broadcast` does not dial a banned peer.
- Connection cap: 32 peers.
- Diversity cap: at most 2 configured peers in one IPv4 /24 or IPv6 /64.
- Foreign tip: `consider` from the network requires 2 distinct subnets. A one-subnet peer set cannot install a fork. This is not eclipse resistance.

## Not implemented

- Peer discovery or bootstrap.
- Eclipse resistance. Two subnets are required before a foreign tip is considered. An attacker who can use many subnets is not stopped.
- Sybil defense beyond the score (no identity cost).
- Bandwidth or proof-verification rate limits.

## Threat model

An attacker who can create many peers can still eclipse a node. The score and cap slow this but do not prevent it. A public network requires identity cost or diversity rules that are not present.

## Owner decision

Public gossip with Sybil/eclipse defense is not yet a launch property. The current deployment is a private/static-peer testnet.
