//! Three ways to approach in-circuit ML-DSA. None is a full FIPS 204 verifier.
//!
//! ML-DSA arithmetic is over `Z_q` with `q = 8380417`, not Goldilocks.
//! A Goldilocks AIR has to prove each mod-q multiply by a quotient and a
//! remainder. The production spend does not do that. It commits to the
//! public key and the node calls FIPS 204 outside the proof.

/// ML-DSA modulus. `q = 2^23 - 2^13 + 1`.
pub const Q: u64 = 8_380_417;
/// A 512-th root of unity modulo [`Q`], from FIPS 204.
pub const ZETA: u64 = 1_753;
/// ML-DSA-44 `gamma1`. Signature coefficients must be strictly inside this.
pub const GAMMA1_44: u64 = 1 << 17;

/// Quotient-remainder witness for one mod-q multiply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MulRel {
    pub a: u64,
    pub b: u64,
    pub quot: u64,
    pub rem: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Approach {
    /// Production path. Poseidon2 commits to the key. FIPS 204 runs outside.
    ExternalVerify,
    /// One mod-q multiply, proved as `a*b = q*quot + rem` with `rem < q`.
    NonNativeMul,
    /// The NTT butterfly those multiplies would be repeated in.
    NttButterfly,
}

#[derive(Clone, Copy, Debug)]
pub struct ApproachCost {
    pub approach: Approach,
    pub signature_equations_in_air: bool,
    /// Butterflies in one length-256 NTT. Zero when this approach has no NTT.
    pub butterflies_per_256_ntt: usize,
    pub note: &'static str,
}

pub fn approaches() -> [ApproachCost; 3] {
    [
        ApproachCost {
            approach: Approach::ExternalVerify,
            signature_equations_in_air: false,
            butterflies_per_256_ntt: 0,
            note: "What the node does now. The STARK does not see the signature equations.",
        },
        ApproachCost {
            approach: Approach::NonNativeMul,
            signature_equations_in_air: false,
            butterflies_per_256_ntt: 0,
            note: "One multiply the AIR can constrain. A verifier is many of these, plus ranges.",
        },
        ApproachCost {
            approach: Approach::NttButterfly,
            signature_equations_in_air: false,
            butterflies_per_256_ntt: butterfly_count(256),
            note: "One 256-point NTT is 1024 butterflies. ML-DSA-44 verification uses several.",
        },
    ]
}

pub fn add_q(a: u64, b: u64) -> u64 {
    (a + b) % Q
}

pub fn sub_q(a: u64, b: u64) -> u64 {
    (a + Q - (b % Q)) % Q
}

pub fn mul_q(a: u64, b: u64) -> u64 {
    ((a as u128 * b as u128) % (Q as u128)) as u64
}

pub fn pow_q(mut base: u64, mut exp: u64) -> u64 {
    let mut acc = 1u64;
    base %= Q;
    while exp > 0 {
        if exp & 1 == 1 {
            acc = mul_q(acc, base);
        }
        base = mul_q(base, base);
        exp >>= 1;
    }
    acc
}

/// `a*b = q*quot + rem` with a canonical remainder. Rejects inputs outside `0..q`.
pub fn mul_relation(a: u64, b: u64) -> Result<MulRel, &'static str> {
    if a >= Q || b >= Q {
        return Err("uncanonical");
    }
    let prod = a as u128 * b as u128;
    Ok(MulRel {
        a,
        b,
        quot: (prod / Q as u128) as u64,
        rem: (prod % Q as u128) as u64,
    })
}

pub fn check_mul_relation(rel: &MulRel) -> Result<(), &'static str> {
    if rel.a >= Q || rel.b >= Q || rel.rem >= Q {
        return Err("range");
    }
    let left = rel.a as u128 * rel.b as u128;
    let right = rel.quot as u128 * Q as u128 + rel.rem as u128;
    if left != right {
        return Err("mul");
    }
    Ok(())
}

/// Cooley-Tukey butterfly: `(a + b*zeta, a - b*zeta) mod q`.
pub fn butterfly(a: u64, b: u64, zeta: u64) -> Result<(u64, u64), &'static str> {
    if a >= Q {
        return Err("uncanonical");
    }
    let rel = mul_relation(b, zeta)?;
    check_mul_relation(&rel)?;
    Ok((add_q(a, rel.rem), sub_q(a, rel.rem)))
}

/// Centered representative in `(-(q/2), q/2]`.
pub fn centered(coeff: u64) -> Result<i64, &'static str> {
    if coeff >= Q {
        return Err("uncanonical");
    }
    if coeff > Q / 2 {
        Ok(coeff as i64 - Q as i64)
    } else {
        Ok(coeff as i64)
    }
}

