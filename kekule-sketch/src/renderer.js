(function () {
  'use strict';
  const C = window.Chem, L = 1.5, $ = (id) => document.getElementById(id);
  const WB = window.WedgeBonds;
  const cv = $('cv'), ctx = cv.getContext('2d');
  let mol = C.newMol(), view = { s: 27, ox: 300, oy: 300 };
  let tool = { type: 'bond', order: 1, el: 'C', n: 6, arom: false };
  let hover = null, drag = null, hist = [JSON.stringify(mol)], hp = 0;
  let mol3 = null, mode = '2d', stale3 = false, flagged = { atoms: new Set(), bonds: new Set() };
  let rot = { yaw: 0.6, pitch: -0.35 }, zoom3 = 1, rdrag = null, babel = { found: false }, readable = new Set();
  const cur = () => (mode === '3d' && mol3 ? mol3 : mol);

  const COLORS = { C: '#17202b', N: '#2447c9', O: '#cc2f29', S: '#a77c00', P: '#c46a00', F: '#23904a', Cl: '#23904a', Br: '#9a3a22', I: '#7a3fb5', H: '#5d6b78', B: '#b0613a' };
  const col = (el) => COLORS[el] || '#6b4a8c';

  /* ---------- tool palette ---------- */
  const svg = (inner) => '<svg viewBox="0 0 20 18">' + inner + '</svg>';
  const poly = (n, r, cx, cy, arom) => {
    const pts = Array.from({ length: n }, (_, k) => [cx + r * Math.cos(-Math.PI / 2 + 2 * Math.PI * k / n), cy + r * Math.sin(-Math.PI / 2 + 2 * Math.PI * k / n)]);
    return '<polygon points="' + pts.map((p) => p.map((v) => v.toFixed(1)).join(',')).join(' ') + '"/>' + (arom ? '<circle cx="' + cx + '" cy="' + cy + '" r="' + (r * 0.55).toFixed(1) + '"/>' : '');
  };
  const TOOLS = [
    [{ id: 'move', title: 'Move atoms / pan (M)', html: svg('<path d="M10 2v14M3 9h14M10 2l-2 2M10 2l2 2M10 16l-2-2M10 16l2-2M3 9l2-2M3 9l2 2M17 9l-2-2M17 9l-2 2"/>'), set: { type: 'move' } },
     { id: 'erase', title: 'Eraser (E)', html: svg('<path d="M4 13l7-8 5 4-5 5H6zM8 14h9"/>'), set: { type: 'erase' } },
     { id: 'b1', title: 'Single bond (1)', html: svg('<path d="M3 14L17 4"/>'), set: { type: 'bond', order: 1, el: 'C' } },
     { id: 'b2', title: 'Double bond (2)', html: svg('<path d="M3 11.5L15.5 3M4.5 15L17 6.5"/>'), set: { type: 'bond', order: 2, el: 'C' } },
     { id: 'b3', title: 'Triple bond (3)', html: svg('<path d="M3 10L14 2.5M3.5 13.5L16 5M5 17L17.5 8.5"/>'), set: { type: 'bond', order: 3, el: 'C' } },
     { id: 'bw', title: 'Wedge bond (click a single bond)', html: svg('<path d="M3 15L18.2 6.6L15.8 3.4Z" fill="currentColor" stroke="none"/>'), set: { type: 'bond', order: 1, el: 'C', stereo: 'wedge' } },
     { id: 'bh', title: 'Hashed bond (click a single bond)', html: svg('<path d="M6.6 11.2L7.8 12.8M9.1 8.8L10.9 11.2M11.6 6.4L14 9.6M14.2 4L17 8"/>'), set: { type: 'bond', order: 1, el: 'C', stereo: 'hash' } },
     { id: 'chp', title: 'Increase charge (+)', html: '+', set: { type: 'charge', d: 1 } },
     { id: 'chm', title: 'Decrease charge (-)', html: '\u2212', set: { type: 'charge', d: -1 } }],
    ['C', 'N', 'O', 'S', 'P', 'F', 'Cl', 'Br', 'I', 'H'].map((e) => ({ id: 'el' + e, title: 'Atom ' + e, html: e, set: { type: 'atom', el: e, order: 1 } })),
    [{ id: 'r3', n: 3 }, { id: 'r4', n: 4 }, { id: 'r5', n: 5 }, { id: 'r6', n: 6 }, { id: 'r7', n: 7 }, { id: 'ar', n: 6, arom: true }].map((r) => ({
      id: r.id, title: r.arom ? 'Benzene ring' : r.n + '-membered ring', html: svg(poly(r.n, 7, 10, 9.5, r.arom)), set: { type: 'ring', n: r.n, arom: !!r.arom } })),
  ];
  const palette = $('tools'), btns = {};
  TOOLS.forEach((g) => {
    const d = document.createElement('div'); d.className = 'group';
    g.forEach((t) => {
      const b = document.createElement('button'); b.className = 'tool'; b.title = t.title; b.setAttribute('aria-label', t.title); b.innerHTML = t.html;
      b.onclick = () => selectTool(t); d.appendChild(b); btns[t.id] = b;
    });
    palette.appendChild(d);
  });
  function selectTool(t) {
    tool = Object.assign({ type: 'bond', order: 1, el: 'C', n: 6, arom: false }, t.set);
    for (const k in btns) btns[k].setAttribute('aria-pressed', k === t.id ? 'true' : 'false');
    status(t.title);
  }
  const findTool = (id) => TOOLS.flat().find((t) => t.id === id);
  selectTool(findTool('b1'));

  /* ---------- geometry helpers ---------- */
  const toS = (p) => ({ x: p.x * view.s + view.ox, y: p.y * view.s + view.oy });
  const toM = (x, y) => ({ x: (x - view.ox) / view.s, y: (y - view.oy) / view.s });
  function hitAtom(sx, sy) {
    let best = null, bd = 14;
    mol.atoms.forEach((a, i) => { const p = toS(a), d = Math.hypot(p.x - sx, p.y - sy); if (d < bd) { bd = d; best = i; } });
    return best;
  }
  function hitBond(sx, sy) {
    let best = null, bd = 7;
    mol.bonds.forEach((b, i) => {
      const p = toS(mol.atoms[b.a]), q = toS(mol.atoms[b.b]), dx = q.x - p.x, dy = q.y - p.y, l2 = dx * dx + dy * dy || 1;
      const t = Math.max(0, Math.min(1, ((sx - p.x) * dx + (sy - p.y) * dy) / l2)), d = Math.hypot(p.x + t * dx - sx, p.y + t * dy - sy);
      if (d < bd) { bd = d; best = i; }
    });
    return best;
  }
  const angleOf = (a, b) => Math.atan2(b.y - a.y, b.x - a.x);

  /* ---------- model edits ---------- */
  function addAtom(el, x, y) { mol.atoms.push({ el, x, y, charge: 0 }); return mol.atoms.length - 1; }
  function bondIndex(a, b) { return mol.bonds.findIndex((k) => (k.a === a && k.b === b) || (k.a === b && k.b === a)); }
  function addBond(a, b, order) {
    if (a === b) return;
    const k = bondIndex(a, b);
    if (k >= 0) mol.bonds[k].order = order; else mol.bonds.push({ a, b, order });
  }
  function removeAtom(i) {
    mol.atoms.splice(i, 1);
    mol.bonds = mol.bonds.filter((b) => b.a !== i && b.b !== i).map((b) => ({ a: b.a > i ? b.a - 1 : b.a, b: b.b > i ? b.b - 1 : b.b, order: b.order, stereo: b.stereo }));
  }
  function freeDir(i) {
    const a = mol.atoms[i], angs = [];
    for (const b of mol.bonds) { if (b.a === i) angs.push(angleOf(a, mol.atoms[b.b])); else if (b.b === i) angs.push(angleOf(a, mol.atoms[b.a])); }
    if (!angs.length) return -Math.PI / 6;
    if (angs.length === 1) return angs[0] + 2 * Math.PI / 3;
    angs.sort((x, y) => x - y);
    let best = 0, gap = -1;
    angs.forEach((g, k) => { const nx = k + 1 < angs.length ? angs[k + 1] : angs[0] + 2 * Math.PI, d = nx - g; if (d > gap) { gap = d; best = g + d / 2; } });
    return best;
  }
  function atomNear(x, y, tol) { return mol.atoms.findIndex((a) => Math.hypot(a.x - x, a.y - y) < tol * L); }

  function addRing(n, arom, anchor) {
    const R = L / (2 * Math.sin(Math.PI / n)), verts = [];
    if (anchor.type === 'free') {
      for (let k = 0; k < n; k++) verts.push({ x: anchor.x + R * Math.cos(-Math.PI / 2 + 2 * Math.PI * k / n), y: anchor.y + R * Math.sin(-Math.PI / 2 + 2 * Math.PI * k / n) });
    } else if (anchor.type === 'atom') {
      const a = mol.atoms[anchor.i], th = freeDir(anchor.i), c = { x: a.x + R * Math.cos(th), y: a.y + R * Math.sin(th) };
      for (let k = 0; k < n; k++) verts.push({ x: c.x + R * Math.cos(th + Math.PI + 2 * Math.PI * k / n), y: c.y + R * Math.sin(th + Math.PI + 2 * Math.PI * k / n) });
    } else {
      const b = mol.bonds[anchor.i], A = mol.atoms[b.a], B = mol.atoms[b.b];
      const mx = (A.x + B.x) / 2, my = (A.y + B.y) / 2, ang = angleOf(A, B), ap = R * Math.cos(Math.PI / n);
      const cands = [1, -1].map((sg) => ({ x: mx + sg * ap * Math.cos(ang + Math.PI / 2), y: my + sg * ap * Math.sin(ang + Math.PI / 2) }));
      const score = (c) => Math.min(1e9, ...mol.atoms.map((q, i) => (i === b.a || i === b.b ? 1e9 : Math.hypot(q.x - c.x, q.y - c.y))));
      const c = score(cands[0]) >= score(cands[1]) ? cands[0] : cands[1];
      const a0 = angleOf(c, A), a1 = angleOf(c, B);
      let dl = a1 - a0; while (dl > Math.PI) dl -= 2 * Math.PI; while (dl < -Math.PI) dl += 2 * Math.PI;
      const st = (dl > 0 ? 1 : -1) * 2 * Math.PI / n;
      for (let k = 0; k < n; k++) verts.push({ x: c.x + R * Math.cos(a0 + st * k), y: c.y + R * Math.sin(a0 + st * k) });
    }
    const ids = verts.map((v) => { const e = atomNear(v.x, v.y, 0.35); return e >= 0 ? e : addAtom('C', v.x, v.y); });
    ids.forEach((id, k) => {
      const nx = ids[(k + 1) % n]; if (id === nx || bondIndex(id, nx) >= 0) return;
      mol.bonds.push({ a: id, b: nx, order: arom && k % 2 === 0 ? 2 : 1 });
    });
  }

  /* ---------- history ---------- */
  function commit() {
    const s = JSON.stringify(mol); if (s === hist[hp]) { refresh(); return; }
    if (mol3) stale3 = true;
    hist = hist.slice(0, hp + 1); hist.push(s); hp = hist.length - 1; if (hist.length > 200) { hist.shift(); hp--; }
    refresh();
  }
  const load = (i) => { hp = i; mol = JSON.parse(hist[hp]); refresh(); };
  function undo() { if (mode === '2d' && hp > 0) load(hp - 1); }
  function redo() { if (mode === '2d' && hp < hist.length - 1) load(hp + 1); }
  function setMol(m, fit) { mol = m; commit(); if (fit) fitView(); refresh(); }

  /* ---------- drawing ---------- */
  function labelFor(i) {
    const a = mol.atoms[i], deg = mol.bonds.filter((b) => b.a === i || b.b === i).length;
    if (a.el === 'C' && !a.charge && deg > 0) return null;
    return { el: a.el, h: C.implicitH(mol, i), q: a.charge || 0 };
  }
  function draw(g, w, h, v, interactive) {
    g.save(); g.clearRect(0, 0, w, h);
    const S = (p) => ({ x: p.x * v.s + v.ox, y: p.y * v.s + v.oy });
    const lab = mol.atoms.map((_, i) => labelFor(i));
    g.lineCap = 'round'; g.lineWidth = 1.8;
    mol.bonds.forEach((b, bi) => {
      let p = S(mol.atoms[b.a]), q = S(mol.atoms[b.b]);
      const dx = q.x - p.x, dy = q.y - p.y, len = Math.hypot(dx, dy) || 1, ux = dx / len, uy = dy / len, nx = -uy, ny = ux;
      const cut = (pt, l, sgn) => (l ? { x: pt.x + sgn * ux * 9, y: pt.y + sgn * uy * 9 } : pt);
      p = cut(p, lab[b.a], 1); q = cut(q, lab[b.b], -1);
      const gcol = interactive && hover && hover.bond === bi ? '#0e7a86' : '#17202b'; g.strokeStyle = gcol;
      const offs = b.order === 2 ? [-2.6, 2.6] : b.order === 3 ? [-3.8, 0, 3.8] : [0];
      if (b.stereo === 'wedge' || b.stereo === 'hash') {
        g.fillStyle = gcol; g.strokeStyle = gcol;
        if (b.stereo === 'wedge') {
          const P = WB.wedgePolygon(p, q, 5);
          g.beginPath(); g.moveTo(P[0].x, P[0].y); g.lineTo(P[1].x, P[1].y); g.lineTo(P[2].x, P[2].y); g.closePath(); g.fill();
        } else {
          for (const s of WB.hashSegments(p, q, { halfWidth: 5, segments: 5 })) { g.beginPath(); g.moveTo(s.x1, s.y1); g.lineTo(s.x2, s.y2); g.stroke(); }
        }
        return;
      }
      for (const o of offs) { g.beginPath(); g.moveTo(p.x + nx * o, p.y + ny * o); g.lineTo(q.x + nx * o, q.y + ny * o); g.stroke(); }
    });
    mol.atoms.forEach((a, i) => {
      const p = S(a), l = lab[i];
      if (interactive) {
        if (!C.valenceOk(mol, i)) { g.strokeStyle = '#c62f2f'; g.lineWidth = 1.6; g.beginPath(); g.arc(p.x, p.y, 12, 0, 7); g.stroke(); }
        if (hover && hover.atom === i) { g.fillStyle = 'rgba(14,122,134,.18)'; g.beginPath(); g.arc(p.x, p.y, 13, 0, 7); g.fill(); }
      }
      if (!l) return;
      g.font = '600 15px "Segoe UI", system-ui, sans-serif'; g.textBaseline = 'middle';
      const wEl = g.measureText(l.el).width;
      let hs = ''; if (l.h) hs = 'H';
      const wH = hs ? g.measureText('H').width : 0, hn = l.h > 1 ? String(l.h) : '';
      g.font = '600 10px "Segoe UI", system-ui, sans-serif'; const wN = hn ? g.measureText(hn).width : 0;
      const total = wEl + wH + wN, x0 = p.x - wEl / 2;
      g.fillStyle = '#fbfcfd'; g.beginPath(); g.arc(p.x, p.y, 8.5, 0, 7); g.fill();
      g.fillStyle = col(l.el); g.font = '600 15px "Segoe UI", system-ui, sans-serif'; g.textAlign = 'left';
      g.fillText(l.el, x0, p.y + 0.5);
      if (hs) { g.fillText('H', x0 + wEl, p.y + 0.5); }
      if (hn) { g.font = '600 10px "Segoe UI", system-ui, sans-serif'; g.fillText(hn, x0 + wEl + wH, p.y + 6); }
      if (l.q) { g.font = '700 11px "Segoe UI", system-ui, sans-serif'; g.fillStyle = col(l.el); g.fillText((Math.abs(l.q) > 1 ? Math.abs(l.q) : '') + (l.q > 0 ? '+' : '\u2212'), x0 + total + 1, p.y - 8); }
    });
    if (interactive && drag && drag.preview) {
      g.strokeStyle = 'rgba(14,122,134,.7)'; g.setLineDash([5, 4]); g.lineWidth = 1.6; g.beginPath(); g.moveTo(drag.preview.x1, drag.preview.y1); g.lineTo(drag.preview.x2, drag.preview.y2); g.stroke(); g.setLineDash([]);
    }
    g.restore();
  }
  function resize() {
    const r = cv.getBoundingClientRect(), d = window.devicePixelRatio || 1;
    cv.width = Math.round(r.width * d); cv.height = Math.round(r.height * d); render();
  }
  function render() {
    const d = window.devicePixelRatio || 1; ctx.setTransform(d, 0, 0, d, 0, 0);
    if (mode === '3d' && mol3) draw3D(ctx, cv.width / d, cv.height / d);
    else draw(ctx, cv.width / d, cv.height / d, view, true);
    $('hint').style.display = mode === '2d' && !mol.atoms.length ? 'block' : 'none';
  }
  function bounds() {
    let x0 = 1e9, y0 = 1e9, x1 = -1e9, y1 = -1e9;
    for (const a of mol.atoms) { x0 = Math.min(x0, a.x); y0 = Math.min(y0, a.y); x1 = Math.max(x1, a.x); y1 = Math.max(y1, a.y); }
    return { x0, y0, x1, y1 };
  }
  function fitView() {
    if (mode === '3d') { zoom3 = 1; render(); return; }
    const r = cv.getBoundingClientRect();
    if (!mol.atoms.length) { view = { s: 27, ox: r.width / 2, oy: r.height / 2 }; render(); return; }
    const b = bounds(), s = Math.max(10, Math.min(60, Math.min((r.width - 120) / Math.max(1, b.x1 - b.x0), (r.height - 120) / Math.max(1, b.y1 - b.y0))));
    view = { s, ox: r.width / 2 - ((b.x0 + b.x1) / 2) * s, oy: r.height / 2 - ((b.y0 + b.y1) / 2) * s }; render();
  }

  /* ---------- panel ---------- */
  const sub = (f) => f.replace(/([A-Za-z])(\d+)/g, '$1<sub>$2</sub>').replace(/(\d*[+-])$/, (m) => '<sup>' + m.replace('-', '\u2212') + '</sup>');
  function refresh() {
    const M = cur(), has = M.atoms.length > 0, p = C.formulaParts(M);
    $('formula').innerHTML = has ? sub(p.formula) : '-';
    $('mw').textContent = has ? p.mass.toFixed(3) + ' g/mol' : '-';
    $('counts').textContent = has ? M.atoms.length + ' / ' + M.bonds.length : '-';
    $('charge').textContent = has ? (p.charge > 0 ? '+' : '') + p.charge : '-';
    if (document.activeElement !== $('smiles')) $('smiles').value = C.toSmiles(M);
    if (document.activeElement !== $('molfile')) $('molfile').value = has ? C.toMolfile(M) : '';
    const bad = M.atoms.filter((_, i) => !C.valenceOk(M, i)).length;
    if (mode === '3d') status('3D view: drag to rotate, scroll to zoom.' + (stale3 ? ' This 3D model is older than the 2D drawing. Generate 3D again.' : ''));
    else status(bad ? bad + ' atom(s) with invalid valence (circled in red)' : has ? 'Structure OK' : 'Ready');
    $('undo').disabled = mode === '3d' || hp === 0; $('redo').disabled = mode === '3d' || hp >= hist.length - 1;
    render();
  }
  function status(t) { $('status').textContent = t; }
  function showErr(e) { $('err').textContent = e || ''; }

  /* ---------- mouse ---------- */
  const pos = (e) => { const r = cv.getBoundingClientRect(); return { x: e.clientX - r.left, y: e.clientY - r.top }; };
  const snapNew = (from, sx, sy) => {
    const a = mol.atoms[from], m = toM(sx, sy), ang = Math.round(angleOf(a, m) / (Math.PI / 6)) * (Math.PI / 6);
    return { x: a.x + L * Math.cos(ang), y: a.y + L * Math.sin(ang) };
  };
  cv.addEventListener('contextmenu', (e) => e.preventDefault());
  cv.addEventListener('mousedown', (e) => {
    if (mode === '3d') return;
    const p = pos(e), ai = hitAtom(p.x, p.y), bi = ai === null ? hitBond(p.x, p.y) : null;
    drag = { sx: p.x, sy: p.y, atom: ai, bond: bi, moved: false, view: { ...view } };
    if (e.button === 2 || e.button === 1 || (tool.type === 'move' && ai === null)) { drag.kind = 'pan'; return; }
    if (tool.type === 'move' && ai !== null) { drag.kind = 'move'; return; }
    drag.kind = 'draw';
    if (tool.type === 'ring' || tool.type === 'erase' || tool.type === 'charge') return;
    if (ai !== null) drag.preview = { x1: toS(mol.atoms[ai]).x, y1: toS(mol.atoms[ai]).y, x2: p.x, y2: p.y };
  });
  window.addEventListener('mousemove', (e) => {
    if (mode === '3d') return;
    const p = pos(e);
    if (!drag) {
      const ai = hitAtom(p.x, p.y), bi = ai === null ? hitBond(p.x, p.y) : null;
      const nh = ai !== null ? { atom: ai } : bi !== null ? { bond: bi } : null;
      if (JSON.stringify(nh) !== JSON.stringify(hover)) { hover = nh; render(); }
      return;
    }
    const dx = p.x - drag.sx, dy = p.y - drag.sy;
    if (Math.hypot(dx, dy) > 4) drag.moved = true;
    if (drag.kind === 'pan') { view.ox = drag.view.ox + dx; view.oy = drag.view.oy + dy; render(); }
    else if (drag.kind === 'move' && drag.moved) { const m = toM(p.x, p.y); mol.atoms[drag.atom].x = m.x; mol.atoms[drag.atom].y = m.y; refreshLite(); }
    else if (drag.kind === 'draw' && (tool.type === 'bond' || tool.type === 'atom')) {
      if (drag.atom !== null) { const s = toS(snapNew(drag.atom, p.x, p.y)); drag.preview.x2 = s.x; drag.preview.y2 = s.y; }
      else if (drag.moved) drag.preview = { x1: drag.sx, y1: drag.sy, x2: p.x, y2: p.y };
      render();
    }
  });
  const refreshLite = () => { $('smiles').value = C.toSmiles(mol); render(); };
  window.addEventListener('mouseup', (e) => {
    if (!drag) return; const d = drag; drag = null; const p = pos(e);
    if (d.kind === 'pan') { render(); return; }
    if (d.kind === 'move') { if (d.moved) commit(); return; }
    const ai = hitAtom(p.x, p.y), m = toM(p.x, p.y);
    if (tool.type === 'erase') {
      if (d.atom !== null) removeAtom(d.atom); else if (d.bond !== null) mol.bonds.splice(d.bond, 1);
    } else if (tool.type === 'charge') {
      if (d.atom !== null) mol.atoms[d.atom].charge = Math.max(-4, Math.min(4, (mol.atoms[d.atom].charge || 0) + tool.d));
    } else if (tool.type === 'ring') {
      addRing(tool.n, tool.arom, d.atom !== null ? { type: 'atom', i: d.atom } : d.bond !== null ? { type: 'bond', i: d.bond } : { type: 'free', x: m.x, y: m.y });
    } else {
      const el = tool.type === 'atom' ? tool.el : 'C', order = tool.order || 1;
      if (d.atom !== null) {
        if (d.moved) {
          if (ai !== null && ai !== d.atom) addBond(d.atom, ai, order);
          else { const q = snapNew(d.atom, p.x, p.y), ex = atomNear(q.x, q.y, 0.4); addBond(d.atom, ex >= 0 ? ex : addAtom(el, q.x, q.y), order); }
        } else if (tool.type === 'atom') { mol.atoms[d.atom].el = el; delete mol.atoms[d.atom].h; }
        else { const th = freeDir(d.atom), a = mol.atoms[d.atom], q = { x: a.x + L * Math.cos(th), y: a.y + L * Math.sin(th) }, ex = atomNear(q.x, q.y, 0.4); addBond(d.atom, ex >= 0 ? ex : addAtom(el, q.x, q.y), order); }
      } else if (d.bond !== null && !d.moved) {
        const b = mol.bonds[d.bond];
        if (tool.stereo) {
          if (b.stereo === tool.stereo) mol.bonds[d.bond] = WB.flipStereo(b);
          else { const r = WB.convertToStereo(b, tool.stereo); if (r.ok) mol.bonds[d.bond] = r.bond; else $('hint').textContent = r.reason; }
        } else b.order = tool.type === 'atom' ? b.order : (b.order === tool.order ? (b.order % 3) + 1 : tool.order);
      } else if (d.moved) {
        const s = toM(d.sx, d.sy), a0 = addAtom(el, s.x, s.y), q = snapNew(a0, p.x, p.y), ex = atomNear(q.x, q.y, 0.4);
        addBond(a0, ex >= 0 ? ex : addAtom(el, q.x, q.y), order);
      } else addAtom(el, m.x, m.y);
    }
    hover = null; commit();
  });
  cv.addEventListener('wheel', (e) => {
    e.preventDefault();
    if (mode === '3d') { zoom3 = Math.max(0.3, Math.min(6, zoom3 * Math.exp(-e.deltaY * 0.0015))); render(); return; } const p = pos(e), f = Math.exp(-e.deltaY * 0.0015), s = Math.max(6, Math.min(120, view.s * f)), k = s / view.s;
    view.ox = p.x - (p.x - view.ox) * k; view.oy = p.y - (p.y - view.oy) * k; view.s = s; render();
  }, { passive: false });

  /* ---------- keyboard ---------- */
  const KEYEL = { c: 'C', n: 'N', o: 'O', s: 'S', p: 'P', f: 'F', l: 'Cl', b: 'Br', i: 'I', h: 'H' };
  window.addEventListener('keydown', (e) => {
    if (/INPUT|TEXTAREA/.test(document.activeElement.tagName)) return;
    if (mode === '3d') return;
    const mod = e.ctrlKey || e.metaKey, k = e.key.toLowerCase();
    if (mod) { if (k === 'z') { e.shiftKey ? redo() : undo(); e.preventDefault(); } else if (k === 'y') { redo(); e.preventDefault(); } return; }
    if (hover && hover.atom !== undefined) {
      const a = mol.atoms[hover.atom];
      if (KEYEL[k]) { a.el = KEYEL[k]; delete a.h; commit(); return; }
      if (k === '+' || k === '=') { a.charge = Math.min(4, (a.charge || 0) + 1); commit(); return; }
      if (k === '-') { a.charge = Math.max(-4, (a.charge || 0) - 1); commit(); return; }
      if (k === 'delete' || k === 'backspace') { removeAtom(hover.atom); hover = null; commit(); return; }
    }
    if (hover && hover.bond !== undefined) {
      if (k === 'w') {
        const r = WB.convertToWedge(mol.bonds[hover.bond]);
        if (r.ok) { mol.bonds[hover.bond] = r.bond; commit(); } else { $('hint').textContent = r.reason; }
        return;
      }
      if ('123'.includes(k) && k.length === 1) { mol.bonds[hover.bond] = Object.assign({}, mol.bonds[hover.bond], { order: +k, stereo: 'none' }); commit(); return; }
      if (k === 'delete' || k === 'backspace') { mol.bonds.splice(hover.bond, 1); hover = null; commit(); return; }
    }
    if (k === 'm') selectTool(findTool('move')); else if (k === 'e') selectTool(findTool('erase'));
    else if ('123'.includes(k) && k.length === 1) selectTool(findTool('b' + k));
  });

  /* ---------- commands ---------- */
  function parseAny(name, text) {
    const t = text.trim();
    if (/^M {2}END|V2000/m.test(t) && t.split('\n').length > 3) return { mol: C.parseMolfile(t), layout: false };
    return { mol: C.parseSmiles(t.split('\n')[0]), layout: true };
  }
  function importText(name, text) {
    try {
      const r = parseAny(name, text); if (r.layout) C.layout(r.mol);
      showErr(r.mol.warn || ''); delete r.mol.warn; adopt(r.mol); status('Loaded ' + name); return true;
    } catch (err) { showErr(err.message); status('Could not read ' + name + ': ' + err.message); return false; }
  }
  // Take a parsed molecule: 3D ones fill the 3D view and also give a flat 2D drawing to edit.
  function adopt(m) {
    if (m.nocoords) { C.layout(m); delete m.nocoords; }
    if (C.is3D(m)) {
      const flat = C.clone(m); C.removeHydrogens(flat); flat.atoms.forEach((a) => { a.z = 0; }); delete flat.is3d; C.layout(flat);
      mol3 = m; setMode('2d', true); setMol(flat, true); stale3 = false; setMode('3d'); runCheck();
    } else { mol3 = null; setMode('2d', true); setMol(m, true); }
  }
  async function importViaBabel(f) {
    if (!babel.found) { babelMsg('Reading .' + f.ext + ' files needs Open Babel. Install it, then use "Set path" or "Check again".', true); return; }
    status('Converting with Open Babel...');
    const r = await window.api.babelConvert({ text: f.text, inFmt: f.ext || 'mol', outFmt: 'mol', args: [] });
    if (!r.ok) { babelMsg('Open Babel could not read ' + f.name + ': ' + r.error, true); return; }
    importText(f.name.replace(/\.[^.]*$/, '') + '.mol', r.text);
  }
  const cmds = {
    new() { if (mol.atoms.length && !confirm('Clear the canvas?')) return; mol3 = null; setMode('2d', true); mol = C.newMol(); showErr(''); commit(); fitView(); },
    async open() {
      const f = await window.api.open(); if (!f) return;
      if (['mol', 'sdf', 'smi', 'smiles', 'txt'].includes(f.ext) && importText(f.name, f.text)) return;
      if (f.ext === 'mol' || f.ext === 'smi' || f.ext === 'smiles') return;
      await importViaBabel(f);
    },
    async save() { const M = cur(); if (M.atoms.length && await window.api.save('structure.mol', C.toMolfile(M), 'mol', 'Molfile')) status('Saved'); },
    async png() {
      if (!mol.atoms.length) return;
      if (mode === '3d') {
        const o = document.createElement('canvas'); o.width = cv.width; o.height = cv.height; const g = o.getContext('2d'); g.fillStyle = '#fff'; g.fillRect(0, 0, o.width, o.height); g.drawImage(cv, 0, 0);
        if (await window.api.png(o.toDataURL('image/png'))) status('PNG exported'); return;
      }
      const b = bounds(), pad = 40, s = 54, w = Math.ceil((b.x1 - b.x0) * s + pad * 2), h = Math.ceil((b.y1 - b.y0) * s + pad * 2);
      const o = document.createElement('canvas'); o.width = w; o.height = h; const g = o.getContext('2d');
      g.fillStyle = '#fff'; g.fillRect(0, 0, w, h);
      const prev = hover; hover = null; draw(g, w, h, { s, ox: pad - b.x0 * s, oy: pad - b.y0 * s }, false); hover = prev;
      if (await window.api.png(o.toDataURL('image/png'))) status('PNG exported');
    },
    undo, redo, export: exportAs, addh: addH, removeh: removeH, gen3d: gen3D, check3d: runCheck,
    clean() { if (mode === '3d' || !mol.atoms.length) return; C.layout(mol); commit(); fitView(); },
    fit: fitView,
  };
  document.querySelectorAll('[data-cmd]').forEach((b) => (b.onclick = () => cmds[b.dataset.cmd]()));
  window.api.onMenu((c) => cmds[c] && cmds[c]());

  $('loadSmiles').onclick = () => {
    try { const m = C.parseSmiles($('smiles').value); C.layout(m); showErr(m.warn || ''); delete m.warn; adopt(m); }
    catch (e) { showErr(e.message); }
  };
  $('smiles').addEventListener('keydown', (e) => { if (e.key === 'Enter') $('loadSmiles').click(); });
  $('loadMol').onclick = () => { try { const m = C.parseMolfile($('molfile').value); showErr(m.warn || ''); delete m.warn; adopt(m); } catch (e) { showErr(e.message); } };
  const copy = (id, label) => () => { navigator.clipboard.writeText($(id).value).then(() => status(label + ' copied')); };
  $('copySmiles').onclick = copy('smiles', 'SMILES'); $('copyMol').onclick = copy('molfile', 'Molfile');


  /* ---------- Open Babel integration ---------- */
  function babelMsg(t, bad) { const el = $('babelMsg'); el.textContent = t || ''; el.className = 'note' + (bad ? ' bad' : ''); }
  const NATIVE = [['mol', 'MDL Molfile (built in)'], ['smi', 'SMILES (built in)']];
  async function babelInit() {
    babel = await window.api.babelStatus();
    const st = $('babelStatus');
    if (babel.found) {
      st.textContent = 'Open Babel ' + babel.version + ' found'; st.className = 'note ok';
      const f = await window.api.babelFormats(); readable = new Set(f.read.map((x) => x[0]));
      fillFormats(f.write);
    } else {
      st.textContent = 'Open Babel not found. Install it (openbabel.org), then press Set path or Check again. Built-in export still works for Molfile and SMILES.'; st.className = 'note bad';
      fillFormats([]);
    }
  }
  function fillFormats(list) {
    const sel = $('fmt'), keep = sel.value; sel.innerHTML = '';
    const all = NATIVE.concat(list.filter((f) => f[0] !== 'mol' && f[0] !== 'smi'));
    all.forEach(([code, desc]) => { const o = document.createElement('option'); o.value = code; o.textContent = code + ': ' + desc; sel.appendChild(o); });
    if (keep && all.some((f) => f[0] === keep)) sel.value = keep;
  }
  async function exportAs() {
    const M = cur(); if (!M.atoms.length) { status('Nothing to export'); return; }
    const fmt = $('fmt').value || 'mol'; let out;
    if (fmt === 'mol') out = C.toMolfile(M);
    else if (fmt === 'smi') out = C.toSmiles(M) + '\n';
    else {
      if (!babel.found) { babelMsg('Open Babel is needed for .' + fmt + ' export.', true); return; }
      status('Converting with Open Babel...');
      const r = await window.api.babelConvert({ text: C.toMolfile(M), inFmt: 'mol', outFmt: fmt, args: [] });
      if (!r.ok) { babelMsg('Export failed: ' + r.error, true); status('Export failed'); return; }
      out = r.text;
    }
    const flat = !C.is3D(M) && ['xyz', 'pdb', 'pdbqt', 'mol2', 'mopin', 'gamin'].includes(fmt);
    if (await window.api.save('structure.' + fmt, out, fmt, fmt.toUpperCase() + ' file')) {
      babelMsg('Exported .' + fmt + (flat ? '. Note: coordinates are flat (2D). Use Generate 3D first for real 3D coordinates.' : ''), false); status('Exported .' + fmt);
    }
  }
  function addH() {
    if (mode === '3d' && mol3) {
      if (!babel.found) { babelMsg('Adding hydrogens to a 3D structure needs Open Babel (it places them in 3D).', true); return Promise.resolve(); }
      return window.api.babelConvert({ text: C.toMolfile(mol3), inFmt: 'mol', outFmt: 'mol', args: ['-h'] }).then((r) => {
        if (!r.ok) { babelMsg('Open Babel: ' + r.error, true); return; }
        const m = C.parseMolfile(r.text), n = m.atoms.length - mol3.atoms.length; delete m.warn;
        mol3 = m; flagged = { atoms: new Set(), bonds: new Set() }; refresh(); babelMsg(n + ' hydrogen(s) added in 3D.'); runCheck();
      });
    }
    const n = C.addHydrogens(mol); commit(); if (n) fitView(); status(n ? n + ' hydrogen(s) added' : 'No hydrogens to add');
    return Promise.resolve();
  }
  function removeH() {
    if (mode === '3d' && mol3) { const n = C.removeHydrogens(mol3); flagged = { atoms: new Set(), bonds: new Set() }; refresh(); babelMsg(n + ' hydrogen(s) removed.'); return; }
    const n = C.removeHydrogens(mol); commit(); status(n ? n + ' hydrogen(s) removed' : 'No explicit hydrogens to remove');
  }
  async function gen3D() {
    if (!mol.atoms.length) { status('Draw a structure first'); return; }
    if (!babel.found) { babelMsg('Generate 3D needs Open Babel. Install it, then press Set path or Check again.', true); return; }
    status('Generating 3D structure...'); babelMsg('Working...');
    const args = ['--gen3d']; if ($('minimize').checked) args.push('--minimize', '--ff', 'MMFF94', '--steps', '500');
    const r = await window.api.babelConvert({ text: C.toMolfile(mol), inFmt: 'mol', outFmt: 'mol', args });
    if (!r.ok) { babelMsg('3D generation failed: ' + r.error, true); status('3D generation failed'); return; }
    let m; try { m = C.parseMolfile(r.text); } catch (e) { babelMsg('Could not read Open Babel output: ' + e.message, true); return; }
    if (!C.is3D(m)) { babelMsg('Open Babel returned flat coordinates. Check the structure for errors and try again.', true); return; }
    delete m.warn; mol3 = m; stale3 = false; setMode('3d'); babelMsg('3D structure generated (' + m.atoms.length + ' atoms).'); await runCheck();
  }
  async function runCheck() {
    const box = $('checks'), sum = $('checkSummary'); box.innerHTML = '';
    if (!mol3) { sum.textContent = 'No 3D structure yet. Use Generate 3D first.'; sum.className = 'note bad'; return; }
    const r = Chem3D.check(mol3);
    flagged = { atoms: new Set(), bonds: new Set() };
    r.items.forEach((it) => { if (it.level !== 'ok') { it.atoms.forEach((a) => flagged.atoms.add(a)); it.bonds.forEach((b) => flagged.bonds.add(b)); } });
    sum.textContent = r.errors || r.warnings ? r.errors + ' error(s), ' + r.warnings + ' warning(s). Click an item to highlight it in 3D.' : 'Passed.';
    sum.className = 'note ' + (r.errors ? 'bad' : r.warnings ? '' : 'ok');
    r.items.forEach((it) => {
      const b = document.createElement('button'); b.className = 'item ' + it.level; b.textContent = it.msg;
      b.onclick = () => { flagged = { atoms: new Set(it.atoms), bonds: new Set(it.bonds) }; render(); }; box.appendChild(b);
    });
    if (babel.found) {
      const e = await window.api.babelEnergy(C.toMolfile(mol3));
      if (e) { const b = document.createElement('div'); b.className = 'item ok'; b.textContent = 'MMFF94 energy: ' + e.value.toFixed(2) + ' ' + e.unit; box.appendChild(b); }
    }
    if (mode !== '3d') setMode('3d'); else render();
  }

  /* ---------- 3D viewer ---------- */
  function setMode(m, quiet) {
    if (m === '3d' && !mol3) { status('Generate a 3D structure first.'); return; }
    mode = m; $('mode2d').setAttribute('aria-pressed', m === '2d'); $('mode3d').setAttribute('aria-pressed', m === '3d');
    Object.values(btns).forEach((b) => { b.disabled = m === '3d'; b.style.opacity = m === '3d' ? 0.4 : 1; });
    if (!quiet) refresh();
  }
  $('mode2d').onclick = () => setMode('2d'); $('mode3d').onclick = () => setMode('3d');
  const shade = (hex, f) => {
    const n = parseInt(hex.slice(1), 16), c = [n >> 16, (n >> 8) & 255, n & 255].map((v) => Math.round(f > 0 ? v + (255 - v) * f : v * (1 + f)));
    return 'rgb(' + c.join(',') + ')';
  };
  const SPHERE = { C: '#566170', H: '#d5dde4', N: '#3a5ccf', O: '#d6382f', S: '#c9a000', P: '#d9781a', F: '#2fa655', Cl: '#2fa655', Br: '#a8452a', I: '#8a4cc4' };
  function draw3D(g, w, h) {
    g.save(); g.clearRect(0, 0, w, h);
    const A = mol3.atoms, n = A.length; let cx = 0, cy = 0, cz = 0;
    A.forEach((a) => { cx += a.x; cy += a.y; cz += a.z || 0; }); cx /= n; cy /= n; cz /= n;
    const cyw = Math.cos(rot.yaw), syw = Math.sin(rot.yaw), cp = Math.cos(rot.pitch), sp = Math.sin(rot.pitch);
    const P = A.map((a) => {
      const x = a.x - cx, y = a.y - cy, z = (a.z || 0) - cz, x1 = x * cyw + z * syw, z1 = -x * syw + z * cyw;
      return { x: x1, y: y * cp - z1 * sp, z: y * sp + z1 * cp };
    });
    const R = Math.max(1, ...P.map((p) => Math.hypot(p.x, p.y, p.z))), sc = Math.min(w, h) * 0.42 / (R + 1.2) * zoom3;
    const X = (p) => w / 2 + p.x * sc, Y = (p) => h / 2 + p.y * sc, depth = (z) => 1 + z / (R * 8 + 8);
    const items = [];
    mol3.bonds.forEach((b, bi) => items.push({ z: (P[b.a].z + P[b.b].z) / 2 - 0.01, bond: b, bi }));
    P.forEach((p, i) => items.push({ z: p.z, atom: i }));
    items.sort((a, b) => a.z - b.z);
    g.lineCap = 'round';
    for (const it of items) {
      if (it.bond) {
        const b = it.bond, p = P[b.a], q = P[b.b], x1 = X(p), y1 = Y(p), x2 = X(q), y2 = Y(q), l = Math.hypot(x2 - x1, y2 - y1) || 1, nx = -(y2 - y1) / l, ny = (x2 - x1) / l;
        const bad = flagged.bonds.has(it.bi), offs = b.order === 2 ? [-3, 3] : b.order === 3 ? [-4.5, 0, 4.5] : [0], mx = (x1 + x2) / 2, my = (y1 + y2) / 2;
        for (const o of offs) {
          [[x1, y1, mx, my, A[b.a].el], [mx, my, x2, y2, A[b.b].el]].forEach(([ax, ay, bx, by, el]) => {
            g.strokeStyle = bad ? '#c62f2f' : shade(SPHERE[el] || '#6b4a8c', -0.1); g.lineWidth = Math.max(2, sc * 0.1);
            g.beginPath(); g.moveTo(ax + nx * o, ay + ny * o); g.lineTo(bx + nx * o, by + ny * o); g.stroke();
          });
        }
      } else {
        const i = it.atom, a = A[i], p = P[i], r = (a.el === 'H' ? 0.22 : 0.34) * sc * depth(p.z), x = X(p), y = Y(p), base = SPHERE[a.el] || '#6b4a8c';
        const gr = g.createRadialGradient(x - r * 0.35, y - r * 0.35, r * 0.1, x, y, r);
        gr.addColorStop(0, shade(base, 0.55)); gr.addColorStop(1, shade(base, -0.15));
        g.fillStyle = gr; g.beginPath(); g.arc(x, y, r, 0, 7); g.fill();
        if (flagged.atoms.has(i)) {
          g.strokeStyle = '#c62f2f'; g.lineWidth = 2.5; g.beginPath(); g.arc(x, y, r + 4, 0, 7); g.stroke();
          g.fillStyle = '#c62f2f'; g.font = '600 12px "Segoe UI", system-ui, sans-serif'; g.textAlign = 'left'; g.textBaseline = 'middle'; g.fillText(a.el + (i + 1), x + r + 6, y - r - 2);
        }
      }
    }
    g.restore();
  }
  cv.addEventListener('mousedown', (e) => { if (mode === '3d') rdrag = { x: e.clientX, y: e.clientY, yaw: rot.yaw, pitch: rot.pitch }; });
  window.addEventListener('mousemove', (e) => {
    if (!rdrag || mode !== '3d') return;
    rot.yaw = rdrag.yaw + (e.clientX - rdrag.x) * 0.01; rot.pitch = Math.max(-1.5, Math.min(1.5, rdrag.pitch + (e.clientY - rdrag.y) * 0.01)); render();
  });
  window.addEventListener('mouseup', () => { rdrag = null; });
  $('exportBtn').onclick = exportAs;
  $('babelPath').onclick = async () => { const i = await window.api.babelSetPath(); if (i && i.found) await babelInit(); else babelMsg('That file did not respond like Open Babel.', true); };
  $('babelRetry').onclick = babelInit;

  window.addEventListener('resize', resize);
  new ResizeObserver(resize).observe(cv);
  resize(); fitView(); refresh(); babelInit();
})();
