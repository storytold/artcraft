/* 3D structure checks, written from scratch. Works on a molecule whose atoms have x, y, z (Angstrom). */
(function (root) {
  'use strict';
  const C = root.Chem || (typeof require !== 'undefined' ? require('./chem.js') : null);
  // covalent radii (Cordero et al. 2008) and van der Waals radii (Bondi), Angstrom
  const RC = { H: .31, B: .84, C: .76, N: .71, O: .66, F: .57, Si: 1.11, P: 1.07, S: 1.05, Cl: 1.02, Se: 1.2, As: 1.19, Br: 1.2, I: 1.39, Li: 1.28, Na: 1.66, K: 2.03, Mg: 1.41, Ca: 1.76, Al: 1.21, Fe: 1.32, Cu: 1.32, Zn: 1.22 };
  const RV = { H: 1.2, C: 1.7, N: 1.55, O: 1.52, F: 1.47, P: 1.8, S: 1.8, Cl: 1.75, Br: 1.85, I: 1.98, B: 1.92, Si: 2.1, Se: 1.9, As: 1.85 };
  const METAL = new Set(['Li', 'Na', 'K', 'Mg', 'Ca', 'Al', 'Fe', 'Cu', 'Zn']);
  const rc = (e) => RC[e] || 1.5, rv = (e) => RV[e] || 1.8;
  const sub = (a, b) => [a.x - b.x, a.y - b.y, (a.z || 0) - (b.z || 0)];
  const dot = (u, v) => u[0] * v[0] + u[1] * v[1] + u[2] * v[2];
  const len = (u) => Math.sqrt(dot(u, u));
  const cross = (u, v) => [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];

  function check(mol) {
    const items = [], A = mol.atoms, n = A.length;
    const add = (level, msg, atoms, bonds) => items.push({ level, msg, atoms: atoms || [], bonds: bonds || [] });
    if (!n) return { items: [{ level: 'warn', msg: 'No structure to check.', atoms: [], bonds: [] }], errors: 0, warnings: 1 };
    if (!C.is3D(mol)) {
      add('error', 'All atoms lie in one plane (z = 0): this is a 2D drawing. Use Generate 3D first.');
      return summarize(items);
    }
    const adj = C.neighbors(mol), D = (i, j) => len(sub(A[i], A[j]));
    // dist-2 / dist-3 topology
    const near = adj.map(() => new Set()); // atoms within 2 bonds
    for (let i = 0; i < n; i++) for (const [j] of adj[i]) { near[i].add(j); for (const [k] of adj[j]) near[i].add(k); }
    // 1. overlapping atoms
    for (let i = 0; i < n; i++) for (let j = i + 1; j < n; j++) {
      const d = D(i, j);
      if (d < 0.4) add('error', 'Atoms ' + lab(i) + ' and ' + lab(j) + ' overlap (' + d.toFixed(2) + ' \u00c5).', [i, j]);
    }
    // 2. implicit hydrogens
    const noH = [];
    for (let i = 0; i < n; i++) if (A[i].el !== 'H' && C.implicitH(mol, i) > 0) noH.push(i);
    if (noH.length) add('warn', noH.length + ' atom(s) have implicit hydrogens that have no 3D position. Use Add H.', noH);
    // 3. bond lengths
    mol.bonds.forEach((b, bi) => {
      const ea = A[b.a].el, eb = A[b.b].el; if (METAL.has(ea) || METAL.has(eb)) return;
      const f = b.order === 3 ? 0.8 : b.order === 2 ? 0.9 : 1, exp = (rc(ea) + rc(eb)) * f, d = D(b.a, b.b), dev = Math.abs(d - exp);
      if (dev > 0.35) add('error', 'Bond ' + lab(b.a) + '\u2013' + lab(b.b) + ' is ' + d.toFixed(2) + ' \u00c5 (expected about ' + exp.toFixed(2) + ').', [b.a, b.b], [bi]);
      else if (dev > 0.18) add('warn', 'Bond ' + lab(b.a) + '\u2013' + lab(b.b) + ' is ' + d.toFixed(2) + ' \u00c5 (expected about ' + exp.toFixed(2) + ').', [b.a, b.b], [bi]);
    });
    // 4. angles and 5. planarity of sp2 centres
    for (let c = 0; c < n; c++) {
      const nb = adj[c]; if (nb.length < 2 || METAL.has(A[c].el)) continue;
      const orders = nb.map(([, bi]) => mol.bonds[bi].order), triple = orders.includes(3), dbl = orders.filter((o) => o === 2).length;
      const ideal = triple || dbl > 1 ? 180 : dbl ? 120 : 109.5;
      for (let p = 0; p < nb.length; p++) for (let q = p + 1; q < nb.length; q++) {
        const i = nb[p][0], j = nb[q][0];
        const small = adj[i].some(([k]) => k === j) || adj[i].some(([k]) => k !== c && adj[j].some(([m]) => m === k));
        const u = sub(A[i], A[c]), v = sub(A[j], A[c]), cs = dot(u, v) / (len(u) * len(v) || 1);
        const ang = Math.acos(Math.max(-1, Math.min(1, cs))) * 180 / Math.PI;
        if (ang < 70) add('error', 'Angle ' + lab(i) + '\u2013' + lab(c) + '\u2013' + lab(j) + ' is only ' + ang.toFixed(0) + '\u00b0.', [i, c, j]);
        else if (!small && Math.abs(ang - ideal) > 45) add('error', 'Angle ' + lab(i) + '\u2013' + lab(c) + '\u2013' + lab(j) + ' is ' + ang.toFixed(0) + '\u00b0 (expected about ' + ideal + '\u00b0).', [i, c, j]);
        else if (!small && Math.abs(ang - ideal) > 25 && !(A[c].el === 'S' || A[c].el === 'P')) add('warn', 'Angle ' + lab(i) + '\u2013' + lab(c) + '\u2013' + lab(j) + ' is ' + ang.toFixed(0) + '\u00b0 (expected about ' + ideal + '\u00b0).', [i, c, j]);
      }
      if (nb.length === 3 && dbl === 1) {
        const [i, j, k] = nb.map((x) => x[0]), nrm = cross(sub(A[j], A[i]), sub(A[k], A[i])), nl = len(nrm);
        if (nl > 1e-6) { const off = Math.abs(dot(sub(A[c], A[i]), nrm)) / nl; if (off > 0.25) add('warn', 'Double-bonded atom ' + lab(c) + ' is ' + off.toFixed(2) + ' \u00c5 out of plane.', [c]); }
      }
    }
    // 6. non-bonded clashes (separated by 3+ bonds)
    const clashes = [];
    for (let i = 0; i < n; i++) for (let j = i + 1; j < n; j++) {
      if (near[i].has(j)) continue;
      const d = D(i, j), s = rv(A[i].el) + rv(A[j].el);
      if (d < 0.4) continue;
      if (d < 0.55 * s) clashes.push(['error', i, j, d, s]); else if (d < 0.68 * s) clashes.push(['warn', i, j, d, s]);
    }
    clashes.sort((x, y) => x[3] / x[4] - y[3] / y[4]).slice(0, 12).forEach(([lv, i, j, d]) => add(lv, 'Close contact ' + lab(i) + '\u2026' + lab(j) + ': ' + d.toFixed(2) + ' \u00c5 (van der Waals overlap).', [i, j]));
    if (clashes.length > 12) add('warn', (clashes.length - 12) + ' more close contacts not listed.');
    const r = summarize(items);
    if (!r.errors && !r.warnings) add('ok', 'No problems found: bond lengths, angles, planarity and contacts all look reasonable.');
    return summarize(items);
    function lab(i) { return A[i].el + (i + 1); }
  }
  function summarize(items) {
    return { items, errors: items.filter((i) => i.level === 'error').length, warnings: items.filter((i) => i.level === 'warn').length };
  }
  root.Chem3D = { check };
  if (typeof module !== 'undefined') module.exports = root.Chem3D;
})(typeof window !== 'undefined' ? window : globalThis);
