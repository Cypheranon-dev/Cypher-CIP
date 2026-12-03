# Production path

**Not a mainnet launch.** This is the nesting the current code can actually prove. Blockers that this page does not close stay open.

## What research says to build

Putting FIPS 204 inside the Goldilocks AIR is the expensive path, not the convenient one. ML-DSA arithmetic is modulo `q = 8380417`. The spend field is Goldilocks. Each product needs a non-native quotient and remainder. A 256-point NTT is 1,024 butterflies, and verification uses several of them plus the challenge polynomial, hints, and norm checks. As of late 2026, OpenZeppelin's Cairo post-quantum suite still marks ML-DSA-44 verification as an unmeasured stub, while a Falcon-512 account check is on the order of 14 million Cairo steps. A verifier written for this session would not be FIPS 204.

The path that matches the code:

1. The spend is the production Winterfell AIR: depth 3, 8 leaves. `verify` runs FRI over that trace. That is native FRI verification, not a second AIR re-executing FRI.
2. The Dilithium2 user signature and the Dilithium5 envelope are over `domain || proof bytes || public inputs`. The proof sits inside the signature. Flipping a proof byte makes both signatures fail.
3. The first lane of the Poseidon2 key commitment is the STARK payload. The node rejects a signature whose key does not open that lane. The signature equations themselves stay outside the AIR.
4. A foreign tip is accepted only when configured peers span two IPv4 /24s or IPv6 /64s. Extending the current tip does not need that quorum. One subnet cannot install a fork. An attacker with many subnets still can. This is not eclipse resistance.

## Still open

- NTT, challenge, hints, and norm checks inside a STARK.
- A recursive verifier. Each spend is still verified on its own.
- Peer discovery, Sybil resistance, and eclipse resistance beyond the two-subnet fork rule.
- An anonymity set larger than 8 leaves.
- An external audit.

Mainnet is not approved.
