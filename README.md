# Cypher-CIP

**Protocol foundation — private by default via a single transparent FRI-STARK.**

**Status: under development.** Private testnet / pre-mainnet audit candidate. Mainnet is not launched. Production use is blocked pending completion of protocol work, independent audit, testnet validation, and explicit release approval. See [docs/STATUS.md](docs/STATUS.md).

**Version: CIP-2026.11** — see [docs/VERSION.md](docs/VERSION.md).

The core of every transfer is one transparent FRI-STARK proof (Poseidon2 over Goldilocks) that collapses four statements into a single circuit: membership in the note tree, nullifier freshness, balance validity, and height binding. No trusted setup. Private inputs stay in the witness. See [docs/PROOF_VISION.md](docs/PROOF_VISION.md) for the exact form all circuit work must follow.

This is the core protocol repo. User-facing clients are [Mask Wallet](https://github.com/Cypheranon-dev/Maskwallet) and [Mask Swap](https://github.com/Cypheranon-dev/Maskswap).

## CIP-2026 targets

See [docs/CIP-2026.md](docs/CIP-2026.md) for the research update:

1. Privacy by default + zero-knowledge compliance (threshold view-key)
2. Quantum-safe Dilithium5 + challenge-window validator recovery
3. Offline / air-gapped / mesh relay of self-contained proofs

## What this builds toward

- Single transparent FRI-STARK spend proofs (four statements, Poseidon2, no trusted setup)
- Memory-efficient shielded transactions that replace heavy Equihash constraints
- Post-quantum signatures (Dilithium5 / ML-DSA-87) as the outer envelope
- Finite emission, GPU-first decentralized mining, and DAO governance
- Private transfers and swaps

## Current implementation

What is implemented, what is missing, and which paper names this tree does not yet implement is in [docs/STATUS.md](docs/STATUS.md). The design document is [docs/whitepaper-v1.4.pdf](docs/whitepaper-v1.4.pdf). The production spend target is locked in [docs/PROOF_VISION.md](docs/PROOF_VISION.md).

## Build

```bash
cargo test --release --workspace -- --test-threads=1
python3 tests/test_protocol_logic.py
python3 sim/emission.py
```

The chain check, including rejects and a heavier-chain replacement:

```bash
cargo test --release -p cypher-node -- --nocapture local_chain
```

Proving is release-mode and takes about half a minute. CI runs the same commands.

## Tree

| Path | Role |
| --- | --- |
| `crypto/cip` | Winterfell spend AIR. Poseidon2 over Goldilocks, width 8. Production path must match the four-statement form in docs/PROOF_VISION.md. |
| `crypto/dilithium` | FIPS 204. Dilithium5 is ML-DSA-87. Dilithium2 is ML-DSA-44. Outer envelope only. |
| `crypto/equihash` | Solves Equihash(48, 5). Starting point for memory optimization; not the long-term spend proof. |
| `node` | Chain process. `cypher-node init` and `cypher-node run` mine, store, and hand blocks to one peer. |
| `sim/` | SHA-256 stand-in for bridge, swap, DAO, oracle, and viewing keys. Emission check for §12. |
| `docs/PROTOCOL.md` | The rules the Rust crates enforce. |
| `docs/PROOF_VISION.md` | The sole production spend proof form. |

## Related repos

- [Mask Wallet](https://github.com/Cypheranon-dev/Maskwallet) — Privacy-first wallet
- [Mask Swap](https://github.com/Cypheranon-dev/Maskswap) — Private swap interface

## Security

Pre-audit. Report a forge, double-spend, or privacy break to Contact@Cypheranon.com. See `SECURITY.md`.

## License

Apache-2.0 or MIT, at your option. See `LICENSE-APACHE-2.0` and `LICENSE-MIT`.

---

Private by default. Provable by choice.
