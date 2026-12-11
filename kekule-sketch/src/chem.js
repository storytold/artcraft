/* Chem core: written from scratch. Model: {atoms:[{el,x,y,charge,h?}], bonds:[{a,b,order}]}
   Coordinates are in "bond units" where a standard bond is 1.5. y grows downward (screen). */
(function (root) {
  'use strict';
  // symbol: [average mass, [valences], shift-kind]
  const EL = {
    H: [1.008, [1], 'n'], B: [10.81, [3], 'b'], C: [12.011, [4], 'c'], N: [14.007, [3], 'n'],
    O: [15.999, [2], 'n'], F: [18.998, [1], 'n'], Si: [28.086, [4], 'c'], P: [30.974, [3, 5], 'n'],
    S: [32.06, [2, 4, 6], 'n'], Cl: [35.45, [1], 'n'], Br: [79.904, [1], 'n'], I: [126.904, [1], 'n'],
    Se: [78.971, [2, 4, 6], 'n'], As: [74.922, [3, 5], 'n'],
    Li: [6.94, [], 'm'], Na: [22.99, [], 'm'], K: [39.098, [], 'm'], Mg: [24.305, [], 'm'],
    Ca: [40.078, [], 'm'], Al: [26.982, [], 'm'], Fe: [55.845, [], 'm'], Cu: [63.546, [], 'm'], Zn: [65.38, [], 'm'],
  };
  const ORGANIC = new Set(['B', 'C', 'N', 'O', 'P', 'S', 'F', 'Cl', 'Br', 'I']);

  const newMol = () => ({ atoms: [], bonds: [] });
  const clone = (m) => JSON.parse(JSON.stringify(m));

  function neighbors(mol) {
    const adj = mol.atoms.map(() => []);
    mol.bonds.forEach((b, i) => { adj[b.a].push([b.b, i]); adj[b.b].push([b.a, i]); });
    return adj;
  }
  function bondSum(mol, i) {
    let s = 0;
    for (const b of mol.bonds) if (b.a === i || b.b === i) s += b.order;
    return Math.ceil(s - 1e-9);
  }
  function shiftFor(a) {
    const kind = (EL[a.el] || [0, [], 'm'])[2], q = a.charge || 0;
    if (kind === 'n') return q;
    if (kind === 'c') return -Math.abs(q);
    if (kind === 'b') return -q;
    return 0;
  }
  // Hydrogens attached to atom i (explicit if set from a bracket atom, else implied by valence)
  function implicitH(mol, i) {
    const a = mol.atoms[i];
    if (a.h !== undefined) return a.h;
    const e = EL[a.el]; if (!e || !e[1].length) return 0;
    const sum = bondSum(mol, i), sh = shiftFor(a);
    for (const v of e[1]) if (v + sh >= sum) return Math.max(0, v + sh - sum);
    return 0;
  }
  function valenceOk(mol, i) {
    const a = mol.atoms[i], e = EL[a.el]; if (!e || !e[1].length) return true;
    const sum = bondSum(mol, i) + (a.h || 0), sh = shiftFor(a);
    return e[1].some((v) => v + sh >= sum) && (a.charge || 0) >= -4;
  }

  function formulaParts(mol) {
    const cnt = {}; let q = 0, mass = 0;
    mol.atoms.forEach((a, i) => {
      cnt[a.el] = (cnt[a.el] || 0) + 1; q += a.charge || 0;
      const h = implicitH(mol, i); if (h) cnt.H = (cnt.H || 0) + h;
    });
    for (const [el, n] of Object.entries(cnt)) mass += n * (EL[el] ? EL[el][0] : 0);
    const keys = Object.keys(cnt);
    const hasC = 'C' in cnt;
    keys.sort((x, y) => {
      if (hasC) { if (x === 'C') return -1; if (y === 'C') return 1; if (x === 'H') return -1; if (y === 'H') return 1; }
      return x < y ? -1 : 1;
    });
    let f = keys.map((k) => k + (cnt[k] > 1 ? cnt[k] : '')).join('');
    if (q) f += (Math.abs(q) > 1 ? Math.abs(q) : '') + (q > 0 ? '+' : '-');
    return { formula: f, mass, charge: q, counts: cnt };
  }

  /* ---------- Kekulization (aromatic order 1.5 -> alternating 1/2) ---------- */
  function kekulize(mol) {
    const ar = mol.bonds.filter((b) => b.order === 1.5);
    if (!ar.length) return true;
    const n = mol.atoms.length, deg = new Array(n).fill(0), exo = new Array(n).fill(false);
    for (const b of mol.bonds) { deg[b.a]++; deg[b.b]++; if (b.order >= 2) exo[b.a] = exo[b.b] = true; }
    const inAr = new Set(), need = new Array(n).fill(false), per = mol.atoms.map(() => []);
    ar.forEach((b) => { inAr.add(b.a); inAr.add(b.b); per[b.a].push(b); per[b.b].push(b); });
    for (const i of inAr) {
      const a = mol.atoms[i];
      if (['O', 'S', 'Se'].includes(a.el) || exo[i]) continue;
      if (a.el === 'N' || a.el === 'P' || a.el === 'As') need[i] = !(a.h > 0) && deg[i] + (a.h || 0) <= 2 + ((a.charge || 0) > 0 ? 1 : 0);
      else need[i] = true;
    }
    const matched = new Array(n).fill(false), dbl = new Set();
    const solve = () => {
      const i = [...inAr].find((k) => need[k] && !matched[k]);
      if (i === undefined) return true;
      for (const b of per[i]) {
        const o = b.a === i ? b.b : b.a;
        if (need[o] && !matched[o]) {
          matched[i] = matched[o] = true; dbl.add(b);
          if (solve()) return true;
          matched[i] = matched[o] = false; dbl.delete(b);
        }
      }
      return false;
    };
    const ok = solve();
    ar.forEach((b) => { b.order = ok && dbl.has(b) ? 2 : 1; });
    return ok;
  }

  /* ---------- SMILES ---------- */
  function atomSmiles(mol, i) {
    const a = mol.atoms[i], q = a.charge || 0;
    if (ORGANIC.has(a.el) && !q && a.h === undefined) return a.el;
    const h = implicitH(mol, i);
    let s = '[' + a.el;
    if (h) s += 'H' + (h > 1 ? h : '');
    if (q) s += (q > 0 ? '+' : '-') + (Math.abs(q) > 1 ? Math.abs(q) : '');
    return s + ']';
  }
  function toSmiles(mol) {
    const n = mol.atoms.length; if (!n) return '';
    const adj = neighbors(mol), seen = new Array(n).fill(false), usedBond = new Set();
    const kids = adj.map(() => []), rc = adj.map(() => []), size = new Array(n).fill(1);
    const roots = [];
    const dfs = (i, pb) => {
      seen[i] = true;
      for (const [o, bi] of adj[i]) {
        if (bi === pb || usedBond.has(bi)) continue;
        usedBond.add(bi);
        if (!seen[o]) { kids[i].push([o, bi]); dfs(o, bi); size[i] += size[o]; }
        else { rc[i].push(bi); rc[o].push(bi); }
      }
    };
    for (let i = 0; i < n; i++) if (!seen[i]) { roots.push(i); dfs(i, -1); }
    const open = {}, free = []; let next = 1;
    const sym = (bi) => ({ 2: '=', 3: '#' }[mol.bonds[bi].order] || '');
    const rnum = (d) => (d > 9 ? '%' + d : '' + d);
    const emit = (i) => {
      let s = atomSmiles(mol, i);
      for (const bi of rc[i]) {
        if (open[bi] === undefined) {
          const d = free.length ? free.sort((x, y) => x - y).shift() : next++;
          open[bi] = d; s += sym(bi) + rnum(d);
        } else { s += rnum(open[bi]); free.push(open[bi]); delete open[bi]; }
      }
      const ch = kids[i].slice().sort((x, y) => size[x[0]] - size[y[0]]);
      ch.forEach(([o, bi], k) => {
        const part = sym(bi) + emit(o);
        s += k < ch.length - 1 ? '(' + part + ')' : part;
      });
      return s;
    };
    return roots.map(emit).join('.');
  }

  function parseSmiles(str) {
    const mol = newMol(), arom = [], stack = [], ring = {};
    let prev = -1, pend = null, i = 0;
    const BO = { '-': 1, '=': 2, '#': 3, ':': 1.5 };
    const add = (el, extra, isArom) => {
      mol.atoms.push(Object.assign({ el, x: 0, y: 0, charge: 0 }, extra)); arom.push(!!isArom);
      const k = mol.atoms.length - 1;
      if (prev >= 0) mol.bonds.push({ a: prev, b: k, order: pend != null ? pend : (arom[prev] && isArom ? 1.5 : 1) });
      pend = null; prev = k;
    };
    const cap = (s) => s[0].toUpperCase() + s.slice(1);
    str = str.trim().split(/\s+/)[0] || '';
    while (i < str.length) {
      const c = str[i];
      if (c === '(') { stack.push(prev); i++; }
      else if (c === ')') { prev = stack.pop(); if (prev === undefined) throw new Error('Unbalanced )'); i++; }
      else if (c === '.') { prev = -1; pend = null; i++; }
      else if (BO[c]) { pend = BO[c]; i++; }
      else if (c === '/' || c === '\\') i++;
      else if (/\d/.test(c) || c === '%') {
        let num;
        if (c === '%') { num = +str.substr(i + 1, 2); i += 3; } else { num = +c; i++; }
        if (prev < 0) throw new Error('Ring digit without atom');
        if (ring[num]) {
          const r = ring[num], ord = pend != null ? pend : r.order != null ? r.order : (arom[r.atom] && arom[prev] ? 1.5 : 1);
          mol.bonds.push({ a: r.atom, b: prev, order: ord }); delete ring[num];
        } else ring[num] = { atom: prev, order: pend };
        pend = null;
      } else if (c === '[') {
        const j = str.indexOf(']', i); if (j < 0) throw new Error('Missing ]');
        const m = /^(\d+)?([A-Za-z][a-z]?)(@@?)?(?:H(\d*))?([+-]+|[+-]\d+)?(?::\d+)?$/.exec(str.slice(i + 1, j));
        if (!m) throw new Error('Bad bracket atom: ' + str.slice(i, j + 1));
        let sym = m[2], isArom = false;
        if (sym[0] === sym[0].toLowerCase()) { isArom = true; sym = cap(sym); }
        if (!EL[sym]) throw new Error('Unknown element ' + sym);
        let q = 0;
        if (m[5]) q = /\d/.test(m[5]) ? parseInt(m[5], 10) : (m[5][0] === '+' ? m[5].length : -m[5].length);
        const h = m[4] !== undefined ? (m[4] === '' ? 1 : +m[4]) : 0;
        add(sym, { charge: q, h }, isArom); i = j + 1;
      } else {
        const two = str.substr(i, 2);
        if (two === 'Cl' || two === 'Br') { add(two); i += 2; }
        else if ('BCNOPSFI'.includes(c)) { add(c); i++; }
        else if ('bcnops'.includes(c)) { add(c.toUpperCase(), {}, true); i++; }
        else throw new Error('Unexpected "' + c + '" at position ' + (i + 1));
      }
    }
    if (stack.length) throw new Error('Unbalanced (');
    if (Object.keys(ring).length) throw new Error('Unclosed ring');
    if (!mol.atoms.length) throw new Error('Empty SMILES');
    if (!kekulize(mol)) mol.warn = 'Could not assign alternating double bonds to the aromatic system.';
    return mol;
  }

  /* ---------- Molfile (V2000) ---------- */
  const pad = (s, w) => String(s).padStart(w, ' ');
  function toMolfile(mol, name) {
    const L = ['' + (name || 'Structure'), '  KekuleSketch', ''];
    L.push(pad(mol.atoms.length, 3) + pad(mol.bonds.length, 3) + '  0  0  0  0  0  0  0  0999 V2000');
    for (const a of mol.atoms)
      L.push(a.x.toFixed(4).padStart(10) + (-a.y).toFixed(4).padStart(10) + (a.z || 0).toFixed(4).padStart(10) + ' ' + a.el.padEnd(3) + ' 0  0  0  0  0  0  0  0  0  0  0  0');
    for (const b of mol.bonds) L.push(pad(b.a + 1, 3) + pad(b.b + 1, 3) + pad(b.order, 3) + '  ' + (b.stereo === 'wedge' ? '1' : b.stereo === 'hash' ? '6' : '0'));
    const ch = mol.atoms.map((a, i) => [i + 1, a.charge || 0]).filter((c) => c[1]);
    for (let k = 0; k < ch.length; k += 8)
      L.push('M  CHG' + pad(Math.min(8, ch.length - k), 3) + ch.slice(k, k + 8).map((c) => pad(c[0], 4) + pad(c[1], 4)).join(''));
    L.push('M  END');
    return L.join('\n') + '\n';
  }
  function parseMolfile(text) {
    const lines = text.replace(/\r/g, '').split('\n');
    if (lines.length < 4) throw new Error('Not a Molfile');
    const na = parseInt(lines[3].substr(0, 3), 10), nb = parseInt(lines[3].substr(3, 3), 10);
    if (!(na >= 0) || !(nb >= 0)) throw new Error('Bad counts line');
    const mol = newMol();
    const CODE = [0, 3, 2, 1, 0, -1, -2, -3];
    for (let k = 0; k < na; k++) {
      const l = lines[4 + k] || '';
      const el = l.substr(31, 3).trim();
      if (!EL[el]) throw new Error('Unsupported element "' + el + '"');
      mol.atoms.push({ el, x: parseFloat(l.substr(0, 10)), y: -parseFloat(l.substr(10, 10)), z: parseFloat(l.substr(20, 10)) || 0, charge: CODE[parseInt(l.substr(36, 3), 10) || 0] || 0 });
    }
    for (let k = 0; k < nb; k++) {
      const l = lines[4 + na + k] || '';
      const t = parseInt(l.substr(6, 3), 10);
      mol.bonds.push({ a: parseInt(l.substr(0, 3), 10) - 1, b: parseInt(l.substr(3, 3), 10) - 1, order: t === 4 ? 1.5 : Math.min(3, t) || 1, stereo: ({ 1: 'wedge', 6: 'hash' })[parseInt(l.substr(9, 3), 10)] || 'none' });
    }
    for (const l of lines.slice(4 + na + nb)) {
      if (l.startsWith('M  CHG')) {
        const c = parseInt(l.substr(6, 3), 10);
        for (let k = 0; k < c; k++) mol.atoms[parseInt(l.substr(10 + k * 8, 4), 10) - 1].charge = parseInt(l.substr(14 + k * 8, 4), 10);
      }
    }
    if (!kekulize(mol)) mol.warn = 'Aromatic bonds could not be kekulized.';
    if (is3D(mol)) mol.is3d = true; else rescale(mol);
    const a0 = mol.atoms[0];
    if (mol.atoms.length > 1 && mol.atoms.every((a) => Math.abs(a.x - a0.x) + Math.abs(a.y - a0.y) + Math.abs(a.z - a0.z) < 1e-6)) mol.nocoords = true;
    return mol;
  }
  function is3D(mol) { return mol.atoms.some((a) => Math.abs(a.z || 0) > 1e-3); }

  /* ---------- hydrogens (2D, native) ---------- */
  function addHydrogens(mol, hl) {
    hl = hl || 1.0; let added = 0; const n0 = mol.atoms.length;
    for (let i = 0; i < n0; i++) {
      const a = mol.atoms[i]; if (a.el === 'H') continue;
      const nh = implicitH(mol, i); delete a.h; if (!nh) continue;
      const angs = [];
      for (const b of mol.bonds) {
        const o = b.a === i ? b.b : b.b === i ? b.a : -1;
        if (o >= 0) angs.push(Math.atan2(mol.atoms[o].y - a.y, mol.atoms[o].x - a.x));
      }
      for (let k = 0; k < nh; k++) {
        let ang = 0;
        if (angs.length) {
          angs.sort((x, y) => x - y); let gap = -1;
          angs.forEach((g, j) => { const nx = j + 1 < angs.length ? angs[j + 1] : angs[0] + 2 * Math.PI; if (nx - g > gap) { gap = nx - g; ang = g + gap / 2; } });
        }
        angs.push(ang);
        mol.atoms.push({ el: 'H', x: a.x + hl * Math.cos(ang), y: a.y + hl * Math.sin(ang), z: 0, charge: 0 });
        mol.bonds.push({ a: i, b: mol.atoms.length - 1, order: 1 }); added++;
      }
    }
    return added;
  }
  function removeHydrogens(mol) {
    const adj = neighbors(mol), kill = new Set();
    mol.atoms.forEach((a, i) => { if (a.el === 'H' && !a.charge && adj[i].length === 1 && mol.atoms[adj[i][0][0]].el !== 'H') kill.add(i); });
    if (!kill.size) return 0;
    const map = []; let k = 0; mol.atoms.forEach((_, i) => { map[i] = kill.has(i) ? -1 : k++; });
    mol.atoms = mol.atoms.filter((_, i) => !kill.has(i));
    mol.bonds = mol.bonds.filter((b) => map[b.a] >= 0 && map[b.b] >= 0).map((b) => ({ a: map[b.a], b: map[b.b], order: b.order, stereo: b.stereo }));
    return kill.size;
  }

  function rescale(mol, target) {
    target = target || 1.5;
    if (!mol.bonds.length) return;
    let s = 0; for (const b of mol.bonds) s += Math.hypot(mol.atoms[b.a].x - mol.atoms[b.b].x, mol.atoms[b.a].y - mol.atoms[b.b].y);
    s /= mol.bonds.length; if (!s) return;
    const f = target / s; for (const a of mol.atoms) { a.x *= f; a.y *= f; }
  }

  /* ---------- 2D layout (zig-zag seed + spring relaxation) ---------- */
  function layout(mol, L) {
    L = L || 1.5;
    const n = mol.atoms.length; if (!n) return;
    const adj = neighbors(mol), seen = new Array(n).fill(false), par = new Array(n).fill(-1), tree = new Set();
    let offX = 0;
    const comps = [];
    for (let r = 0; r < n; r++) {
      if (seen[r]) continue;
      const comp = []; mol.atoms[r].x = 0; mol.atoms[r].y = 0;
      const place = (i, head, sign) => {
        seen[i] = true; comp.push(i);
        let k = 0;
        for (const [o, bi] of adj[i]) {
          if (seen[o]) continue;
          par[o] = i; tree.add(bi);
          const h = k === 0 ? head + sign * Math.PI / 3 : head - sign * Math.PI / 3 * (k % 2 ? 1 : -1) + (k > 2 ? Math.PI : 0);
          mol.atoms[o].x = mol.atoms[i].x + L * Math.cos(h); mol.atoms[o].y = mol.atoms[i].y + L * Math.sin(h);
          k++; place(o, h, -sign);
        }
      };
      place(r, 0, 1); comps.push(comp);
    }
    // seed isolated rings as regular polygons so springs start from a good shape
    const usedRing = new Set(), depthOf = (i) => { let d = 0; while (par[i] >= 0) { i = par[i]; d++; } return d; };
    const cc = new Array(n).fill(0), compOf = new Array(n).fill(0), ncl = {};
    comps.forEach((c, ci) => c.forEach((i) => { compOf[i] = ci; }));
    mol.bonds.forEach((b, bi) => { if (!tree.has(bi)) ncl[compOf[b.a]] = (ncl[compOf[b.a]] || 0) + 1; });
    mol.bonds.forEach((b, bi) => { if (!tree.has(bi)) { cc[b.a]++; cc[b.b]++; } });
    mol.bonds.forEach((b, bi) => {
      if (tree.has(bi) || ncl[compOf[b.a]] !== 1) return;
      let x = b.a, y = b.b; const pa = [x], pb = [y];
      let dx = depthOf(x), dy = depthOf(y);
      while (dx > dy) { x = par[x]; pa.push(x); dx--; }
      while (dy > dx) { y = par[y]; pb.push(y); dy--; }
      while (x !== y) { x = par[x]; y = par[y]; pa.push(x); pb.push(y); }
      pb.pop();
      const cyc = pa.concat(pb.reverse());
      if (cyc.length < 3 || cyc.some((i) => usedRing.has(i) || cc[i] > (i === b.a || i === b.b ? 1 : 0))) return;
      cyc.forEach((i) => usedRing.add(i));
      const m = cyc.length, R = L / (2 * Math.sin(Math.PI / m));
      let cx = 0, cy = 0; cyc.forEach((i) => { cx += mol.atoms[i].x; cy += mol.atoms[i].y; }); cx /= m; cy /= m;
      cyc.forEach((i, k) => { mol.atoms[i].x = cx + R * Math.cos(2 * Math.PI * k / m); mol.atoms[i].y = cy + R * Math.sin(2 * Math.PI * k / m); });
    });
    // targets for 1-3 distances
    const t13 = [];
    for (let i = 0; i < n; i++) {
      const d = adj[i].length; if (d < 2) continue;
      const lin = adj[i].some(([, bi]) => mol.bonds[bi].order === 3) || adj[i].filter(([, bi]) => mol.bonds[bi].order === 2).length > 1;
      const th = lin ? Math.PI : d >= 4 ? Math.PI / 2 : 2 * Math.PI / 3;
      const dist = 2 * L * Math.sin(th / 2);
      for (let p = 0; p < d; p++) for (let q = p + 1; q < d; q++) t13.push([adj[i][p][0], adj[i][q][0], dist]);
    }
    const A = mol.atoms, near = new Set();
    for (const b of mol.bonds) near.add(Math.min(b.a, b.b) * n + Math.max(b.a, b.b));
    for (const [a, b] of t13) near.add(Math.min(a, b) * n + Math.max(a, b));
    for (let it = 0; it < 700; it++) {
      const fx = new Array(n).fill(0), fy = new Array(n).fill(0);
      const spring = (a, b, tgt, k) => {
        const dx = A[b].x - A[a].x, dy = A[b].y - A[a].y, d = Math.hypot(dx, dy) || 1e-3, f = k * (d - tgt) / d;
        fx[a] += f * dx; fy[a] += f * dy; fx[b] -= f * dx; fy[b] -= f * dy;
      };
      for (const b of mol.bonds) spring(b.a, b.b, L, 1);
      for (const [a, b, d] of t13) spring(a, b, d, 0.5);
      for (let a = 0; a < n; a++) for (let b = a + 1; b < n; b++) {
        if (near.has(a * n + b)) continue;
        const dx = A[b].x - A[a].x, dy = A[b].y - A[a].y, d = Math.hypot(dx, dy) || 1e-3;
        if (d < 2.6 * L) { const f = 0.12 * (2.6 * L - d) / d; fx[a] -= f * dx; fy[a] -= f * dy; fx[b] += f * dx; fy[b] += f * dy; }
      }
      const step = 0.2 * (1 - it / 900);
      for (let a = 0; a < n; a++) { A[a].x += fx[a] * step; A[a].y += fy[a] * step; }
    }
    // arrange components side by side, centred
    for (const comp of comps) {
      let minx = 1e9, maxx = -1e9, cy = 0;
      comp.forEach((i) => { minx = Math.min(minx, A[i].x); maxx = Math.max(maxx, A[i].x); cy += A[i].y; });
      cy /= comp.length;
      comp.forEach((i) => { A[i].x += offX - minx; A[i].y -= cy; });
      offX += maxx - minx + 2 * L;
    }
  }

  root.Chem = { EL, ORGANIC, newMol, clone, neighbors, implicitH, valenceOk, formulaParts, kekulize, toSmiles, parseSmiles, toMolfile, parseMolfile, layout, rescale, is3D, addHydrogens, removeHydrogens };
  if (typeof module !== 'undefined') module.exports = root.Chem;
})(typeof window !== 'undefined' ? window : globalThis);
