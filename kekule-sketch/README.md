# Kekule Sketch

A desktop chemical structure editor built with Electron. All chemistry code (valence rules, formula/mass,
SMILES and Molfile I/O, 2D layout) is original and written from scratch. It contains no code from any other editor.

## Run
    npm install
    npm start          # launch the app
    npm test           # core, 3D check and Open Babel plumbing tests (no Electron or Open Babel needed)
    npm run dist       # build an installer for your OS (electron-builder)

## Open Babel (optional, recommended)
Install Open Babel 3.x separately (openbabel.org, `brew install open-babel`, `apt install openbabel`, or the Windows installer).
The app finds `obabel` on your PATH automatically; otherwise use **Set path** in the Open Babel panel.
It runs `obabel` as a separate program, so Open Babel's GPL license applies to it, not to this app's code.
Without it the app still works, with built-in Molfile and SMILES only.

With Open Babel you get:
- **Export** to every format your Open Babel build can write (SDF, MOL2, PDB, XYZ, CML, InChI, InChIKey, canonical SMILES and more)
- **Open** any format Open Babel can read
- **Generate 3D** (`--gen3d`, plus optional MMFF94 minimization) and **Add H** on a 3D structure (`-h`)
- An MMFF94 energy line in the 3D check, if `obenergy` is installed alongside

## Hydrogens, 3D and checking
- **Add H / Remove H** work on the 2D drawing with built-in code (hydrogens are placed in free space around each atom).
- **Generate 3D** sends the drawing to Open Babel and opens the result in the **3D** view (drag to rotate, scroll to zoom).
- **Check 3D** runs built-in checks: overlapping atoms, bond lengths against covalent radii, angles, planarity of double-bonded
  centres, missing hydrogens, and close non-bonded contacts. Click a finding to highlight the atoms in the 3D view.
  Open Babel does not do this check; it is this app's own code and uses rule-of-thumb thresholds, not a force-field validation.

## Features
- Canvas: single/double/triple bonds, atoms (C N O S P F Cl Br I H), rings (3-7, benzene), charges, eraser, move, pan, zoom
- Live formula, molecular weight, net charge, valence warnings (red circle)
- SMILES and Molfile (V2000) import/export, with aromatic SMILES kekulized on load
- Clean up 2D layout, fit to window, undo/redo, PNG export

## Shortcuts
Hover an atom: C N O S P F, L=Cl, B=Br, I, H set the element; + / - change the charge; Delete removes it.
Hover a bond: 1 / 2 / 3 set the order; Delete removes it.
Ctrl/Cmd+Z undo, Ctrl/Cmd+Shift+Z redo, Ctrl/Cmd+L clean up, Ctrl/Cmd+0 fit, right-drag or Move tool to pan, wheel to zoom.

## Limits (v1)
Binary output formats are not supported. No stereo (wedges, E/Z, R/S), no query atoms/R-groups, no reaction arrows, no selection box.
Aromatic rings are stored in Kekule form. Layout of large fused or bridged systems is approximate.
