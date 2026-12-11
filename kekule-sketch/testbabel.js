const B=require('./src/babel.js'), C=require('./src/chem.js');
(async()=>{
  const loc=await B.locate(__dirname + '/tests/fake-obabel'); console.log('locate',loc);
  const none=await B.locate('/nonexistent/obabel'); console.log('missing ->',none.found);
  const f=await B.formats(loc.path); console.log('formats read',f.read.map(x=>x[0]).join(','),'| write',f.write.length);
  const m=C.parseSmiles('CCO'); C.layout(m); const text=C.toMolfile(m);
  const r=await B.convert(loc.path,{text,inFmt:'mol',outFmt:'mol',args:['--gen3d']});
  const m3=C.parseMolfile(r.text); console.log('convert ok',r.ok,'is3d',!!m3.is3d,'log',r.log);
  const bad=await B.convert(loc.path,{text,inFmt:'mol',outFmt:'mol',args:['--bad']}); console.log('failure handled',bad.ok,bad.error);
})();
