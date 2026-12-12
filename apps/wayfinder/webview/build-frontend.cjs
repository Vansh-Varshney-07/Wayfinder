const fs = require('node:fs');
const path = require('node:path');
const esbuild = require('esbuild');

const root = __dirname;
const dist = path.join(root, 'dist');
const source = path.join(root, 'frontend');
fs.mkdirSync(dist, {recursive: true});
fs.copyFileSync(path.join(source, 'index.html'), path.join(dist, 'index.html'));
fs.copyFileSync(require.resolve('pdfjs-dist/build/pdf.worker.mjs'), path.join(dist, 'pdf.worker.js'));

esbuild.buildSync({
  entryPoints: [path.join(source, 'app.tsx')],
  outfile: path.join(dist, 'app.js'),
  bundle: true,
  format: 'esm',
  jsx: 'automatic',
  minify: true,
  target: 'chrome110',
  define: {'process.env.NODE_ENV': '"production"'},
});

fs.copyFileSync(path.join(source, 'trial.html'), path.join(dist, 'trial.html'));
esbuild.buildSync({
  entryPoints:[path.join(source,'trial.tsx')],outfile:path.join(dist,'trial.js'),
  bundle:true,format:'esm',jsx:'automatic',minify:true,target:'chrome110',
  define:{'process.env.NODE_ENV':'"production"'}
});
