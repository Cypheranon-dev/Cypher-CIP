// =====================================================================
// CYPHER-CIP: UNIFIED STATE TRANSITION CIRCUIT
// =====================================================================
//
// Reference / verification predicate for the production four-statement AIR.
// Uses BLAKE3 for mature post-quantum collision resistance.
// In the full Winterfell AIR the blake3 calls become in-circuit gadgets;
// this file serves as the executable specification and unit-test oracle.

/// Represents a 256-bit field element / hash output
pub type FieldElement = [u8; 32];

/// Public inputs visible on-chain
#[derive(Clone, Debug)]
pub struct PublicInputs {
    pub nullifier: FieldElement,
    pub block_height: u64,
    pub merkle_root: FieldElement,
}

/// Private witness kept secret by the sender
#[derive(Clone, Debug)]
pub struct PrivateWitness {
    pub sender_secret: FieldElement,
    pub merkle_path: Vec<FieldElement>,
    pub path_indices: Vec<bool>, // false = left, true = right
    pub transfer_amount: u64,
    pub sender_balance: u64,
}

/// Mock BLAKE3 cryptographic hash gadget for the circuit
fn circuit_blake3(input: &[u8]) -> FieldElement {
    // In a real STARK circuit, this represents the constraint-level
    // unrolling of the BLAKE3 permutation.
    let mut hasher = blake3::Hasher::new();
    hasher.update(input);
    *hasher.finalize().as_bytes()
}

/// The Core Circuit Verification Predicate
pub fn verify_state_transition(
    public: &PublicInputs,
    witness: &PrivateWitness,
) -> Result<(), &'static str> {
    // -----------------------------------------------------------------
    // 1. MEMBERSHIP PROOF (BLAKE3 Merkle Tree)
    // -----------------------------------------------------------------
    // Derive leaf from sender secret
    let derived_leaf = circuit_blake3(&witness.sender_secret);
    
    let mut current_hash = derived_leaf;
    for (sibling, is_right) in witness.merkle_path.iter().zip(witness.path_indices.iter()) {
        let mut combined = Vec::with_capacity(64);
        if *is_right {
            combined.extend_from_slice(sibling);
            combined.extend_from_slice(&current_hash);
        } else {
            combined.extend_from_slice(&current_hash);
            combined.extend_from_slice(sibling);
        }
        current_hash = circuit_blake3(&combined);
    }

    if current_hash != public.merkle_root {
        return Err("Invalid Merkle membership proof");
    }

    // -----------------------------------------------------------------
    // 2. NULLIFIER DERIVATION (Replay & Double-Spend Prevention)
    // -----------------------------------------------------------------
    // Nullifier = BLAKE3(sender_secret || block_height)
    let mut nullifier_preimage = Vec::new();
    nullifier_preimage.extend_from_slice(&witness.sender_secret);
    nullifier_preimage.extend_from_slice(&public.block_height.to_le_bytes());
    
    let derived_nullifier = circuit_blake3(&nullifier_preimage);

    if derived_nullifier != public.nullifier {
        return Err("Nullifier mismatch: proof does not bind to secret and block height");
    }

    // -----------------------------------------------------------------
    // 3. 64-BIT RANGE & BALANCE CONSERVATION CHECK
    // -----------------------------------------------------------------
    // Ensure no overflow/underflow and valid balance math
    if witness.transfer_amount > witness.sender_balance {
        return Err("Insufficient balance: transfer amount exceeds sender balance");
    }

    // Implicit 64-bit range enforcement via u64 types
    let remaining_balance = witness.sender_balance - witness.transfer_amount;
    
    // Ensure remaining balance fits cleanly within 64-bit bounds (0 <= x <= u64::MAX)
    // In an arithmetic circuit, this is enforced via bit-decomposition constraints.
    if remaining_balance > u64::MAX {
        return Err("Range check failed: balance exceeds 64-bit integer limit");
    }

    // -----------------------------------------------------------------
    // 4. BLOCK HEIGHT BINDING (Liveness / Replay Window)
    // -----------------------------------------------------------------
    // Ensure transaction is targeting a valid, non-zero block height
    if public.block_height == 0 {
        return Err("Invalid block height: must be greater than zero");
    }

    // All 4 statements verified successfully
    Ok(())
}

// =====================================================================
// UNIT TESTS
// =====================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_state_transition() {
        let secret = [1u8; 32];
        let block_height: u64 = 10420;
        
        // Compute leaf
        let leaf = circuit_blake3(&secret);
        
        // Create a simple 1-level Merkle tree
        let sibling = [9u8; 32];
        let mut combined = Vec::new();
        combined.extend_from_slice(&leaf);
        combined.extend_from_slice(&sibling);
        let root = circuit_blake3(&combined);

        // Compute nullifier
        let mut null_preimage = Vec::new();
        null_preimage.extend_from_slice(&secret);
        null_preimage.extend_from_slice(&block_height.to_le_bytes());
        let nullifier = circuit_blake3(&null_preimage);

        let public = PublicInputs {
            nullifier,
            block_height,
            merkle_root: root,
        };

        let witness = PrivateWitness {
            sender_secret: secret,
            merkle_path: vec![sibling],
            path_indices: vec![false], // leaf is on the left
            transfer_amount: 50,
            sender_balance: 100,
        };

        assert!(verify_state_transition(&public, &witness).is_ok());
    }

    #[test]
    fn test_invalid_nullifier_replay() {
        let secret = [1u8; 32];
        let leaf = circuit_blake3(&secret);
        
        let public = PublicInputs {
            nullifier: [0u8; 32], // Wrong nullifier
            block_height: 100,
            merkle_root: leaf,
        };

        let witness = PrivateWitness {
            sender_secret: secret,
            merkle_path: vec![],
            path_indices: vec![],
            transfer_amount: 10,
            sender_balance: 50,
        };

        assert!(verify_state_transition(&public, &witness).is_err());
    }
}
