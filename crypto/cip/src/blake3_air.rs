//! Research-stage BLAKE3 AIR skeleton for a future four-statement circuit.
//!
//! **Not a working production circuit.** Full in-circuit BLAKE3 compression
//! gadgets have not been implemented. The transition constraints below are
//! placeholders that return zero and do not enforce any statement.
//! Do not use this AIR for proofs, and do not claim in-circuit BLAKE3.
//!
//! The production spend circuit remains the Poseidon2 AIR in the parent
//! module. Native reference checks for the intended statements live in
//! `state_transition`.

use winterfell::{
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

impl Air for Blake3CipAir {
    type BaseField = Felt;
    type PublicInputs = Blake3PublicInputs;

    fn new(trace_info: TraceInfo, public: Blake3PublicInputs, options: ProofOptions) -> Self {
        // Placeholder degrees. Real BLAKE3 gadgets will require much higher
        // degrees once bit-oriented compression is implemented.
        let degrees = vec![
            TransitionConstraintDegree::new(1),
            TransitionConstraintDegree::new(1),
            TransitionConstraintDegree::new(2),
            TransitionConstraintDegree::new(1),
        ];
        // Four boundary assertions are declared below.
        let num_assertions = 4;
        let context = AirContext::new(trace_info, degrees, num_assertions, options);
        Self { context, public }
    }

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

// --- Placeholder constraints (return zero; do not enforce statements) ---

fn blake3_merkle_step_constraint<E: FieldElement>(_current: &[E], _next: &[E]) -> E {
    // Placeholder: full bit-oriented BLAKE3 compression will go here.
    E::ZERO
}

fn blake3_nullifier_constraint<E: FieldElement>(_current: &[E]) -> E {
    E::ZERO
}

fn range_check_64_constraint<E: FieldElement>(_current: &[E]) -> E {
    E::ZERO
}

fn blake3_height_binding_constraint<E: FieldElement>(_current: &[E], _next: &[E]) -> E {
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

#[cfg(test)]
mod tests {
    use super::*;
    use winterfell::math::fields::f128::BaseElement as Felt;
    use winterfell::{FieldExtension, TraceInfo};

    #[test]
    fn blake3_air_constructs_with_pinned_options() {
        let trace_info = TraceInfo::new(4, 16); // length 16, width 4 (placeholder)
        let public = Blake3PublicInputs {
            merkle_root: [Felt::ONE; 4],
            nullifier: [Felt::ONE; 4],
            height_binding: [Felt::ONE; 4],
            residual_commit: [Felt::ONE; 4],
        };
        let options = blake3_proof_options();
        let air = Blake3CipAir::new(trace_info, public, options);
        // API regression: Air constructs and reports its context.
        assert_eq!(air.context().num_transition_constraints(), 4);
        assert_eq!(air.context().num_assertions(), 4);
        // Placeholder constraints do not enforce statements.
        // (Full BLAKE3 gadgets are not implemented.)
    }
}
