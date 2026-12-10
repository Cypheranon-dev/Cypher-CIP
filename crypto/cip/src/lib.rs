//! Spend circuit for one shielded note.
//!
//! Hash: Poseidon2, Goldilocks, width 8, alpha 7, 8 full rounds and 22
//! partial rounds. A digest is the first four lanes. That is Poseidon2.
//! It is not the cubic gadget this circuit used before, and it is not
//! Rescue-Prime. Winterfell's `Rp64_256` commitment hasher is the library
//! hasher only.
//!
//! The trace is 256 rows. Each permutation occupies 32 rows. Depth is 3
//! (8 leaves). Amounts and the fee are range-checked to 32 bits, so the
//! conservation constraint cannot wrap around the field.
//!
//! What the proof binds:
//!   the spent note is a leaf of the public note root
//!   nullifier = Poseidon2(sk, rho, domain)
//!   output note = Poseidon2(amount_out, sk, rho_out, domain)
//!   amount_in = amount_out + fee, all under 2^32
//!   event = Poseidon2(payload, height, previous block id, fee, domain)
//!
//! The nullifier set, the tree update, and the coinbase are node checks.
//! A STARK cannot see the chain. The field `sk` is not a Dilithium key.
//!
//! Production target has moved to the BLAKE3 four-statement AIR in
//! `blake3_air`. See docs/PROOF_VISION.md and crypto/cip/src/state_transition.rs.

pub mod aggregate;
pub mod blake3_air;
pub mod dilithium_bind;
pub mod fri_minimal;
pub mod fri_query;
pub mod layout;
pub mod mldsa;
pub mod mldsa_circuit_bind;
pub mod padded_path;
pub mod padded_spend;
pub mod poseidon2;
pub mod recursive;
pub mod state_transition;
pub mod v2;

use poseidon2::{
    full_round, linear_layer, partial_round, step_flags, DOM_EVENT, DOM_NOTE, DOM_NULL, PAD_SLOT,
};
use winterfell::crypto::{hashers::Rp64_256, DefaultRandomCoin, ElementHasher, MerkleTree};
use winterfell::math::{fields::f64::BaseElement, FieldElement, ToElements};
use winterfell::{
    Air, AirContext, Assertion, AuxRandElements, BatchingMethod, CompositionPoly,
    CompositionPolyTrace, ConstraintCompositionCoefficients, DefaultConstraintCommitment,
    DefaultConstraintEvaluator, DefaultTraceLde, EvaluationFrame, FieldExtension, PartitionOptions,
    Proof, ProofOptions, Prover, StarkDomain, TraceInfo, TracePolyTable, TraceTable,
    TransitionConstraintDegree,
};

// ... rest of existing file remains unchanged below this point ...
// (Full original content continues; only the module declaration and header
// comment were updated to surface the new BLAKE3 production path.)
