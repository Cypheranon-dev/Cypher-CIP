//! Native FIPS 204 pieces: NTT, SampleInBall, UseHint, infinity norm.
//!
//! These run over `Z_q`, `q = 8380417`. They are not a Goldilocks AIR.
//! A signature is accepted only by the `fips204` crate. This module does
//! not replace that verifier.

use sha3::{
    digest::{ExtendableOutput, Update, XofReader},
    Shake256,
};

pub const Q: i32 = 8_380_417;
/// 512-th root of unity modulo [`Q`].
pub const ZETA: i32 = 1_753;
/// ML-DSA-44. `gamma1 = 2^17`, `gamma2 = (q-1)/88`, `tau = 39`, `beta = tau * eta`.
pub const GAMMA1_44: i32 = 1 << 17;
pub const GAMMA2_44: i32 = (Q - 1) / 88;
pub const TAU_44: usize = 39;
pub const BETA_44: i32 = 78;

fn add(a: i32, b: i32) -> i32 {
    (a + b).rem_euclid(Q)
}

fn sub(a: i32, b: i32) -> i32 {
    (a - b).rem_euclid(Q)
}

fn mul(a: i32, b: i32) -> i32 {
    ((a as i64 * b as i64) % Q as i64) as i32
}

fn pow(mut base: i32, mut exp: u32) -> i32 {
    let mut acc = 1i32;
    base = base.rem_euclid(Q);
    while exp > 0 {
        if exp & 1 == 1 {
            acc = mul(acc, base);
        }
        base = mul(base, base);
        exp >>= 1;
    }
    acc
}

fn bitrev8(value: usize) -> usize {
    (value as u8).reverse_bits() as usize
}

/// Negacyclic NTT, FIPS 204 Algorithm 41, plain integers rather than Montgomery form.
pub fn ntt(input: &[i32; 256]) -> [i32; 256] {
    let mut hat = *input;
    let mut len = 128;
    let mut m = 0usize;
    while len >= 1 {
        let mut start = 0;
        while start < 256 {
            m += 1;
            let zeta = pow(ZETA, bitrev8(m) as u32);
            for j in start..(start + len) {
                let t = mul(zeta, hat[j + len]);
                hat[j + len] = sub(hat[j], t);
                hat[j] = add(hat[j], t);
            }
            start += 2 * len;
        }
        len >>= 1;
    }
    hat
}

/// Inverse of [`ntt`].
pub fn inv_ntt(hat: &[i32; 256]) -> [i32; 256] {
    let mut poly = *hat;
    let mut len = 1;
    let mut m = 256usize;
    while len < 256 {
        let mut start = 0;
        while start < 256 {
            m -= 1;
            let zeta = pow(ZETA, bitrev8(m) as u32);
            for j in start..(start + len) {
                let t = poly[j];
                poly[j] = add(t, poly[j + len]);
                poly[j + len] = mul(sub(poly[j + len], t), zeta);
            }
            start += 2 * len;
        }
        len <<= 1;
    }
    let n_inv = pow(256, (Q as u32) - 2);
    poly.map(|coef| mul(coef, n_inv))
}

/// FIPS 204 Algorithm 29. Coefficients are in `{-1, 0, 1}` and exactly `tau` are nonzero.
pub fn sample_in_ball(tau: usize, seed: &[u8]) -> [i32; 256] {
    let mut hasher = Shake256::default();
    hasher.update(seed);
    let mut reader = hasher.finalize_xof();
    let mut signs = [0u8; 8];
    reader.read(&mut signs);
    let mut poly = [0i32; 256];
    for i in (256 - tau)..=255 {
        let mut byte = [0u8];
        reader.read(&mut byte);
        while usize::from(byte[0]) > i {
            reader.read(&mut byte);
        }
        let j = usize::from(byte[0]);
        poly[i] = poly[j];
        let index = i + tau - 256;
        let bit = (signs[index / 8] >> (index & 7)) & 1;
        poly[j] = 1 - 2 * i32::from(bit);
    }
    poly
}

fn partial_reduce32(a: i32) -> i32 {
    let x = (a + (1 << 22)) >> 23;
    a - x * Q
}

fn full_reduce32(a: i32) -> i32 {
    let x = partial_reduce32(a);
    x + ((x >> 31) & Q)
}

