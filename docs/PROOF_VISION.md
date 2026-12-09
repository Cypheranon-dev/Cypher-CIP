# Proof Vision: Single Transparent FRI-STARK

**Status: production target. All circuit work must map to this form.**

A practical private transfer is proved by a single transparent FRI-STARK that collapses four essential statements into one compact circuit using BLAKE3 for mature post-quantum collision resistance. No trusted setup. All private inputs remain in the witness.

Reference implementation (executable specification + unit tests): `crypto/cip/src/state_transition.rs`.

## Four statements (one circuit)

1. **Membership**  
   The spending key (or note commitment) is a leaf in the public Merkle root of authorised keys / notes. The path is constrained with BLAKE3 parents.

2. **Nullifier freshness**  
   A one-time nullifier is derived as BLAKE3(sender_secret || block_height). The nullifier is public. Reuse is impossible and is rejected by the spent-set check outside the proof.

3. **Balance validity**  
   Residual balance after the transfer is non-negative. The check is a 64-bit range constraint. No inflation, no underflow.

4. **Height binding**  
   The proof is bound to the current block height so it cannot be replayed on another tip.

## Properties

- Transparent FRI (Winterfell). No Powers-of-Tau, no toxic waste.
- Proof size: tens of kilobytes. Verification: low tens of milliseconds.
- Observer sees only the Merkle root, the nullifier, the height binding, and the proof. Sender, receiver and amount stay private by construction.
- Depth-3 is the current production baseline. Larger anonymity sets are future extensions that must preserve the same four-statement form.

## Circuit rules

- BLAKE3 is the hash used for membership, nullifier, and binding inside the production AIR.
- Public inputs are limited to the root, nullifier, and height binding.
- Negative tests must exist for each statement: wrong leaf, reused nullifier, negative residual, stale height.
- No additional statements enter the production circuit until they can be expressed as a pure extension of these four.

This form is the sole production spend proof. All new AIR work must reduce to these four statements.