/// Infinity-norm check used on `z`: the centered coefficient must be `< bound`.
pub fn norm_ok(coeff: u64, bound: u64) -> Result<(), &'static str> {
    let value = centered(coeff)?;
    if value.unsigned_abs() >= bound {
        return Err("norm");
    }
    Ok(())
}

pub fn butterfly_count(n: usize) -> usize {
    assert!(n.is_power_of_two() && n > 0);
    n * n.ilog2() as usize / 2
}

/// Length-8 DFT. `omega` must be a primitive 8th root.
pub fn dft8(vals: [u64; 8], omega: u64) -> [u64; 8] {
    fn rec(vals: &[u64], omega: u64) -> Vec<u64> {
        if vals.len() == 1 {
            return vec![vals[0]];
        }
        let even = rec(
            &vals.iter().step_by(2).copied().collect::<Vec<_>>(),
            mul_q(omega, omega),
        );
        let odd = rec(
            &vals.iter().skip(1).step_by(2).copied().collect::<Vec<_>>(),
            mul_q(omega, omega),
        );
        let n = vals.len();
        let mut out = vec![0; n];
        let mut w = 1u64;
        for i in 0..n / 2 {
            let rel = mul_relation(w, odd[i]).expect("dft factor");
            check_mul_relation(&rel).expect("dft mul");
            out[i] = add_q(even[i], rel.rem);
            out[i + n / 2] = sub_q(even[i], rel.rem);
            w = mul_q(w, omega);
        }
        out
    }
    rec(&vals, omega).try_into().expect("len 8")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zeta_is_a_512th_root() {
        assert_eq!(pow_q(ZETA, 512), 1);
        assert_eq!(pow_q(ZETA, 256), Q - 1);
    }

    #[test]
    fn mul_relation_accepts_and_rejects() {
        let rel = mul_relation(Q - 1, Q - 2).unwrap();
        assert!(check_mul_relation(&rel).is_ok());
        assert_eq!(rel.rem, mul_q(Q - 1, Q - 2));
        let mut bad = rel;
        bad.rem = Q;
        assert!(check_mul_relation(&bad).is_err());
        bad.rem = rel.rem;
        bad.quot = rel.quot.wrapping_add(1);
        assert!(check_mul_relation(&bad).is_err());
        assert!(mul_relation(Q, 1).is_err());
    }

    #[test]
    fn butterfly_roundtrip() {
        let a = 100u64;
        let b = 200u64;
        let zeta = ZETA;
        let (hi, lo) = butterfly(a, b, zeta).unwrap();
        let inv2 = pow_q(2, Q - 2);
        let inv_zeta = pow_q(zeta, Q - 2);
        let sum = mul_q(add_q(hi, lo), inv2);
        let diff = mul_q(sub_q(hi, lo), inv2);
        let back_b = mul_q(diff, inv_zeta);
        assert_eq!(sum, a);
        assert_eq!(back_b, b);
    }

    #[test]
    fn norm_uses_centered_representative() {
        assert!(norm_ok(0, GAMMA1_44).is_ok());
        assert!(norm_ok(Q - 1, GAMMA1_44).is_ok());
        assert_eq!(centered(Q - 1).unwrap(), -1);
        assert!(norm_ok(GAMMA1_44, GAMMA1_44).is_err());
        assert!(norm_ok(Q - GAMMA1_44, GAMMA1_44).is_err());
    }

    #[test]
    fn length_8_ntt_roundtrip() {
        let omega = pow_q(ZETA, 64);
        assert_eq!(pow_q(omega, 8), 1);
        assert_eq!(pow_q(omega, 4), Q - 1);
        let input = [1, 2, 3, 4, 5, 6, 7, 8];
        let freq = dft8(input, omega);
        let inv_omega = pow_q(omega, Q - 2);
        let back = dft8(freq, inv_omega);
        let n_inv = pow_q(8, Q - 2);
        let got = back.map(|c| mul_q(c, n_inv));
        assert_eq!(got, input);
    }

    #[test]
    fn cost_model_does_not_claim_a_verifier() {
        let costs = approaches();
        assert!(costs.iter().all(|c| !c.signature_equations_in_air));
        assert_eq!(butterfly_count(8), 12);
        assert_eq!(butterfly_count(256), 1024);
        assert_eq!(costs[2].butterflies_per_256_ntt, 1024);
        assert_eq!(costs[0].approach, Approach::ExternalVerify);
    }
}
