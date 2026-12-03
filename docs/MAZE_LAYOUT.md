# Custom circuit layout

**The bypass pathway does not verify. Blockers 1–4 are not closed. Mainnet is not launched.**

`maze_layout` is a Winterfell AIR with one trace width and five candidate pathways. The constraints accept only the route the protocol can actually stand behind.

| Pathway | Path | Depth | Peers / subnet | Bypass | Constraint result |
| --- | --- | --- | --- | --- | --- |
| Honest binder | 1 | 3 | 2 | 0 | Satisfied. Proved and verified under `proof_options()`. |
| Bypass flags | 1 | 3 | 2 | 1 | Rejected. `bypass` must be 0. |
| Depth shortcut | 1 | 4 | 2 | 0 | Rejected. Depth column must be 3. |
| Drop the peer cap | 1 | 3 | 32 | 0 | Rejected. Cap column must be 2. |
| Unknown route | 2 | 3 | 2 | 0 | Rejected. Path id must be 1. |

Public inputs are one public-key commitment lane and one fold commitment lane. They bind those commitments. They do not contain signature equations, a FRI transcript, a gossip graph, or a depth-4 Merkle path.

## What the accepting columns mean

| Column | Bound value | What it is not |
| --- | --- | --- |
| `pk` | Caller-supplied commitment lane | FIPS 204 verification |
| `fold` | Caller-supplied fold lane | A recursive verifier |
| `peers` | 2 | Eclipse or Sybil defense |
| `depth` | 3 | A 16-leaf production tree |
| `bypass` | 0 | A switch that disables a blocker |

## Convenient path

Keep production on this route: Dilithium checked outside the proof, each spend verified natively, static peers with the /24 cap, depth-3 Poseidon membership. A layout that pretends the other four pathways are done is unsatisfiable in this AIR.
