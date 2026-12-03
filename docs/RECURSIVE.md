# Recursive STARKs

## Now

`crypto/cip/src/aggregate.rs` verifies each spend proof and folds the verified public digests into one Poseidon2 commitment (`DOM_AGG = 16`).

- `aggregate(&[SpendRef])` rejects an empty set and any proof that fails `verify_bytes`.
- `commit_publics` recomputes the commitment.
- A block can carry the aggregate commitment. The node checks it once.
- `RecursiveAir` re-executes that Poseidon2 absorb and one FRI projection: `folded = e0 + α·e1 + α²·e2 + α³·e3`. The projection is the inner statement from `fri_minimal`. It is not a FRI query phase.

## Later

A Winterfell verifier circuit that proves "these N spend proofs verified" inside one STARK. That would re-execute `CipAir`, FRI queries, Merkle openings, and the remainder. None of that is in this tree. Each spend is still verified natively.

## Minimal FRI prototype

See docs/FRI_MINIMAL.md and `crypto/cip/src/fri_minimal.rs`. Research only. Not a recursive verifier.

