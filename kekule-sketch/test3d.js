const C=require('./src/chem.js'); global.Chem=C; const T=require('./src/chem3d.js');
// hydrogens
let m=C.parseSmiles('CC(=O)O'); C.layout(m); const nh=C.addHydrogens(m);
const p=C.formulaParts(m); console.log('addH', nh, p.formula, p.mass.toFixed(2), 'atoms', m.atoms.length);
console.log('removeH', C.removeHydrogens(m), C.formulaParts(m).formula, C.toSmiles(m));
let b=C.parseSmiles('c1ccccc1'); C.layout(b); C.addHydrogens(b); console.log('benzene+H', C.formulaParts(b).formula, 'smiles', C.toSmiles(b));
// 3D: methane (ideal) and molfile roundtrip with z
const k=1.09/Math.sqrt(3), meth={atoms:[{el:'C',x:0,y:0,z:0,charge:0},{el:'H',x:k,y:k,z:k,charge:0},{el:'H',x:-k,y:-k,z:k,charge:0},{el:'H',x:-k,y:k,z:-k,charge:0},{el:'H',x:k,y:-k,z:-k,charge:0}],bonds:[1,2,3,4].map(i=>({a:0,b:i,order:1}))};
const mf=C.toMolfile(meth); const back=C.parseMolfile(mf);
console.log('3D roundtrip', back.is3d, back.atoms[1].z.toFixed(3), 'bond len kept', Math.hypot(back.atoms[1].x,back.atoms[1].y,back.atoms[1].z).toFixed(3));
let r=T.check(back); console.log('methane check:', r.errors, r.warnings, r.items.map(i=>i.level+': '+i.msg));
// broken: stretch one C-H, squash another H onto a third, flat molecule
const bad=JSON.parse(JSON.stringify(meth)); bad.atoms[1].x*=2; bad.atoms[1].y*=2; bad.atoms[1].z*=2; bad.atoms[3].x=bad.atoms[2].x+0.1; bad.atoms[3].y=bad.atoms[2].y; bad.atoms[3].z=bad.atoms[2].z;
r=T.check(bad); console.log('bad check:', r.errors, r.warnings); r.items.forEach(i=>console.log('  ',i.level,i.msg));
console.log('flat:', T.check(m).items[0].msg);
const noh=JSON.parse(JSON.stringify(meth)); noh.atoms=noh.atoms.slice(0,3); noh.bonds=noh.bonds.slice(0,2); console.log('missing H:', T.check(noh).items.map(i=>i.msg));
