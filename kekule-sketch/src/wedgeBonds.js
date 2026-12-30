/* Wedge/hash bond module. Wrapped in a function so its names cannot clash
   with other classic <script> files in the page. */
(function (root) {
'use strict';
/**
 * Wedge / hashed-wedge bond logic for the 2D structure editor.
 *
 * Pure functions only: no DOM, no Electron, no global state. The renderer and
 * the editor's tool handlers call these, so the rules are testable under plain Node.
 *
 * Stereo rule: a wedge or hash bond always has its NARROW end at `bond.a`
 * (the stereocentre) and its WIDE end at `bond.b`. Flipping a stereo bond
 * therefore means swapping a and b.
 *
 * Bond shape expected: { id, a, b, order: 1|2|3, stereo: 'none'|'wedge'|'hash' }
 * Atom shape expected: { id, x, y, el }
 */

const STEREO = Object.freeze({ NONE: 'none', WEDGE: 'wedge', HASH: 'hash' });
const DEFAULT_WEDGE_HALF_WIDTH = 6;   // px, half-width of the wide end
const DEFAULT_HASH_SEGMENTS = 6;

function isStereoBond(bond) {
  return bond.stereo === STEREO.WEDGE || bond.stereo === STEREO.HASH;
}

/** Returns a new bond with the given stereo style. Stereo bonds are always single. */
function setStereo(bond, stereo) {
  if (!Object.values(STEREO).includes(stereo)) {
    throw new RangeError(`Unknown stereo style: ${stereo}`);
  }
  const next = { ...bond, stereo };
  if (stereo !== STEREO.NONE) next.order = 1;
  return next;
}

/** Returns a new bond with its narrow and wide ends swapped. Plain bonds are returned unchanged. */
function flipStereo(bond) {
  if (!isStereoBond(bond)) return bond;
  return { ...bond, a: bond.b, b: bond.a };
}

/**
 * Behaviour of the Wedge / Hash tools when clicking an existing bond:
 *  - bond already has this style  -> flip its direction
 *  - otherwise                    -> set this style (narrow end stays at bond.a)
 */
function applyStereoTool(bond, tool) {
  const target = tool === 'wedge' ? STEREO.WEDGE : tool === 'hash' ? STEREO.HASH : null;
  if (!target) throw new RangeError(`Not a stereo tool: ${tool}`);
  return bond.stereo === target ? flipStereo(bond) : setStereo(bond, target);
}

/**
 * Behaviour of the Bond tool on an existing bond:
 *  - stereo bond  -> convert to plain single
 *  - plain bond   -> cycle single -> double -> triple -> single
 */
function cycleBondOrder(bond) {
  if (isStereoBond(bond)) return { ...bond, stereo: STEREO.NONE, order: 1 };
  return { ...bond, order: (bond.order % 3) + 1 };
}

/**
 * Creates a stereo bond dragged from `startAtomId` to `endAtomId`.
 * The narrow end is always the start atom.
 */
function makeStereoBond(id, startAtomId, endAtomId, tool) {
  const stereo = tool === 'wedge' ? STEREO.WEDGE : tool === 'hash' ? STEREO.HASH : null;
  if (!stereo) throw new RangeError(`Not a stereo tool: ${tool}`);
  if (startAtomId === endAtomId) throw new RangeError('A bond needs two different atoms');
  return { id, a: startAtomId, b: endAtomId, order: 1, stereo };
}

/** Unit direction and unit normal for the segment A->B. */
function segmentFrame(A, B) {
  const dx = B.x - A.x, dy = B.y - A.y;
  const len = Math.hypot(dx, dy);
  if (len === 0) throw new RangeError('Zero-length bond');
  const ux = dx / len, uy = dy / len;
  return { len, ux, uy, nx: -uy, ny: ux };
}

/**
 * Four-point polygon for a solid wedge: tip at A (narrow), base at B (wide).
 * Returns [{x,y}, {x,y}, {x,y}] in drawing order.
 */
function wedgePolygon(A, B, halfWidth = DEFAULT_WEDGE_HALF_WIDTH) {
  const { nx, ny } = segmentFrame(A, B);
  return [
    { x: A.x, y: A.y },
    { x: B.x + nx * halfWidth, y: B.y + ny * halfWidth },
    { x: B.x - nx * halfWidth, y: B.y - ny * halfWidth },
  ];
}

/**
 * Line segments for a hashed wedge. Each hash grows linearly from the narrow
 * end (width 0) to the wide end (width 2 * halfWidth).
 */
function hashSegments(A, B, { halfWidth = DEFAULT_WEDGE_HALF_WIDTH, segments = DEFAULT_HASH_SEGMENTS } = {}) {
  const { nx, ny } = segmentFrame(A, B);
  const dx = B.x - A.x, dy = B.y - A.y;
  const out = [];
  for (let i = 1; i <= segments; i++) {
    const t = i / segments;
    const cx = A.x + dx * t, cy = A.y + dy * t;
    const hw = halfWidth * t;
    out.push({ x1: cx + nx * hw, y1: cy + ny * hw, x2: cx - nx * hw, y2: cy - ny * hw });
  }
  return out;
}

/** Shortest distance from point P to segment A-B. */
function distanceToSegment(P, A, B) {
  const vx = B.x - A.x, vy = B.y - A.y;
  const len2 = vx * vx + vy * vy;
  if (len2 === 0) return Math.hypot(P.x - A.x, P.y - A.y);
  let t = ((P.x - A.x) * vx + (P.y - A.y) * vy) / len2;
  t = Math.max(0, Math.min(1, t));
  return Math.hypot(P.x - (A.x + t * vx), P.y - (A.y + t * vy));
}

/**
 * Returns the id of the nearest bond within `tolerance` px of P, or null.
 * `atomsById` is a Map or plain object from atom id to atom.
 */
function hitTestBond(bonds, atomsById, P, tolerance = 7) {
  const get = id => (atomsById instanceof Map ? atomsById.get(id) : atomsById[id]);
  let best = null, bestD = Infinity;
  for (const b of bonds) {
    const A = get(b.a), B = get(b.b);
    if (!A || !B) continue;
    const d = distanceToSegment(P, A, B);
    if (d <= tolerance && d < bestD) { best = b.id; bestD = d; }
  }
  return best;
}

/**
 * "Make wedge" option for a selected bond.
 * Only single bonds qualify. Hashed bonds switch to wedge; existing wedges are reported as already wedged.
 * Returns { ok, bond, reason }. The narrow end stays on bond.a.
 */
function convertToStereo(bond, stereo) {
  if (stereo !== STEREO.WEDGE && stereo !== STEREO.HASH) {
    throw new RangeError(`Unknown stereo style: ${stereo}`);
  }
  if (bond.stereo === stereo) return { ok: false, bond, reason: `Bond is already a ${stereo}` };
  if (bond.stereo === STEREO.NONE && bond.order !== 1) {
    return { ok: false, bond, reason: 'Only single bonds can be converted to wedges or hashes' };
  }
  return { ok: true, bond: setStereo(bond, stereo), reason: null };
}

function convertToWedge(bond) {
  return convertToStereo(bond, STEREO.WEDGE);
}

/** Human-readable description for a status bar or properties panel. */
function describeStereo(bond, atomLabel = id => `atom ${id}`) {
  if (!isStereoBond(bond)) return null;
  const word = bond.stereo === STEREO.WEDGE ? 'Wedge' : 'Hash';
  return `${word}: narrow end at ${atomLabel(bond.a)}, wide end at ${atomLabel(bond.b)}`;
}

const api = {
  STEREO,
  DEFAULT_WEDGE_HALF_WIDTH,
  DEFAULT_HASH_SEGMENTS,
  isStereoBond,
  setStereo,
  flipStereo,
  applyStereoTool,
  cycleBondOrder,
  convertToWedge,
  convertToStereo,
  makeStereoBond,
  wedgePolygon,
  hashSegments,
  distanceToSegment,
  hitTestBond,
  describeStereo,
};
if (typeof module !== 'undefined' && module.exports) module.exports = api;
if (typeof window !== 'undefined') window.WedgeBonds = api;
})(typeof window !== 'undefined' ? window : globalThis);
