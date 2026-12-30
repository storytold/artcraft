'use strict';
const assert = require('assert');
const W = require('./wedgeBonds');

let passed = 0;
function test(name, fn) { fn(); passed++; console.log(`  ok  ${name}`); }

console.log('wedgeBonds');

test('makeStereoBond puts the narrow end on the start atom', () => {
  const b = W.makeStereoBond(1, 10, 20, 'wedge');
  assert.strictEqual(b.a, 10);
  assert.strictEqual(b.b, 20);
  assert.strictEqual(b.stereo, 'wedge');
  assert.strictEqual(b.order, 1);
});

test('makeStereoBond rejects unknown tools and self-bonds', () => {
  assert.throws(() => W.makeStereoBond(1, 1, 2, 'bond'), RangeError);
  assert.throws(() => W.makeStereoBond(1, 3, 3, 'hash'), RangeError);
});

test('setStereo forces single order and rejects unknown styles', () => {
  const dbl = { id: 1, a: 1, b: 2, order: 2, stereo: 'none' };
  const w = W.setStereo(dbl, 'wedge');
  assert.strictEqual(w.order, 1);
  assert.strictEqual(w.stereo, 'wedge');
  assert.strictEqual(dbl.order, 2, 'input must not be mutated');
  assert.throws(() => W.setStereo(dbl, 'dash'), RangeError);
});

test('flipStereo swaps narrow and wide ends for stereo bonds only', () => {
  const w = { id: 1, a: 1, b: 2, order: 1, stereo: 'wedge' };
  const f = W.flipStereo(w);
  assert.strictEqual(f.a, 2);
  assert.strictEqual(f.b, 1);
  const plain = { id: 2, a: 1, b: 2, order: 2, stereo: 'none' };
  assert.strictEqual(W.flipStereo(plain), plain);
});

test('applyStereoTool adds, then flips, the same style', () => {
  const plain = { id: 1, a: 1, b: 2, order: 1, stereo: 'none' };
  const added = W.applyStereoTool(plain, 'wedge');
  assert.strictEqual(added.stereo, 'wedge');
  assert.strictEqual(added.a, 1);
  const flipped = W.applyStereoTool(added, 'wedge');
  assert.strictEqual(flipped.a, 2);
  assert.strictEqual(flipped.stereo, 'wedge');
});

test('applyStereoTool switches wedge to hash without flipping', () => {
  const w = { id: 1, a: 1, b: 2, order: 1, stereo: 'wedge' };
  const h = W.applyStereoTool(w, 'hash');
  assert.strictEqual(h.stereo, 'hash');
  assert.strictEqual(h.a, 1);
});

test('cycleBondOrder converts stereo to plain, then cycles 1 -> 2 -> 3 -> 1', () => {
  const w = { id: 1, a: 1, b: 2, order: 1, stereo: 'wedge' };
  const plain = W.cycleBondOrder(w);
  assert.strictEqual(plain.stereo, 'none');
  assert.strictEqual(W.cycleBondOrder(plain).order, 2);
  assert.strictEqual(W.cycleBondOrder({ ...plain, order: 2 }).order, 3);
  assert.strictEqual(W.cycleBondOrder({ ...plain, order: 3 }).order, 1);
});

test('wedgePolygon: tip at A, base perpendicular to A-B at B, width 2*halfWidth', () => {
  const poly = W.wedgePolygon({ x: 0, y: 0 }, { x: 10, y: 0 }, 6);
  assert.deepStrictEqual(poly[0], { x: 0, y: 0 });
  // A-B points along +x, so the normal is (0, 1)
  assert.ok(Math.abs(poly[1].x - 10) < 1e-9 && Math.abs(poly[1].y - 6) < 1e-9);
  assert.ok(Math.abs(poly[2].x - 10) < 1e-9 && Math.abs(poly[2].y + 6) < 1e-9);
});

test('hashSegments: count matches and widths grow from narrow to wide', () => {
  const segs = W.hashSegments({ x: 0, y: 0 }, { x: 10, y: 0 }, { halfWidth: 6, segments: 4 });
  assert.strictEqual(segs.length, 4);
  const widths = segs.map(s => Math.hypot(s.x1 - s.x2, s.y1 - s.y2));
  for (let i = 1; i < widths.length; i++) assert.ok(widths[i] > widths[i - 1]);
  assert.ok(Math.abs(widths[3] - 12) < 1e-9, 'last hash spans full wide-end width');
});

