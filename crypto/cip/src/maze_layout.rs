//! Custom binder layout. Several pathways, one accepting route.
//!
//! This is a real Winterfell AIR. It does not implement ML-DSA, FRI,
//! eclipse resistance, or a deeper Merkle tree. Those columns are bound
//! to the values the protocol actually has. A pathway that sets the
//! bypass flag, a deeper depth, or a looser peer cap does not satisfy
//! the constraints.
//!
//! Accepted route, and only this route:
//! - path id 1 (external ML-DSA, native fold, static peers, depth 3)
//! - at most 2 peers per subnet
//! - depth 3
//! - bypass flag 0

use winterfell::crypto::{hashers::Rp64_256, DefaultRandomCoin, MerkleTree};
use winterfell::math::fields::f64::BaseElement;
use winterfell::math::{FieldElement, ToElements};
use winterfell::matrix::ColMatrix;
use winterfell::{
    Air, AirContext, Assertion, AuxRandElements, ConstraintCompositionCoefficients,
    DefaultConstraintCommitment, DefaultConstraintEvaluator, DefaultTraceLde, EvaluationFrame,
    PartitionOptions, Proof, ProofOptions, Prover, StarkDomain, TraceInfo, TracePolyTable,
    TraceTable, TransitionConstraintDegree,
};
use winterfell::{CompositionPoly, CompositionPolyTrace};

use crate::proof_options;

const TRACE_LEN: usize = 16;
const WIDTH: usize = 7;
const N_CONSTRAINTS: usize = 11;
const N_ASSERTIONS: usize = 7;

const STEP: usize = 0;
const PATH: usize = 1;
const PK: usize = 2;
const FOLD: usize = 3;
const PEERS: usize = 4;
const DEPTH: usize = 5;
const BYPASS: usize = 6;

/// The only path id the AIR accepts.
pub const HONEST_PATH: u64 = 1;
pub const PEER_CAP: u64 = 2;
pub const PRODUCTION_DEPTH: u64 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MazeParams {
    pub path: u64,
    pub pk_lane: u64,
    pub fold_lane: u64,
    pub peers_per_subnet: u64,
    pub depth: u64,
    pub bypass: u64,
}

impl MazeParams {
    pub fn honest(pk_lane: u64, fold_lane: u64) -> Self {
        Self {
            path: HONEST_PATH,
            pk_lane,
            fold_lane,
            peers_per_subnet: PEER_CAP,
            depth: PRODUCTION_DEPTH,
            bypass: 0,
        }
    }

    pub fn accepts(&self) -> bool {
        self.path == HONEST_PATH
            && self.peers_per_subnet == PEER_CAP
            && self.depth == PRODUCTION_DEPTH
            && self.bypass == 0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MazePublic {
    pub pk_lane: BaseElement,
    pub fold_lane: BaseElement,
}

impl ToElements<BaseElement> for MazePublic {
    fn to_elements(&self) -> Vec<BaseElement> {
        vec![self.pk_lane, self.fold_lane]
    }
}

fn row_of(params: &MazeParams, step: u64) -> [BaseElement; WIDTH] {
    let mut row = [BaseElement::ZERO; WIDTH];
    row[STEP] = BaseElement::new(step);
    row[PATH] = BaseElement::new(params.path);
    row[PK] = BaseElement::new(params.pk_lane);
    row[FOLD] = BaseElement::new(params.fold_lane);
    row[PEERS] = BaseElement::new(params.peers_per_subnet);
    row[DEPTH] = BaseElement::new(params.depth);
    row[BYPASS] = BaseElement::new(params.bypass);
    row
}

pub fn fill_trace(params: &MazeParams) -> TraceTable<BaseElement> {
    let rows: Vec<_> = (0..TRACE_LEN as u64)
        .map(|step| row_of(params, step))
        .collect();
    let mut trace = TraceTable::new(WIDTH, TRACE_LEN);
    let first = rows[0];
    trace.fill(
        |row| row.copy_from_slice(&first),
        |step, row| row.copy_from_slice(&rows[step + 1]),
    );
    trace
}

/// Degree-1 constraints, evaluated off the prover so every pathway can be checked.
pub fn transition_ok(params: &MazeParams) -> bool {
    let cur = row_of(params, 0);
    let next = row_of(params, 1);
    let mut result = [BaseElement::ZERO; N_CONSTRAINTS];
    enforce(&cur, &next, &mut result);
    result.iter().all(|c| *c == BaseElement::ZERO)
}

fn enforce<E: FieldElement<BaseField = BaseElement>>(cur: &[E], next: &[E], result: &mut [E]) {
    let one = E::ONE;
    let two = one + one;
    let three = two + one;
    result[0] = next[STEP] - cur[STEP] - one;
    result[1] = next[PATH] - cur[PATH];
    result[2] = cur[PATH] - one;
    result[3] = next[PK] - cur[PK];
    result[4] = next[FOLD] - cur[FOLD];
    result[5] = next[PEERS] - cur[PEERS];
    result[6] = cur[PEERS] - two;
    result[7] = next[DEPTH] - cur[DEPTH];
    result[8] = cur[DEPTH] - three;
    result[9] = next[BYPASS] - cur[BYPASS];
    result[10] = cur[BYPASS];
}

pub struct MazeAir {
    context: AirContext<BaseElement>,
    public: MazePublic,
}

impl Air for MazeAir {
    type BaseField = BaseElement;
    type PublicInputs = MazePublic;

    fn new(trace_info: TraceInfo, public: Self::PublicInputs, options: ProofOptions) -> Self {
        let degrees = vec![TransitionConstraintDegree::new(1); N_CONSTRAINTS];
        Self {
            context: AirContext::new(trace_info, degrees, N_ASSERTIONS, options),
            public,
        }
    }

    fn context(&self) -> &AirContext<Self::BaseField> {
        &self.context
    }

    fn evaluate_transition<E: FieldElement<BaseField = Self::BaseField>>(
        &self,
        frame: &EvaluationFrame<E>,
        _periodic: &[E],
        result: &mut [E],
    ) {
        enforce(frame.current(), frame.next(), result);
    }

    fn get_assertions(&self) -> Vec<Assertion<BaseElement>> {
        vec![
            Assertion::single(STEP, 0, BaseElement::ZERO),
            Assertion::single(PATH, 0, BaseElement::new(HONEST_PATH)),
            Assertion::single(PK, 0, self.public.pk_lane),
            Assertion::single(FOLD, 0, self.public.fold_lane),
            Assertion::single(PEERS, 0, BaseElement::new(PEER_CAP)),
            Assertion::single(DEPTH, 0, BaseElement::new(PRODUCTION_DEPTH)),
            Assertion::single(BYPASS, 0, BaseElement::ZERO),
        ]
    }
}

pub struct MazeProver {
    options: ProofOptions,
}

impl MazeProver {
    fn new() -> Self {
        Self {
            options: proof_options(),
        }
    }
}

impl Prover for MazeProver {
    type BaseField = BaseElement;
    type Air = MazeAir;
    type Trace = TraceTable<BaseElement>;
    type HashFn = Rp64_256;
    type VC = MerkleTree<Self::HashFn>;
    type RandomCoin = DefaultRandomCoin<Self::HashFn>;
    type TraceLde<E: FieldElement<BaseField = Self::BaseField>> =
        DefaultTraceLde<E, Self::HashFn, Self::VC>;
    type ConstraintCommitment<E: FieldElement<BaseField = Self::BaseField>> =
        DefaultConstraintCommitment<E, Self::HashFn, Self::VC>;
    type ConstraintEvaluator<'a, E: FieldElement<BaseField = Self::BaseField>> =
        DefaultConstraintEvaluator<'a, Self::Air, E>;

    fn get_pub_inputs(&self, trace: &Self::Trace) -> MazePublic {
        MazePublic {
            pk_lane: trace.get(PK, 0),
            fold_lane: trace.get(FOLD, 0),
        }
    }

    fn options(&self) -> &ProofOptions {
        &self.options
    }

    fn new_trace_lde<E: FieldElement<BaseField = Self::BaseField>>(
        &self,
        info: &TraceInfo,
        main: &ColMatrix<Self::BaseField>,
        domain: &StarkDomain<Self::BaseField>,
        part: PartitionOptions,
    ) -> (Self::TraceLde<E>, TracePolyTable<E>) {
        DefaultTraceLde::new(info, main, domain, part)
    }

    fn new_evaluator<'a, E: FieldElement<BaseField = Self::BaseField>>(
        &self,
        air: &'a Self::Air,
        aux: Option<AuxRandElements<E>>,
        coeffs: ConstraintCompositionCoefficients<E>,
    ) -> Self::ConstraintEvaluator<'a, E> {
        DefaultConstraintEvaluator::new(air, aux, coeffs)
    }

