import path from 'node:path';
import { pathToFileURL } from 'node:url';

const pkg = process.argv[2];
if (!pkg) {
  console.error('uso: node prototipo/web/smoke-abi.mjs /ruta/a/pkg/basilisco.js');
  process.exit(2);
}
const mod = await import(pathToFileURL(path.resolve(pkg)).href);
// nodejs target auto-inits; web target needs default()
if (typeof mod.default === 'function') {
  try { await mod.default(); } catch (_) {}
}

function check(name, cond) {
  if (!cond) throw new Error(`FAIL: ${name}`);
  console.log(`ok - ${name}`);
}

const r1 = JSON.parse(mod.ejecutar_fuente('funcion main() -> entero {\n  mostrar("hola")\n  retornar 7\n}'));
check('ejecutar_fuente ok', r1.ok === true);
check('ejecutar_fuente salida', r1.salida === 'hola\n');
check('ejecutar_fuente resultado', r1.resultado === '7');
check('ejecutar_fuente tipo', r1.resultado_tipo === 'entero');

const r2 = JSON.parse(mod.invocar_funcion_con_args('funcion suma(a: entero, b: entero) -> entero { retornar a + b }', 'suma', '[2, 3]'));
check('invocar args ok', r2.ok === true && r2.resultado === '5' && r2.resultado_tipo === 'entero');

const r3 = JSON.parse(mod.invocar_funcion('funcion saludar() -> texto { retornar "hola" }', 'saludar'));
check('invocar texto', r3.ok === true && r3.resultado === 'hola' && r3.resultado_tipo === 'texto');

const r4 = JSON.parse(mod.ejecutar_fuente('funcion main() -> entero { retornar no_existe }'));
check('error estructurado', r4.ok === false && typeof r4.error === 'string' && r4.error.length > 0);

console.log('SMOKE ABI OK');
