const { app, BrowserWindow, Menu, dialog, ipcMain } = require('electron');
const fs = require('fs');
const path = require('path');
const babel = require('./babel');
let win, babelInfo = null;
const settingsFile = () => path.join(app.getPath('userData'), 'settings.json');
const readSettings = () => { try { return JSON.parse(fs.readFileSync(settingsFile(), 'utf8')); } catch (e) { return {}; } };
const writeSettings = (o) => { try { fs.writeFileSync(settingsFile(), JSON.stringify(o)); } catch (e) { /* ignore */ } };

function send(cmd) { if (win) win.webContents.send('menu', cmd); }

function createWindow() {
  win = new BrowserWindow({
    width: 1200, height: 780, minWidth: 860, minHeight: 540, title: 'Kekule Sketch',
    backgroundColor: '#eef2f4',
    webPreferences: { preload: path.join(__dirname, 'preload.js'), contextIsolation: true, nodeIntegration: false, sandbox: true },
  });
  win.loadFile(path.join(__dirname, 'index.html'));
}

const isMac = process.platform === 'darwin';
const template = [
  ...(isMac ? [{ role: 'appMenu' }] : []),
  { label: 'File', submenu: [
    { label: 'New', accelerator: 'CmdOrCtrl+N', click: () => send('new') },
    { label: 'Open…', accelerator: 'CmdOrCtrl+O', click: () => send('open') },
    { label: 'Save as Molfile…', accelerator: 'CmdOrCtrl+S', click: () => send('save') },
    { label: 'Export / convert…', accelerator: 'CmdOrCtrl+Shift+E', click: () => send('export') },
    { label: 'Export PNG…', accelerator: 'CmdOrCtrl+E', click: () => send('png') },
    { type: 'separator' }, isMac ? { role: 'close' } : { role: 'quit' },
  ] },
  { label: 'Edit', submenu: [
    { label: 'Undo', accelerator: 'CmdOrCtrl+Z', click: () => send('undo') },
    { label: 'Redo', accelerator: 'CmdOrCtrl+Shift+Z', click: () => send('redo') },
    { type: 'separator' },
    { label: 'Add hydrogens', accelerator: 'CmdOrCtrl+H', click: () => send('addh') },
    { label: 'Generate 3D', accelerator: 'CmdOrCtrl+3', click: () => send('gen3d') },
    { label: 'Check 3D structure', accelerator: 'CmdOrCtrl+Shift+3', click: () => send('check3d') },
    { label: 'Clean up layout', accelerator: 'CmdOrCtrl+L', click: () => send('clean') },
    { label: 'Fit to window', accelerator: 'CmdOrCtrl+0', click: () => send('fit') },
    { type: 'separator' }, { role: 'cut' }, { role: 'copy' }, { role: 'paste' }, { role: 'selectAll' },
  ] },
  { label: 'View', submenu: [{ role: 'reload' }, { role: 'toggleDevTools' }, { role: 'togglefullscreen' }] },
];

ipcMain.handle('open', async () => {
  const r = await dialog.showOpenDialog(win, { properties: ['openFile'], filters: [
    { name: 'All files', extensions: ['*'] }, { name: 'Common structure files', extensions: ['mol', 'sdf', 'mol2', 'pdb', 'xyz', 'smi', 'cml', 'inchi'] }] });
  if (r.canceled || !r.filePaths[0]) return null;
  const name = path.basename(r.filePaths[0]);
  return { name, ext: path.extname(name).slice(1).toLowerCase(), text: fs.readFileSync(r.filePaths[0], 'utf8') };
});
ipcMain.handle('save', async (_e, { defaultPath, text, ext, label }) => {
  const r = await dialog.showSaveDialog(win, { defaultPath, filters: [{ name: label || 'Structure file', extensions: [ext || 'mol'] }, { name: 'All files', extensions: ['*'] }] });
  if (r.canceled || !r.filePath) return false;
  fs.writeFileSync(r.filePath, text); return true;
});
ipcMain.handle('png', async (_e, dataUrl) => {
  const r = await dialog.showSaveDialog(win, { defaultPath: 'structure.png', filters: [{ name: 'PNG image', extensions: ['png'] }] });
  if (r.canceled || !r.filePath) return false;
  fs.writeFileSync(r.filePath, Buffer.from(dataUrl.split(',')[1], 'base64')); return true;
});

ipcMain.handle('babel:status', async () => { babelInfo = await babel.locate(readSettings().babelPath); return babelInfo; });
ipcMain.handle('babel:setpath', async () => {
  const r = await dialog.showOpenDialog(win, { title: 'Select the obabel executable', properties: ['openFile'] });
  if (r.canceled || !r.filePaths[0]) return babelInfo;
  const info = await babel.locate(r.filePaths[0]);
  if (info.found) { writeSettings(Object.assign(readSettings(), { babelPath: r.filePaths[0] })); babelInfo = info; }
  return info;
});
ipcMain.handle('babel:formats', async () => (babelInfo && babelInfo.found ? babel.formats(babelInfo.path) : { read: [], write: [] }));
ipcMain.handle('babel:convert', async (_e, req) => {
  if (!babelInfo || !babelInfo.found) return { ok: false, error: 'Open Babel was not found. Install it from openbabel.org and use "Set path".' };
  try { return await babel.convert(babelInfo.path, req); } catch (e) { return { ok: false, error: e.message }; }
});
ipcMain.handle('babel:energy', async (_e, text) => {
  if (!babelInfo || !babelInfo.found) return null;
  try { return await babel.energy(babelInfo.path, text); } catch (e) { return null; }
});

app.whenReady().then(() => {
  Menu.setApplicationMenu(Menu.buildFromTemplate(template));
  createWindow();
  app.on('activate', () => { if (!BrowserWindow.getAllWindows().length) createWindow(); });
});
app.on('window-all-closed', () => { if (!isMac) app.quit(); });
