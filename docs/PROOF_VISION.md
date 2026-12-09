# Proof Vision: Single Transparent FRI-STARK

**Status: production target. All circuit work must map to this form.**

A practical private transfer is proved by a single transparent FRI-STARK that collapses four essential statements into one compact circuit over the Poseidon2 hash in the Goldilocks field. No trusted setup. All private inputs remain in the witness.

## Four statements (one circuit)

1. **Membership**  
   The spending key (or note commitment) is a leaf in the public Merkle root of authorised keys / notes. The path is constrained with Poseidon2 parents.

2. **Nullifier freshness**  
   A one-time nullifier is derived as Poseidon2(sk, rho, domain). The nullifier is public. Reuse is impossible and is rejected by the spent-set check outside the proof.

3. **Balance validity**  
   Residual balance after the transfer is non-negative. The check is a range constraint (target 64-bit). No inflation, no underflow.

4. **Height binding**  
   The proof is bound to the current block height (and associated event digest) via Poseidon2 so it cannot be replayed on another tip.

## Properties

- Transparent FRI (Winterfell). No Powers-of-Tau, no toxic waste.
- Proof size: tens of kilobytes. Verification: low tens of milliseconds.
- Observer sees only the Merkle root, the nullifier, the height binding, and the proof. Sender, receiver and amount stay private by construction.
- Depth-3 is the current production baseline. Larger anonymity sets are future extensions that must preserve the same four-statement form.

## Circuit rules

- Poseidon2 is the only hash inside the production AIR.
- Public inputs are limited to the root, nullifier, height binding (and any minimal fee or fee commitment required for the balance statement).
- Negative tests must exist for each statement: wrong leaf, reused nullifier, negative residual, stale height.
- No additional statements enter the production circuit until they can be expressed as a pure extension of these four.

This form is the sole production spend proof. All new AIR work must reduce to these four statements.
