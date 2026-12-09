/** Width-8 Poseidon2 over Goldilocks. Matches Plonky3's default permutation. Not a STARK. */

const P = (1n << 64n) - (1n << 32n) + 1n;

function field(x) {
  const r = x % P;
  return r >= 0n ? r : r + P;
}

function add(a, b) {
  return field(a + b);
}

function mul(a, b) {
  return field(a * b);
}

function exp7(x) {
  const x2 = mul(x, x);
  const x4 = mul(x2, x2);
  return mul(mul(x4, x2), x);
}

const DIAG = [
  0xfffffffeffffffffn,
  0x1n,
  0x2n,
  0x7fffffff80000001n,
  0x3n,
  0x7fffffff80000000n,
  0xfffffffefffffffen,
  0xfffffffefffffffdn,
];

const RC_INITIAL = [
  [0xdd5743e7f2a5a5d9n, 0xcb3a864e58ada44bn, 0xffa2449ed32f8cdcn, 0x42025f65d6bd13een, 0x7889175e25506323n, 0x34b98bb03d24b737n, 0xbdcc535ecc4faa2an, 0x5b20ad869fc0d033n],
  [0xf1dda5b9259dfcb4n, 0x27515210be112d59n, 0x4227d1718c766c3fn, 0x26d333161a5bd794n, 0x49b938957bf4b026n, 0x4a56b5938b213669n, 0x1120426b48c8353dn, 0x6b323c3f10a56cadn],
  [0xce57d6245ddca6b2n, 0xb1fc8d402bba1eb1n, 0xb5c5096ca959bd04n, 0x6db55cd306d31f7fn, 0xc49d293a81cb9641n, 0x1ce55a4fe979719fn, 0xa92e60a9d178a4d1n, 0x002cc64973bcfd8cn],
  [0xcea721cce82fb11bn, 0xe5b55eb8098ece81n, 0x4e30525c6f1ddd66n, 0x43c6702827070987n, 0xaca68430a7b5762an, 0x3674238634df9c93n, 0x88cee1c825e33433n, 0xde99ae8d74b57176n],
];

const RC_FINAL = [
  [0x014ef1197d341346n, 0x9725e20825d07394n, 0xfdb25aef2c5bae3bn, 0xbe5402dc598c971en, 0x93a5711f04cdca3dn, 0xc45a9a5b2f8fb97bn, 0xfe8946a924933545n, 0x2af997a27369091cn],
  [0xaa62c88e0b294011n, 0x058eb9d810ce9f74n, 0xb3cb23eced349ae4n, 0xa3648177a77b4a84n, 0x43153d905992d95dn, 0xf4e2a97cda44aa4bn, 0x5baa2702b908682fn, 0x082923bdf4f750d1n],
  [0x98ae09a325893803n, 0xf8a6475077968838n, 0xceb0735bf00b2c5fn, 0x0a1a5d953888e072n, 0x2fcb190489f94475n, 0xb5be06270dec69fcn, 0x739cb934b09acf8bn, 0x537750b75ec7f25bn],
  [0xe9dd318bae1f3961n, 0xf7462137299efe1an, 0xb1f6b8eee9adb940n, 0xbdebcc8a809dfe6bn, 0x40fc1f791b178113n, 0x3ac1c3362d014864n, 0x9a016184bdb8aeban, 0x95f2394459fbc25en],
];

const RC_INTERNAL = [
  0x488897d85ff51f56n, 0x1140737ccb162218n, 0xa7eeb9215866ed35n, 0x9bd2976fee49fcc9n,
  0xc0c8f0de580a3fccn, 0x4fb2dae6ee8fc793n, 0x343a89f35f37395bn, 0x223b525a77ca72c8n,
  0x56ccb62574aaa918n, 0xc4d507d8027af9edn, 0xa080673cf0b7e95cn, 0xf0184884eb70dcf8n,
  0x044f10b0cb3d5c69n, 0xe9e3f7993938f186n, 0x1b761c80e772f459n, 0x606cec607a1b5facn,
  0x14a0c2e1d45f03cdn, 0x4eace8855398574fn, 0xf905ca7103eff3e6n, 0xf8c8f8d20862c059n,
  0xb524fe8bdd678e5an, 0xfbb7865901a1ec41n,
];

export const POSEIDON2_VECTOR = [
  0x020cf04a1b214d14n,
  0x84e14aaaeacaed25n,
  0x1ae0f640e81c7457n,
  0xa4d204cbaeb0d8a5n,
  0x0cf637b627b3a7ffn,
  0x788d304d948b486bn,
  0x7327133ea1949af4n,
  0xf415abb924da395bn,
];

function applyMat4(x) {
  const x0 = x[0];
  const x1 = x[1];
  const x2 = x[2];
  const x3 = x[3];
  const t01 = add(x0, x1);
  const t23 = add(x2, x3);
  const t0123 = add(t01, t23);
  const t01123 = add(t0123, x1);
  const t01233 = add(t0123, x3);
  x[3] = add(t01233, add(x0, x0));
  x[1] = add(t01123, add(x2, x2));
  x[0] = add(t01123, t01);
  x[2] = add(t01233, t23);
}

function externalLinear(state) {
  const left = state.slice(0, 4);
  const right = state.slice(4);
  applyMat4(left);
  applyMat4(right);
  for (let i = 0; i < 4; i++) {
    state[i] = left[i];
    state[4 + i] = right[i];
  }
  const sums = [0, 1, 2, 3].map((k) => add(state[k], state[4 + k]));
  for (let i = 0; i < 8; i++) state[i] = add(state[i], sums[i % 4]);
}

function externalRounds(state, rounds) {
  for (const rc of rounds) {
    for (let i = 0; i < 8; i++) state[i] = exp7(add(state[i], rc[i]));
    externalLinear(state);
  }
}

function internalLinear(state) {
  let sum = 0n;
  for (const limb of state) sum = add(sum, limb);
  for (let i = 0; i < 8; i++) state[i] = add(mul(state[i], DIAG[i]), sum);
}

export function poseidon2(input) {
  const state = input.map((limb) => field(limb));
  externalLinear(state);
  externalRounds(state, RC_INITIAL);
  for (const rc of RC_INTERNAL) {
    state[0] = exp7(add(state[0], rc));
    internalLinear(state);
  }
  externalRounds(state, RC_FINAL);
  return state;
}

export function compress(left, right) {
  return poseidon2([left, right, 0n, 0n, 0n, 0n, 0n, 0n])[0];
}

export function nullifierOf(key, rho) {
  return poseidon2([key, rho, 0n, 0n, 0n, 0n, 0n, 1n])[0];
}

export function toHex64(value) {
  return field(value).toString(16).padStart(16, "0");
}
