//! One FRI query, checked natively.
//!
//! A layer is a power-of-two list of field elements. Each leaf is
//! `Rp64_256(value)`. The query index is `H(root || α) mod leaf_count`.
//! The opening is a Merkle path for that index.
//!
//! This is one query, not a FRI verifier. No second layer, no remainder,
//! no inner AIR, and the spend proof is still verified by `verify_bytes`.

use winterfell::crypto::hashers::Rp64_256;
use winterfell::crypto::{ElementHasher, Hasher, MerkleTree};
use winterfell::math::fields::f64::BaseElement;

type Digest = <Rp64_256 as Hasher>::Digest;

#[derive(Clone, Debug)]
pub struct QueryOpen {
    pub index: usize,
    pub value: BaseElement,
    pub path: Vec<Digest>,
}

pub fn leaf(value: BaseElement) -> Digest {
    Rp64_256::hash_elements(&[value])
}

/// Index bound to the layer root and the folding challenge.
pub fn transcript_index(root: Digest, alpha: BaseElement, leaves: usize) -> usize {
    let mixed = Rp64_256::merge_with_int(root, alpha.as_int());
    let limb = mixed.as_elements()[0].as_int() as usize;
    limb % leaves
}

pub fn commit(values: &[BaseElement]) -> Result<(Digest, MerkleTree<Rp64_256>), &'static str> {
    if values.len() < 2 || !values.len().is_power_of_two() {
        return Err("leaves");
    }
    let leaves = values.iter().copied().map(leaf).collect();
    let tree = MerkleTree::new(leaves).map_err(|_| "tree")?;
    Ok((*tree.root(), tree))
}

pub fn open(
    values: &[BaseElement],
    alpha: BaseElement,
) -> Result<(Digest, QueryOpen), &'static str> {
    let (root, tree) = commit(values)?;
    let index = transcript_index(root, alpha, values.len());
    let (_leaf, path) = tree.prove(index).map_err(|_| "open")?;
    Ok((
        root,
        QueryOpen {
            index,
            value: values[index],
            path,
        },
    ))
}

pub fn verify_query(
    root: Digest,
    alpha: BaseElement,
    leaves: usize,
    opening: &QueryOpen,
) -> Result<(), &'static str> {
    if leaves < 2 || !leaves.is_power_of_two() {
        return Err("leaves");
    }
    let index = transcript_index(root, alpha, leaves);
    if opening.index != index {
        return Err("transcript");
    }
    if opening.index >= leaves {
        return Err("index");
    }
    MerkleTree::<Rp64_256>::verify(root, opening.index, leaf(opening.value), &opening.path)
        .map_err(|_| "path")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values() -> [BaseElement; 8] {
        [1, 2, 3, 4, 5, 6, 7, 8].map(BaseElement::new)
    }

    #[test]
    fn one_query_opens_and_rejects() {
        let alpha = BaseElement::new(7);
        let (root, opening) = open(&values(), alpha).unwrap();
        verify_query(root, alpha, 8, &opening).unwrap();

        let mut bad_value = opening.clone();
        bad_value.value = BaseElement::new(99);
        assert!(verify_query(root, alpha, 8, &bad_value).is_err());

        let mut bad_index = opening.clone();
        bad_index.index ^= 1;
        assert!(verify_query(root, alpha, 8, &bad_index).is_err());

        let mut bad_path = opening.clone();
        bad_path.path[0] = leaf(BaseElement::new(123));
        assert!(verify_query(root, alpha, 8, &bad_path).is_err());

        assert!(verify_query(root, BaseElement::new(8), 8, &opening).is_err());
    }

    #[test]
    fn index_is_bound_to_the_root() {
        let alpha = BaseElement::new(7);
        let (root, opening) = open(&values(), alpha).unwrap();
        assert_eq!(opening.index, transcript_index(root, alpha, 8));
        let mut other = values();
        other[0] = BaseElement::new(50);
        let (other_root, _) = open(&other, alpha).unwrap();
        assert_ne!(root, other_root);
    }
}
