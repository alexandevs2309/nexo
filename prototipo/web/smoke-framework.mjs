import fs from 'node:fs';
import path from 'node:path';

function ok(name, cond) {
  if (!cond) throw new Error(`FAIL: ${name}`);
  console.log(`ok - ${name}`);
}

const root = process.cwd();
const fw = path.join(root, 'prototipo/web/framework.js');
const src = fs.readFileSync(fw, 'utf8');
for (const name of ['crearRuntime', 'crearApp', 'montarApp', 'crearRouter']) {
  ok(`export ${name}`, src.includes(`export async function ${name}`) || src.includes(`export function ${name}`));
}

const plantilla = ['index.html','main.js','app.bsk','framework.js','README.md'].map(f=>path.join(root,'prototipo/plantillas/web',f));
for (const f of plantilla) ok(`plantilla ${path.basename(f)}`, fs.existsSync(f));

const appReal = ['index.html','main.js','app.bsk','framework.js','README.md'].map(f=>path.join(root,'prototipo/ejemplos/web-app-real',f));
for (const f of appReal) ok(`app-real ${path.basename(f)}`, fs.existsSync(f));

console.log('SMOKE FRAMEWORK OK');
