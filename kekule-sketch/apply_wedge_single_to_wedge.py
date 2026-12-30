#!/usr/bin/env python3
"""
Adds "make single bond a wedge" (W key over a bond) to Kekule Sketch.

Run from the project root:   python3 apply_wedge_single_to_wedge.py
Safe: every edit must match exactly once. If any anchor is missing or
ambiguous, nothing is written and the script reports which one failed.

Before running, copy wedgeBonds.js to src/wedgeBonds.js (it overwrites the
untracked older copy there).
"""
import os, sys

EDITS = [
    # ---- src/renderer.js ----
    ("src/renderer.js",
     "  const C = window.Chem, L = 1.5, $ = (id) => document.getElementById(id);",
     "  const C = window.Chem, L = 1.5, $ = (id) => document.getElementById(id);\n"
     "  const WB = window.WedgeBonds;"),

    # keep stereo when an atom is deleted (re-indexes bonds)
    ("src/renderer.js",
     "b: b.b > i ? b.b - 1 : b.b, order: b.order }));",
     "b: b.b > i ? b.b - 1 : b.b, order: b.order, stereo: b.stereo }));"),

    # draw wedge / hash bonds; plain bonds keep the original drawing
    ("src/renderer.js",
     "      for (const o of offs) { g.beginPath(); g.moveTo(p.x + nx * o, p.y + ny * o); g.lineTo(q.x + nx * o, q.y + ny * o); g.stroke(); }",
     "      if (b.stereo === 'wedge' || b.stereo === 'hash') {\n"
     "        g.fillStyle = gcol; g.strokeStyle = gcol;\n"
     "        if (b.stereo === 'wedge') {\n"
     "          const P = WB.wedgePolygon(p, q, 5);\n"
     "          g.beginPath(); g.moveTo(P[0].x, P[0].y); g.lineTo(P[1].x, P[1].y); g.lineTo(P[2].x, P[2].y); g.closePath(); g.fill();\n"
     "        } else {\n"
     "          for (const s of WB.hashSegments(p, q, { halfWidth: 5, segments: 5 })) { g.beginPath(); g.moveTo(s.x1, s.y1); g.lineTo(s.x2, s.y2); g.stroke(); }\n"
     "        }\n"
     "        return;\n"
     "      }\n"
     "      for (const o of offs) { g.beginPath(); g.moveTo(p.x + nx * o, p.y + ny * o); g.lineTo(q.x + nx * o, q.y + ny * o); g.stroke(); }"),

    # W over a bond: make it a wedge (only single bonds qualify); 1/2/3 clear the wedge
    ("src/renderer.js",
     "      if ('123'.includes(k) && k.length === 1) { mol.bonds[hover.bond].order = +k; commit(); return; }",
     "      if (k === 'w') {\n"
     "        const r = WB.convertToWedge(mol.bonds[hover.bond]);\n"
     "        if (r.ok) { mol.bonds[hover.bond] = r.bond; commit(); } else { $('hint').textContent = r.reason; }\n"
     "        return;\n"
     "      }\n"
     "      if ('123'.includes(k) && k.length === 1) { mol.bonds[hover.bond] = Object.assign({}, mol.bonds[hover.bond], { order: +k, stereo: 'none' }); commit(); return; }"),

    # ---- src/chem.js ----
    # keep stereo through the atom-removal / clean-up path
    ("src/chem.js",
     "map[b.a] >= 0 && map[b.b] >= 0).map((b) => ({ a: map[b.a], b: map[b.b], order: b.order }));",
     "map[b.a] >= 0 && map[b.b] >= 0).map((b) => ({ a: map[b.a], b: map[b.b], order: b.order, stereo: b.stereo }));"),

    # MOL save: write the stereo column (1 = wedge, 6 = hash)
    ("src/chem.js",
     "for (const b of mol.bonds) L.push(pad(b.a + 1, 3) + pad(b.b + 1, 3) + pad(b.order, 3) + '  0');",
     "for (const b of mol.bonds) L.push(pad(b.a + 1, 3) + pad(b.b + 1, 3) + pad(b.order, 3) + '  ' + (b.stereo === 'wedge' ? '1' : b.stereo === 'hash' ? '6' : '0'));"),

    # MOL load: read the stereo column back (cols 10-12)
    ("src/chem.js",
     "order: t === 4 ? 1.5 : Math.min(3, t) || 1 });",
     "order: t === 4 ? 1.5 : Math.min(3, t) || 1, stereo: ({ 1: 'wedge', 6: 'hash' })[parseInt(l.substr(9, 3), 10)] || 'none' });"),

    # ---- src/index.html ----
    ("src/index.html",
     '  <script src="renderer.js"></script>',
     '  <script src="wedgeBonds.js"></script>\n  <script src="renderer.js"></script>'),
    ("src/index.html",
     "Press 1, 2 or 3 over a bond to set its order.",
     "Press 1, 2 or 3 over a bond to set its order, or W to make a single bond a wedge."),
]

def main():
    check_only = "--check" in sys.argv
    root = os.getcwd()
    if not os.path.isfile(os.path.join(root, "src", "renderer.js")):
        sys.exit("Run this from the kekule-sketch project root (src/renderer.js not found).")
    if not os.path.isfile(os.path.join(root, "src", "wedgeBonds.js")) or \
       "WedgeBonds" not in open(os.path.join(root, "src", "wedgeBonds.js")).read():
        sys.exit("Copy the new wedgeBonds.js to src/wedgeBonds.js first.")

    contents = {}
    for path in {e[0] for e in EDITS}:
        full = os.path.join(root, path)
        with open(full, encoding="utf-8") as f:
            contents[path] = f.read()

    if "WedgeBonds" in contents["src/renderer.js"]:
        sys.exit("Already applied (renderer.js mentions WedgeBonds). Nothing changed.")

    errors = []
    for path, old, new in EDITS:
        n = contents[path].count(old)
        if n != 1:
            errors.append(f"  {path}: anchor found {n} times (need exactly 1): {old[:70]!r}")
        else:
            contents[path] = contents[path].replace(old, new, 1)

    if errors:
        sys.exit("No files changed. These anchors did not match:\n" + "\n".join(errors))

    if check_only:
        print("All anchors match exactly once. (--check: no files written)")
        return

    for path, text in contents.items():
        with open(os.path.join(root, path), "w", encoding="utf-8") as f:
            f.write(text)
    print(f"Applied {len(EDITS)} edits to {len({e[0] for e in EDITS})} files.")
    print("Next: git diff, npm test, then npm start and try W over a single bond.")

if __name__ == "__main__":
    main()
