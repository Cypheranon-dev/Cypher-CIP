# Rule model

A JavaScript checker for the four statements. It is not the Winterfell AIR, not consensus, and not a mainnet release.

`reference/poseidon2.mjs` is width-8 Poseidon2 over Goldilocks with the Plonky3 round constants and the external MDS matrix. The published input `[0, 1, 2, 3, 4, 5, 6, 7]` must permute to the Plonky3 vector, whose first limb is `0x020cf04a1b214d14`.

The checker then:

- builds an 8-leaf Merkle root with that permutation, and rejects a sender key that is not the leaf
- derives a nullifier as Poseidon2 of the key and the note, and rejects a reuse
- rejects a residual that is negative or not a 64-bit integer
- rejects a proof bound to a height other than the tip

Run it with:

```
node --test reference/rule-model.test.mjs
```

ML-DSA still signs outside this checker. The Rust production path is unchanged.
