# Status

**Under development.** Private testnet / pre-mainnet audit candidate. Mainnet is not launched. Production use is blocked pending completion of protocol work, independent security audits, testnet validation, and explicit release approval.

A module is not landed until the production path calls it and a production-path test passes.

## Core idea

Every transfer is proved by a single transparent FRI-STARK that collapses four statements (membership, nullifier freshness, balance validity, height binding) into one circuit over Poseidon2 in the Goldilocks field. No trusted setup. Private inputs stay in the witness. Post-quantum signatures wrap the proof as an outer envelope. See docs/PROOF_VISION.md.

## Current progress

| Area | State |
| --- | --- |
| Spend proof | Working at the current tree depth (depth-3 Poseidon2 path). Aligns with the four-statement target in docs/PROOF_VISION.md. Production path is fixed-depth and must remain a pure instance of that form. |
| Fold | Poseidon2 absorb re-executed in the fold AIR, up to five digests, plus one FRI projection `e0 + α·e1 + α²·e2 + α³·e3`. `fri_query` checks one native Merkle opening bound to the root and `α`. Not a FRI query phase and not a recursive spend proof. Each spend is still verified natively. |
| Membership gadget | Production `CipAir` constrains a depth-3 Poseidon path (`boundaries` + `parent`). `padded_path` is a separate linear mux and is not that path. See docs/DEPTH4.md. |
| Lite routing AIR | Degree-2 selector routing, 8 levels. Not Poseidon2. Not the production spend. See docs/LITE.md. |
| Rule model | `reference/poseidon2.mjs` checks width-8 Poseidon2 against the Plonky3 Goldilocks vector, then an 8-leaf path and a nullifier. Not the Winterfell AIR. Not consensus. See docs/RULE_MODEL.md. |
| Network | Private-testnet announcements: version, network id, signature over network id and block id, one block, replay of a known id, then `append` or `consider`. Configured peers are capped at two per IPv4 /24 or IPv6 /64. A foreign tip requires two distinct subnets. Banned peers are not dialed. No peer discovery and no Sybil defense. The subnet quorum is not eclipse resistance. |
| Encryption | Authenticated encryption on notes. |
| Audit | None. Candidate status only. |

## Blockers

These are under development. Closing them is required before any mainnet consideration.

1. **In-circuit signature verification.** The node verifies ML-DSA with the FIPS 204 crate, outside the proof. Native NTT, SampleInBall, UseHint, and the infinity-norm bound are in `crypto/dilithium/src/fips204_parts.rs` and are tested. They are not a Goldilocks AIR, and they do not replace the crate verifier. The spend circuit still does not implement those equations.
2. **Recursive verification.** The fold AIR re-executes a Poseidon2 absorb and one FRI projection. `fri_query` checks one Merkle opening whose index is bound to the layer root and `α`. It does not re-execute `CipAir`, the remaining FRI queries, or the remainder. The node still verifies each spend natively.
3. **Network defenses.** A fork is accepted only when configured peers span two subnets. One subnet cannot install a foreign tip. Discovery, Sybil resistance, and eclipse resistance against an attacker with many subnets are not finished. See docs/PRODUCTION_PATH.md.
4. **Larger anonymity set.** Production tree is depth 3 (8 leaves). The depth-4 slot map is in docs/DEPTH4.md and is not the production AIR. `padded_path` is not a replacement for `parent()`. Larger sets must preserve the four-statement form.
5. **External audit.** No independent review has been completed.

## Mainnet gates

All blockers above, plus independent audit with critical and high findings resolved, sustained testnet, and explicit release approval. Passing CI is not proof of protocol security.

## Proof parameter policy (Milestone 1C)

`verify` rejects any proof whose Winterfell options do not exactly match `proof_options()`.
A real negative test constructs a proof with fewer queries and less grinding and confirms rejection.

## Target proof form

See docs/PROOF_VISION.md. The production AIR is a pure instance of the four statements (membership, nullifier freshness, balance validity, height binding). No additional statements enter the production circuit until they can be expressed as a pure extension of that form.
