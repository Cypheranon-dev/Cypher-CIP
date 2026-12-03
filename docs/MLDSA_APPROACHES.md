# ML-DSA in the STARK: three approaches

**Status: comparison only. Blocker 1 is not closed. No approach below verifies an ML-DSA signature inside the AIR.**

ML-DSA arithmetic is modulo `q = 8380417`. The spend AIR is Goldilocks. A coefficient is not a Goldilocks field element, so each product needs an explicit quotient and a remainder in `0..q`.

| Approach | Code | Signature equations in the AIR | What a test proves |
| --- | --- | --- | --- |
| External verify | `mldsa::verify_mldsa_spend` plus the node’s FIPS 204 check | No | The committed key is the key that signed. The proof does not contain the signature equations. This is the production path. |
| Non-native multiply | `mldsa_approaches::mul_relation` | No | `a*b = q*quot + rem` with `rem < q`. A bad quotient or `rem >= q` fails. One multiply is not a verifier. |
| NTT butterfly | `mldsa_approaches::butterfly` and `dft8` | No | `zeta = 1753` is a 512-th root. One butterfly inverts. A length-8 DFT round-trips. One length-256 NTT is 1,024 butterflies. ML-DSA-44 verification uses several NTTs, then hint recovery and infinity-norm checks. |

`norm_ok` checks the centered coefficient, not the raw residue. `q - 1` is `-1` and is inside `gamma1 = 2^17`. `gamma1` itself is rejected. A range check on the unreduced coefficient would accept and reject the wrong values.

## What is not implemented

- A Winterfell trace that lays out those multiplies.
- NTT of a real signature polynomial.
- Challenge polynomial `c`, hint decompression, or `w1` high bits.
- A proof that a Dilithium2 or Dilithium5 signature verifies.

Until those exist and match FIPS 204 known-answer vectors, the node check stays outside the proof.
