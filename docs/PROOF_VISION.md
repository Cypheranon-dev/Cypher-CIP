# Target Proof Vision: Single Transparent FRI-STARK

**Status: design target for next circuit revision.**

The production spend proof must collapse four statements into one transparent FRI-STARK over Poseidon2 (Goldilocks field, width 8). No trusted setup. Private inputs stay in the witness.

## Four statements (one circuit)

1. **Miner-set / note-tree membership**  
   Sender key (or note commitment) is a leaf in the public Merkle root of authorised keys / notes. Path is constrained via Poseidon2 parents.

2. **Nullifier freshness**  
   One-time nullifier = Poseidon2(sk, rho, domain). Reuse is impossible; the nullifier is public and checked against the spent set by the node.

3. **Balance validity**  
   amount_in = amount_out + fee, each range-checked (currently 32-bit; target 64-bit where safe). No inflation, no negative residual.

4. **Block-height / event binding**  
   Proof is bound to current height, previous block id, payload and fee via Poseidon2 event digest. Prevents replay across tips.

## Properties

- Transparent FRI (Winterfell or equivalent). No Powers-of-Tau, no toxic waste.
- Proof size target: tens of KB. Verification: low tens of milliseconds.
- All private data (sk, rho, amounts, path) remain witness-only. Observer sees only root, nullifier, height binding and the proof.
- Current depth-3 production path is the baseline; depth-4 and padded variants are research extensions (see DEPTH4.md).
- Outer Dilithium5 envelope remains outside the STARK for now (in-circuit verification is a blocker).

## Next steps for this repo

- Align CipAir public inputs and assertions exactly to the four statements above.
- Keep Poseidon2 as the sole hash; remove any residual non-Poseidon paths from the production AIR.
- Document exact FRI query count, grinding and extension degree that match proof_options().
- Add negative tests for each of the four statements (wrong leaf, reused nullifier, amount overflow, stale height).
- Update STATUS.md once the production path enforces the four-statement form.

This vision supersedes ad-hoc circuit fragments. All new AIR work must map to these four statements.
