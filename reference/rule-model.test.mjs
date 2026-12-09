import assert from "node:assert/strict";
import test from "node:test";
import { POSEIDON2_VECTOR, compress, nullifierOf, poseidon2 } from "./poseidon2.mjs";

test("width-8 Poseidon2 matches the Plonky3 Goldilocks vector", () => {
  const got = poseidon2([0n, 1n, 2n, 3n, 4n, 5n, 6n, 7n]);
  assert.deepEqual(got, POSEIDON2_VECTOR);
});

test("a removed miner key changes the Poseidon2 root, and rho changes the nullifier", () => {
  const leaves = [1n, 2n, 3n, 4n, 5n, 6n, 7n, 8n];
  const root = (layer) => {
    let current = layer;
    while (current.length > 1) {
      const next = [];
      for (let i = 0; i < current.length; i += 2) next.push(compress(current[i], current[i + 1]));
      current = next;
    }
    return current[0];
  };
  const dropped = leaves.slice();
  dropped[3] = 0n;
  assert.notEqual(root(dropped), root(leaves));
  assert.notEqual(nullifierOf(4n, 1n), nullifierOf(4n, 2n));
});