/// FIPS 204 Algorithm 36. Returns `(r1, r0)`.
pub fn decompose(gamma2: i32, r: i32) -> (i32, i32) {
    let rp = full_reduce32(r);
    let xr1 = if gamma2 & (1 << 17) == 0 {
        let mut value = (rp + 127) >> 7;
        value = (value * 11275 + (1 << 23)) >> 24;
        value ^ (((43 - value) >> 31) & value)
    } else {
        let mut value = (rp + 127) >> 7;
        value = (value * 1025 + (1 << 21)) >> 22;
        value & 15
    };
    let mut xr0 = rp - xr1 * 2 * gamma2;
    xr0 -= (((Q - 1) / 2 - xr0) >> 31) & Q;
    (xr1, xr0)
}

/// FIPS 204 Algorithm 40. `hint` is 0 or 1.
pub fn use_hint(gamma2: i32, hint: i32, r: i32) -> i32 {
    let (r1, r0) = decompose(gamma2, r);
    if hint == 0 {
        return r1;
    }
    if gamma2 & (1 << 17) == 0 {
        if r0 > 0 {
            if r1 == 43 {
                return 0;
            }
            return r1 + 1;
        }
        if r1 == 0 {
            return 43;
        }
        return r1 - 1;
    }
    if r0 > 0 {
        (r1 + 1) & 15
    } else {
        (r1 - 1) & 15
    }
}

/// Centered representative in `(-(q/2), q/2]`.
pub fn center(coeff: i32) -> i32 {
    let reduced = coeff.rem_euclid(Q);
    if reduced > Q / 2 {
        reduced - Q
    } else {
        reduced
    }
}

pub fn infinity_norm(coeffs: &[i32]) -> i32 {
    coeffs
        .iter()
        .map(|coef| center(*coef).abs())
        .max()
        .unwrap_or(0)
}

/// ML-DSA-44 response bound: `||z||_inf < gamma1 - beta`.
pub fn z_bound_ok(coeffs: &[i32]) -> bool {
    infinity_norm(coeffs) < GAMMA1_44 - BETA_44
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zeta_has_order_512() {
        assert_eq!(pow(ZETA, 512), 1);
        assert_eq!(pow(ZETA, 256), Q - 1);
    }

    #[test]
    fn ntt_roundtrip_and_ring_product() {
        let mut a = [0i32; 256];
        let mut b = [0i32; 256];
        for i in 0..256 {
            a[i] = (i as i32 * 17) % Q;
            b[i] = (i as i32 * 3 + 1) % Q;
        }
        assert_eq!(inv_ntt(&ntt(&a)), a);

        let mut product = [0i64; 256];
        for i in 0..256 {
            for j in 0..256 {
                let term = a[i] as i64 * b[j] as i64;
                if i + j < 256 {
                    product[i + j] += term;
                } else {
                    product[i + j - 256] -= term;
                }
            }
        }
        let expected = product.map(|coef| coef.rem_euclid(Q as i64) as i32);
        let hat_a = ntt(&a);
        let hat_b = ntt(&b);
        let mut hat = [0i32; 256];
        for i in 0..256 {
            hat[i] = mul(hat_a[i], hat_b[i]);
        }
        assert_eq!(inv_ntt(&hat), expected);
    }

    #[test]
    fn challenge_has_weight_tau() {
        let poly = sample_in_ball(TAU_44, b"cip-challenge-seed-32-bytes!!!!!");
        let nonzero = poly.iter().filter(|coef| **coef != 0).count();
        assert_eq!(nonzero, TAU_44);
        assert!(poly
            .iter()
            .all(|coef| *coef == -1 || *coef == 0 || *coef == 1));
    }

    #[test]
    fn hint_matches_the_published_edge() {
        let (r1, r0) = decompose(GAMMA2_44, 8_285_185);
        assert_eq!((r1, r0), (0, -95_232));
        assert_eq!(use_hint(GAMMA2_44, 0, 8_285_185), 0);
        assert_eq!(use_hint(GAMMA2_44, 1, 8_285_185), 43);
    }

    #[test]
    fn norm_uses_the_centered_coefficient() {
        assert!(z_bound_ok(&[0, 1, Q - 1]));
        assert_eq!(center(Q - 1), -1);
        assert!(!z_bound_ok(&[GAMMA1_44]));
        assert!(!z_bound_ok(&[GAMMA1_44 - BETA_44]));
        assert!(z_bound_ok(&[GAMMA1_44 - BETA_44 - 1]));
    }

    #[test]
    fn live_signature_challenge_has_the_right_weight() {
        let keys = crate::Keypair::dilithium2();
        let message = b"CIP_proof||event_id";
        let sig = crate::sign2(&keys.secret, message);
        assert!(crate::verify2(&keys.public, message, &sig));
        let poly = sample_in_ball(TAU_44, &sig[..32]);
        assert_eq!(poly.iter().filter(|coef| **coef != 0).count(), TAU_44);
    }
}