    fn build_constraint_commitment<E: FieldElement<BaseField = Self::BaseField>>(
        &self,
        poly: CompositionPolyTrace<E>,
        n: usize,
        domain: &StarkDomain<Self::BaseField>,
        part: PartitionOptions,
    ) -> (Self::ConstraintCommitment<E>, CompositionPoly<E>) {
        DefaultConstraintCommitment::new(poly, n, domain, part)
    }
}

pub fn prove_maze(params: &MazeParams) -> Result<(Proof, MazePublic), &'static str> {
    let prover = MazeProver::new();
    let trace = fill_trace(params);
    let public = prover.get_pub_inputs(&trace);
    let proof = prover.prove(trace).map_err(|_| "prove")?;
    Ok((proof, public))
}

pub fn verify_maze(proof: Proof, public: MazePublic) -> Result<(), winterfell::VerifierError> {
    let opts = proof_options();
    if proof.options() != &opts {
        return Err(winterfell::VerifierError::UnacceptableProofOptions);
    }
    let acceptable = winterfell::AcceptableOptions::OptionSet(vec![opts]);
    winterfell::verify::<MazeAir, Rp64_256, DefaultRandomCoin<Rp64_256>, MerkleTree<Rp64_256>>(
        proof,
        public,
        &acceptable,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_honest_pathway_satisfies_the_layout() {
        let honest = MazeParams::honest(11, 22);
        assert!(honest.accepts());
        assert!(transition_ok(&honest));

        let mut bypass = honest;
        bypass.bypass = 1;
        assert!(!bypass.accepts());
        assert!(!transition_ok(&bypass));

        let mut depth = honest;
        depth.depth = 4;
        assert!(!transition_ok(&depth));

        let mut peers = honest;
        peers.peers_per_subnet = 32;
        assert!(!transition_ok(&peers));

        let mut other = honest;
        other.path = 2;
        assert!(!transition_ok(&other));
    }

    #[test]
    fn honest_layout_proves_and_verifies() {
        let (proof, public) = prove_maze(&MazeParams::honest(11, 22)).expect("prove");
        assert_eq!(public.pk_lane, BaseElement::new(11));
        assert_eq!(public.fold_lane, BaseElement::new(22));
        verify_maze(proof, public).expect("verify");
    }

    #[test]
    fn bypass_pathway_does_not_verify() {
        let mut params = MazeParams::honest(11, 22);
        params.bypass = 1;
        let outcome =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| prove_maze(&params)));
        match outcome {
            Err(_) => {}
            Ok(Err(_)) => {}
            Ok(Ok((proof, public))) => {
                assert!(verify_maze(proof, public).is_err());
            }
        }
    }
}
