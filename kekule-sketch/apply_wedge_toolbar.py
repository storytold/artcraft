#!/usr/bin/env python3
"""
Adds two toolbar tools, a wedge and a hashed wedge, next to the bond tools.
Select one, then click a single bond to change it. Clicking a bond that
already has that style flips its direction.

Run from the project root, after copying the new src/wedgeBonds.js and
src/testwedge.js: python3 apply_wedge_toolbar.py [--check]
Nothing is written unless every anchor matches exactly once.
"""
import os, sys

WEDGE_ICON = '<path d="M3 15L18.2 6.6L15.8 3.4Z" fill="currentColor" stroke="none"/>'
HASH_ICON = '<path d="M6.6 11.2L7.8 12.8M9.1 8.8L10.9 11.2M11.6 6.4L14 9.6M14.2 4L17 8"/>'

EDITS = [
    ("src/renderer.js",
     "set: { type: 'bond', order: 3, el: 'C' } },",
     "set: { type: 'bond', order: 3, el: 'C' } },\n"
     "     { id: 'bw', title: 'Wedge bond (click a single bond)', html: svg('" + WEDGE_ICON + "'), set: { type: 'bond', order: 1, el: 'C', stereo: 'wedge' } },\n"
     "     { id: 'bh', title: 'Hashed bond (click a single bond)', html: svg('" + HASH_ICON + "'), set: { type: 'bond', order: 1, el: 'C', stereo: 'hash' } },"),

    ("src/renderer.js",
     "const b = mol.bonds[d.bond]; b.order = tool.type === 'atom' ? b.order : (b.order === tool.order ? (b.order % 3) + 1 : tool.order);",
     "const b = mol.bonds[d.bond];\n"
     "        if (tool.stereo) {\n"
     "          if (b.stereo === tool.stereo) mol.bonds[d.bond] = WB.flipStereo(b);\n"
     "          else { const r = WB.convertToStereo(b, tool.stereo); if (r.ok) mol.bonds[d.bond] = r.bond; else $('hint').textContent = r.reason; }\n"
     "        } else b.order = tool.type === 'atom' ? b.order : (b.order === tool.order ? (b.order % 3) + 1 : tool.order);"),
]

def main():
    check_only = "--check" in sys.argv
    root = os.getcwd()
    if not os.path.isfile(os.path.join(root, "src", "renderer.js")):
        sys.exit("Run this from the kekule-sketch project root.")
    mod = os.path.join(root, "src", "wedgeBonds.js")
    if not os.path.isfile(mod) or "convertToStereo" not in open(mod).read():
        sys.exit("Copy the new src/wedgeBonds.js first (it must contain convertToStereo).")

    path = "src/renderer.js"
    text = open(os.path.join(root, path), encoding="utf-8").read()
    if "id: 'bw'" in text:
        sys.exit("Already applied (toolbar has id 'bw'). Nothing changed.")

    errors = []
    for _, old, new in EDITS:
        n = text.count(old)
        if n != 1:
            errors.append(f"  anchor found {n} times (need 1): {old[:70]!r}")
        else:
            text = text.replace(old, new, 1)
    if errors:
        sys.exit("No files changed. These anchors did not match:\n" + "\n".join(errors))
    if check_only:
        print("All anchors match exactly once. (--check: no files written)")
        return
    open(os.path.join(root, path), "w", encoding="utf-8").write(text)
    print("Added the wedge and hash tools to src/renderer.js.")
    print("Next: restart with npm start, select a wedge tool, and click a single bond.")

if __name__ == "__main__":
    main()
