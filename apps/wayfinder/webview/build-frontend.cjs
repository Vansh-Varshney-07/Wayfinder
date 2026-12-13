const fs = require('node:fs');
const path = require('node:path');
const esbuild = require('esbuild');
const babel = require('@babel/core');

const dist = path.join(__dirname, 'dist');
const source = path.join(__dirname, 'frontend');
const solid = {
  name: 'solid-tsx',
  setup(build) {
    build.onLoad({ filter: /\.tsx$/ }, async ({ path: filename }) => {
      const result = await babel.transformFileAsync(filename, {
        babelrc: false,
        configFile: false,
        presets: ['babel-preset-solid', '@babel/preset-typescript'],
      });
      return { contents: result.code, loader: 'js' };
    });
  },
};

async function build() {
  await esbuild.build({
    entryPoints: ['app', 'trial'].map((name) => path.join(source, name + '.tsx')),
    outdir: dist,
    bundle: true,
    format: 'esm',
    plugins: [solid],
    minify: true,
    target: 'chrome110',
    define: { 'process.env.NODE_ENV': '"production"' },
  });
  for (const name of ['index.html', 'trial.html']) {
    fs.copyFileSync(path.join(source, name), path.join(dist, name));
  }
  fs.copyFileSync(require.resolve('pdfjs-dist/build/pdf.worker.mjs'), path.join(dist, 'pdf.worker.js'));
}

build().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
