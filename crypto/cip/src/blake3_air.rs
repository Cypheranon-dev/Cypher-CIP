//! BLAKE3-based production AIR for the four-statement state transition.
//!
//! This is the target production circuit. It constrains:
//! 1. Merkle membership (BLAKE3 path)
//! 2. Nullifier derivation (BLAKE3(secret || height))
//! 3. 64-bit residual balance range check
//! 4. Height binding
//!
//! Full in-circuit BLAKE3 compression gadgets are the main remaining
//! implementation work. This file provides the AIR structure, public
//! inputs, and constraint skeleton that the gadgets will fill.

use winterfell::{
    crypto::{hashers::Blake3_256, DefaultRandomCoin, MerkleTree},
    math::{fields::f128::BaseElement as Felt, FieldElement, ToElements},
    Air, AirContext, Assertion, EvaluationFrame, ProofOptions, TraceInfo,
    TransitionConstraintDegree,
};

/// Public inputs for the BLAKE3 production AIR.
#[derive(Clone, Debug)]
pub struct Blake3PublicInputs {
    pub merkle_root: [Felt; 4],
    pub nullifier: [Felt; 4],
    pub height_binding: [Felt; 4],
    pub residual_commit: [Felt; 4],
}

impl ToElements<Felt> for Blake3PublicInputs {
    fn to_elements(&self) -> Vec<Felt> {
        let mut out = Vec::with_capacity(16);
        out.extend_from_slice(&self.merkle_root);
        out.extend_from_slice(&self.nullifier);
        out.extend_from_slice(&self.height_binding);
        out.extend_from_slice(&self.residual_commit);
        out
    }
}

/// Production AIR using BLAKE3.
pub struct Blake3CipAir {
    context: AirContext<Felt>,
    public: Blake3PublicInputs,
}

impl Blake3CipAir {
    pub fn new(trace_info: TraceInfo, public: Blake3PublicInputs, options: ProofOptions) -> Self {
        // Degrees will be refined once full BLAKE3 gadgets are implemented.
        // Current skeleton uses modest degrees for membership, nullifier,
        // range, and binding steps.
        let degrees = vec![
            TransitionConstraintDegree::new(1), // membership path
            TransitionConstraintDegree::new(1), // nullifier
            TransitionConstraintDegree::new(2), // 64-bit range
            TransitionConstraintDegree::new(1), // height binding
        ];
        let context = AirContext::new(trace_info, degrees, options);
        Self { context, public }
    }
}

impl Air for Blake3CipAir {
    type BaseField = Felt;
    type PublicInputs = Blake3PublicInputs;

    fn context(&self) -> &AirContext<Self::BaseField> {
        &self.context
    }

    fn evaluate_transition<E: FieldElement<BaseField = Felt>>(
        &self,
        frame: &EvaluationFrame<E>,
        _periodic: &[E],
        result: &mut [E],
    ) {
        let current = frame.current();
        let next = frame.next();

        // TODO: Replace with real in-circuit BLAKE3 Merkle path constraint.
        // Witness columns hold leaf + siblings; constrain parent = BLAKE3(left || right).
        result[0] = blake3_merkle_step_constraint(current, next);

        // TODO: Constrain nullifier = BLAKE3(secret || height).
        result[1] = blake3_nullifier_constraint(current);

        // TODO: Full 64-bit bit-decomposition range check on residual.
        result[2] = range_check_64_constraint(current);

        // TODO: Constrain height_binding = BLAKE3(height || prev_id || payload).
        result[3] = blake3_height_binding_constraint(current, next);
    }

    fn get_assertions(&self) -> Vec<Assertion<Felt>> {
        vec![
            Assertion::single(0, 0, self.public.merkle_root[0]),
            Assertion::single(1, 0, self.public.nullifier[0]),
            Assertion::single(2, 0, self.public.height_binding[0]),
            Assertion::single(3, 0, self.public.residual_commit[0]),
            // Additional lane and final-row assertions to be added with full gadgets.
        ]
    }
}

// --- Constraint stubs (to be replaced by full gadgets) ---

fn blake3_merkle_step_constraint<E: FieldElement>(current: &[E], next: &[E]) -> E {
    // Placeholder: full bit-oriented BLAKE3 compression will go here.
    E::ZERO
}

fn blake3_nullifier_constraint<E: FieldElement>(current: &[E]) -> E {
    E::ZERO
}

fn range_check_64_constraint<E: FieldElement>(current: &[E]) -> E {
    E::ZERO
}

fn blake3_height_binding_constraint<E: FieldElement>(current: &[E], next: &[E]) -> E {
    E::ZERO
}

/// Recommended proof options for the BLAKE3 AIR.
pub fn blake3_proof_options() -> ProofOptions {
    ProofOptions::new(
        40, // queries
        8,  // blowup
        16, // grinding
        winterfell::FieldExtension::None,
        4,
        7,
        winterfell::BatchingMethod::Linear,
        winterfell::BatchingMethod::Linear,
    )
}
