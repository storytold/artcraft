const C = require('./src/chem.js');
const tests = {
  ethanol:['CCO','C2H6O',46.07],
  benzene:['c1ccccc1','C6H6',78.11],
  aspirin:['CC(=O)Oc1ccccc1C(=O)O','C9H8O4',180.16],
  caffeine:['Cn1cnc2c1c(=O)n(C)c(=O)n2C','C8H10N4O2',194.19],
  ammonium:['[NH4+]','H4N+',18.04],
  naphthalene:['c1ccc2ccccc2c1','C10H8',128.17],
  pyrrole:['c1cc[nH]c1','C4H5N',67.09],
  acetate:['CC(=O)[O-]','C2H3O2-',59.04],
  nitro:['C[N+](=O)[O-]','CH3NO2',61.04],
  cyclohexane:['C1CCCCC1','C6H12',84.16],
};
let bad=0;
for (const [k,[s,f,m]] of Object.entries(tests)) {
  const mol=C.parseSmiles(s); const p=C.formulaParts(mol);
  const ok = p.formula===f && Math.abs(p.mass-m)<0.02;
  if(!ok) bad++;
  C.layout(mol);
  const lens=mol.bonds.map(b=>Math.hypot(mol.atoms[b.a].x-mol.atoms[b.b].x,mol.atoms[b.a].y-mol.atoms[b.b].y));
  let mind=1e9; for(let i=0;i<mol.atoms.length;i++)for(let j=i+1;j<mol.atoms.length;j++)mind=Math.min(mind,Math.hypot(mol.atoms[i].x-mol.atoms[j].x,mol.atoms[i].y-mol.atoms[j].y));
  const out=C.toSmiles(mol);
  const re=C.formulaParts(C.parseSmiles(out));
  const mf=C.parseMolfile(C.toMolfile(mol)); const pf=C.formulaParts(mf);
  console.log(ok?'OK  ':'FAIL',k,p.formula,p.mass.toFixed(2),'| out',out,'| rt',re.formula===f,pf.formula===f,'| bond',Math.min(...lens).toFixed(2),Math.max(...lens).toFixed(2),'minDist',mind.toFixed(2));
}
console.log(bad?'FAILURES '+bad:'all formula checks passed');