test('zero-length bonds throw instead of producing NaN geometry', () => {
  assert.throws(() => W.wedgePolygon({ x: 1, y: 1 }, { x: 1, y: 1 }), RangeError);
});

test('distanceToSegment handles interior, endpoint and degenerate cases', () => {
  const A = { x: 0, y: 0 }, B = { x: 10, y: 0 };
  assert.strictEqual(W.distanceToSegment({ x: 5, y: 3 }, A, B), 3);
  assert.strictEqual(W.distanceToSegment({ x: 14, y: 0 }, A, B), 4);
  assert.strictEqual(W.distanceToSegment({ x: 3, y: 4 }, A, A), 5);
});

test('hitTestBond returns the nearest bond within tolerance, or null', () => {
  const atoms = new Map([[1, { id: 1, x: 0, y: 0 }], [2, { id: 2, x: 10, y: 0 }], [3, { id: 3, x: 0, y: 10 }]]);
  const bonds = [{ id: 'far', a: 1, b: 2 }, { id: 'near', a: 1, b: 3 }];
  assert.strictEqual(W.hitTestBond(bonds, atoms, { x: 5, y: 1 }), 'far');
  assert.strictEqual(W.hitTestBond(bonds, atoms, { x: 50, y: 50 }), null);
  assert.strictEqual(W.hitTestBond(bonds, atoms, { x: 0, y: 5 }), 'near');
});

test('convertToWedge turns a single plain bond into a wedge, keeping the narrow end on a', () => {
  const single = { id: 1, a: 4, b: 5, order: 1, stereo: 'none' };
  const r = W.convertToWedge(single);
  assert.strictEqual(r.ok, true);
  assert.strictEqual(r.bond.stereo, 'wedge');
  assert.strictEqual(r.bond.a, 4);
  assert.strictEqual(r.bond.order, 1);
  assert.strictEqual(single.stereo, 'none', 'input must not be mutated');
});

test('convertToWedge rejects double and triple bonds', () => {
  for (const order of [2, 3]) {
    const r = W.convertToWedge({ id: 1, a: 1, b: 2, order, stereo: 'none' });
    assert.strictEqual(r.ok, false);
    assert.match(r.reason, /Only single bonds/);
  }
});

test('convertToWedge reports existing wedges and switches hashes to wedges', () => {
  const already = W.convertToWedge({ id: 1, a: 1, b: 2, order: 1, stereo: 'wedge' });
  assert.strictEqual(already.ok, false);
  assert.match(already.reason, /already a wedge/);
  const fromHash = W.convertToWedge({ id: 1, a: 1, b: 2, order: 1, stereo: 'hash' });
  assert.strictEqual(fromHash.ok, true);
  assert.strictEqual(fromHash.bond.stereo, 'wedge');
});

test('convertToStereo makes a single bond a hash and rejects double bonds', () => {
  const r = W.convertToStereo({ id: 1, a: 1, b: 2, order: 1, stereo: 'none' }, 'hash');
  assert.strictEqual(r.ok, true);
  assert.strictEqual(r.bond.stereo, 'hash');
  const d = W.convertToStereo({ id: 1, a: 1, b: 2, order: 2, stereo: 'none' }, 'hash');
  assert.strictEqual(d.ok, false);
  assert.match(d.reason, /Only single bonds/);
});

test('convertToStereo reports an existing stereo of the same style', () => {
  const r = W.convertToStereo({ id: 1, a: 1, b: 2, order: 1, stereo: 'hash' }, 'hash');
  assert.strictEqual(r.ok, false);
  assert.match(r.reason, /already a hash/);
});

test('describeStereo gives narrow and wide ends for stereo bonds, null otherwise', () => {
  const w = { id: 1, a: 7, b: 9, order: 1, stereo: 'wedge' };
  assert.strictEqual(W.describeStereo(w, id => `C${id}`), 'Wedge: narrow end at C7, wide end at C9');
  assert.strictEqual(W.describeStereo({ ...w, stereo: 'none' }), null);
});

console.log(`\n${passed} wedgeBonds tests passed`);
