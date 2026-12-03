# Audit package

**Status: not audited.** This document prepares an independent review. It is not an audit. An implementing agent cannot certify an external audit.

**Project framing:** Private testnet / pre-mainnet audit candidate. Mainnet is not launched. Production use remains blocked pending independent review and explicit release approval.

## Threat model

The reviewer should grade only the consensus column. Research code is out of scope except where a comment claims it is consensus.

| Asset | Adversary | What holds | What does not |
|---|---|---|---|
| Spend soundness | Forged public inputs or a proof with fewer queries | Winterfell `verify` under `proof_options` | A hand-rolled FRI check inside the fold |
| Signature binding | A proof swapped under a valid signature | ML-DSA over `domain \|\| proof \|\| public words`, outside the AIR | NTT or hint checks in `fips204_parts` |
| Supply | A coinbase above `block_reward` | Node subsidy check plus the coinbase flag in the AIR | The paper's printed column |
| Chain | A lighter or replayed tip | Cumulative work, signed announcement, replay of a known id | Eclipse resistance |
| Peers | Many connections from one subnet | Two peers per /24 or /64, two subnets before a foreign tip | Sybil defense against many subnets |
| Parsing | Oversize or truncated frames | 1 MiB blob cap, 10,000 block cap, magic `CYPH1` | A full differential parser review |
| Privacy | An observer of one spend | 8-leaf tree, note encryption | A meaningful anonymity set |

- Adversary can generate blocks, craft proofs, and connect as a peer.
- Adversary cannot break Winterfell FRI under the pinned parameters, Poseidon2, or FIPS 204 as used outside the proof.
- Single-process and small-peer deployments can be eclipsed. No Sybil defense is claimed.
- Depth-3 note tree does not provide a meaningful anonymity set.

## Consensus rules a reviewer should check

- Spend: Winterfell STARK binds note, nullifier, output, fee, height. See `crypto/cip/src/lib.rs` (`CipAir`).
- Coinbase: private spend key; AIR forces `payload == amount_in` when coinbase flag is 1; node checks flag, height, output, and reward. See `node/src/lib.rs` coinbase validation.
- Dilithium: FIPS 204 verification outside the proof. The Dilithium2 user signature and the Dilithium5 envelope both cover `domain || proof bytes || public inputs`, so the STARK proof sits inside the signature. The first lane of the Poseidon2 key commitment is the STARK payload. The signature equations are not in the AIR. See `node/src/lib.rs` (`user_message`, `envelope_message`) and `crypto/cip/src/mldsa.rs`.
- Proof parameters: `verify` rejects any proof whose options differ from `proof_options()` (84 queries, blowup 8, grinding 20).
- Encoding: `pow_prefix` and `block_id` commit to transfers, coinbase, indices, coinbase key and signature.
- Chain selection: cumulative work, not height alone.
- Wire: frame and count caps in `node/src/wire.rs`.
- Note encryption: XChaCha20-Poly1305, fails closed without entropy.
- Handshake: hello carries `NETWORK_ID = b"cypher-testnet-0"`. Mismatch is rejected.
- Announcements: version 1, signature over network id and block id, one block, replay of a known id. A foreign tip requires two distinct subnets. See `docs/PRODUCTION_PATH.md`.

## Known limitations

- No full ML-DSA verification inside the STARK. The verifier is the `fips204` crate. `fips204_parts` is a test module.
- FRI for a spend runs in Winterfell, once per 8-leaf proof. The fold AIR re-executes one projection. `fri_query` checks one native opening. Neither replaces `verify_bytes`.
- `layout.rs` is a depth-20 map. It is not the production AIR.
- Scoring, a /24 cap, and the two-subnet fork rule exist. Discovery, Sybil resistance, and eclipse resistance against many subnets do not.
- Anonymity set is 8 leaves. Capacity is not effective anonymity.
- Equihash(48, 5) at demo difficulty.
- No independent review. This package does not certify one.

## Reproducible checks

```
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace -- --test-threads=1
python3 tests/test_protocol_logic.py
python3 sim/emission.py
```

Deterministic vectors: `spend_public_vector` in `crypto/cip/src/lib.rs`; Poseidon2 known-answer test in `crypto/cip/src/poseidon2.rs`; emission floors in `sim/emission.py`. The frozen split between consensus and research is [docs/CONSENSUS.md](CONSENSUS.md).
