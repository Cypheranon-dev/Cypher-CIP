# Consensus statement

Frozen against source. If this file and the code disagree, the code is the rule and this file is wrong. Mainnet is not approved.

## In consensus

| Rule | Source |
|---|---|
| Spend public inputs, 24 little-endian field words | `PublicInputs::to_u64s` |
| Note, nullifier, output, event are Poseidon2 with domains 1, 2, 4 | `note_commitment`, `nullifier_of`, `event_digest` |
| Note tree is depth 3, 8 leaves, `parent(left, right)` | `CipAir`, `LEAVES` |
| Proof options are exactly 84 queries, blowup 8, grinding 20, quadratic extension | `proof_options`, `verify` |
| Amounts are 32 bits. `amount_in = amount_out + fee` | `prepare` |
| Coinbase flag 1 forces `payload == amount_in` inside the AIR. The node also checks height and the subsidy | `CipAir`, `node` coinbase checks |
| User and envelope signatures are ML-DSA over `domain \|\| proof bytes \|\| public words` | `user_message`, `envelope_message`, `fips204` |
| Subsidy is the iterated per-block floor. Year 0 pays 1,522,069 | `block_reward` |
| A heavier chain is more cumulative work, not a greater height | chain selection |
| Wire magic `CYPH1`. A length-prefixed blob above 1,048,576 bytes is rejected. More than 10,000 blocks is rejected | `wire.rs` |
| Network id is `cypher-testnet-0`. An announcement is signed over the network id and the block id | `runtime.rs` |
| A foreign tip needs two distinct peer subnets. At most two peers per IPv4 /24 or IPv6 /64 | `runtime.rs` |

## Research, not consensus

| Item | Why it is not a rule |
|---|---|
| `fips204_parts` | Native NTT, challenge, hint, and norm tests. Signature acceptance is the `fips204` crate. |
| `fri_minimal`, the fold projection, `fri_query` | One projection and one native Merkle opening. Not a recursive verifier. |
| `padded_path`, `layout.rs` | Not `CipAir`. Production depth is 3, not 20. |
| `lite` router | Not the spend circuit. |
| Depth 4 notes | Design only. |

## Known-answer vector

`spend_public_vector` locks these 24 words: `17422393641974232522, 11847611350892526827, 15203809105004383822, 16616858856428153576, 13165593526652106148, 16649115650749298097, 15255582654371940081, 16814958921642242542, 9292480593709203643, 14960701456717768625, 4763396051403612717, 6100323806607136979, 1347310810130212479, 7612444368315131247, 9366514048622261611, 6174392763805024743, 4, 2, 10, 1, 2, 3, 4, 0`.
