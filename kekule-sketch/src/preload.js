const { contextBridge, ipcRenderer } = require('electron');
contextBridge.exposeInMainWorld('api', {
  open: () => ipcRenderer.invoke('open'),
  save: (defaultPath, text, ext, label) => ipcRenderer.invoke('save', { defaultPath, text, ext, label }),
  babelStatus: () => ipcRenderer.invoke('babel:status'),
  babelSetPath: () => ipcRenderer.invoke('babel:setpath'),
  babelFormats: () => ipcRenderer.invoke('babel:formats'),
  babelConvert: (req) => ipcRenderer.invoke('babel:convert', req),
  babelEnergy: (text) => ipcRenderer.invoke('babel:energy', text),
  png: (dataUrl) => ipcRenderer.invoke('png', dataUrl),
  onMenu: (cb) => ipcRenderer.on('menu', (_e, cmd) => cb(cmd)),
});
