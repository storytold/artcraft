/* Thin wrapper that runs the Open Babel command-line tools (obabel, obenergy) as separate processes.
   Open Babel is GPL-2.0 licensed software that the user installs separately; this app only launches it. */
const { execFile } = require('child_process');
const fs = require('fs'), os = require('os'), path = require('path');

const WIN = process.platform === 'win32';
const EXTRA = WIN ? [] : ['/opt/homebrew/bin', '/usr/local/bin', '/usr/bin', '/opt/local/bin', '/snap/bin'];
function env() { return Object.assign({}, process.env, { PATH: [process.env.PATH || '', ...EXTRA].join(path.delimiter) }); }

function run(exe, args, opts) {
  return new Promise((resolve) => {
    execFile(exe, args, Object.assign({ env: env(), timeout: 120000, maxBuffer: 64 * 1024 * 1024, windowsHide: true }, opts), (err, stdout, stderr) =>
      resolve({ err, stdout: String(stdout || ''), stderr: String(stderr || '') }));
  });
}

async function locate(custom) {
  const list = [custom, 'obabel', ...(WIN ? ['C:\\Program Files\\OpenBabel-3.1.1\\obabel.exe', 'C:\\Program Files (x86)\\OpenBabel-3.1.1\\obabel.exe'] : [])].filter(Boolean);
  for (const exe of list) {
    const r = await run(exe, ['-V'], { timeout: 15000 });
    const m = /Open Babel\s+([\d.]+)/i.exec(r.stdout + r.stderr);
    if (!r.err || m) { if (m || (!r.err && /babel/i.test(r.stdout + r.stderr))) return { found: true, path: exe, version: m ? m[1] : 'unknown' }; }
  }
  return { found: false };
}

async function formats(exe) {
  const out = { read: [], write: [] };
  for (const kind of ['read', 'write']) {
    let r = await run(exe, ['-L', 'formats', kind], { timeout: 30000 });
    if (!/^\S+\s+--\s+/m.test(r.stdout + r.stderr)) r = await run(exe, ['-L', 'formats'], { timeout: 30000 });
    const seen = new Set();
    for (const line of (r.stdout + '\n' + r.stderr).split('\n')) {
      const m = /^(\S+)\s+--\s+(.*?)\s*$/.exec(line);
      if (m && !seen.has(m[1])) { seen.add(m[1]); out[kind].push([m[1], m[2]]); }
    }
  }
  return out;
}

// Convert text between formats using temp files. args are extra obabel options, e.g. ['--gen3d'].
async function convert(exe, { text, inFmt, outFmt, args }) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'kekule-'));
  try {
    const inFile = path.join(dir, 'in.' + inFmt), outFile = path.join(dir, 'out.' + outFmt);
    fs.writeFileSync(inFile, text);
    const r = await run(exe, [inFile, '-O', outFile, ...(args || [])], { cwd: dir });
    if (!fs.existsSync(outFile) || !fs.statSync(outFile).size) {
      return { ok: false, error: (r.stderr || (r.err && r.err.message) || 'Open Babel produced no output').trim().split('\n').slice(-3).join(' ') };
    }
    return { ok: true, text: fs.readFileSync(outFile, 'utf8'), log: r.stderr.trim() };
  } finally { fs.rmSync(dir, { recursive: true, force: true }); }
}

async function energy(exe, text, ff) {
  const sib = path.join(path.dirname(exe), WIN ? 'obenergy.exe' : 'obenergy');
  const tool = path.isAbsolute(exe) && fs.existsSync(sib) ? sib : 'obenergy';
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'kekule-'));
  try {
    const f = path.join(dir, 'in.mol'); fs.writeFileSync(f, text);
    const r = await run(tool, ['-ff', ff || 'MMFF94', f], { timeout: 60000 });
    const m = /TOTAL ENERGY\s*=\s*(-?[\d.]+)\s*(\S+)/i.exec(r.stdout + r.stderr);
    return m ? { value: parseFloat(m[1]), unit: m[2] } : null;
  } finally { fs.rmSync(dir, { recursive: true, force: true }); }
}

module.exports = { locate, formats, convert, energy };
