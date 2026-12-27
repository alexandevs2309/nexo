# BASILISCO Web (REC-02 spike)

Spike mínimo para ejecutar BASILISCO en navegador/Node vía `wasm32` + `wasm-bindgen`.

## Build

```bash
# Requiere wasm-pack
cd prototipo
wasm-pack build --target web --out-dir web/pkg -- --features wasm-web
```

## Demo local

Servir `prototipo/web/` con un servidor estático (por CORS de módulos ES):

```bash
cd prototipo/web
python3 -m http.server 8080
# abrir http://localhost:8080
```

## API JS

```js
import init, { ejecutar_fuente, version } from "./pkg/basilisco.js";
await init();
console.log(version());
const r = JSON.parse(ejecutar_fuente(`
funcion main() -> entero {
  mostrar("hola web")
  retornar 0
}
`));
console.log(r); // { ok: true, salida: "hola web\n", resultado: "0" }
```
