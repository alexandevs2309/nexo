# BASILISCO Web Application Validation

- Fecha: 2026-12-04
- Alcance: investigación + implementación acotada de demo web con backend BASILISCO.
- Gobernanza: sin commits/push/releases; sin modificación de `DEVELOPMENT_STATE.md` ni `ROADMAP_MASTER.md`; sin cierre de fase.

## 1. Auditoría previa (resumen)

### Componentes inspeccionados
- `prototipo/src/evaluador.rs` (builtins WS3 HTTP/TLS, dispatcher, http_servir, parser HTTP)
- `prototipo/src/vm.rs` (registro/ejecución de builtins nativos, http_servir VM)
- `prototipo/src/valor.rs` (`ServidorHttp`, `ConexionHttp`, stream TCP/TLS)
- `prototipo/src/http.rs` (cliente HTTP: `http_get`/`http_post`)
- `prototipo/tests/http_server_ws3.rs` (suite WS3)
- `docs/reports/BASILISCO_WS3_HTTP_SERVER_STATUS_2026-12-04.md` y reportes WS3 relacionados

### Hallazgos de arquitectura
- Backend HTTP WS3 está implementado en fuente (TW + VM) como builtins nativos: `http_escuchar`, `http_aceptar`, `http_responder`, `http_cerrar_servidor`, `http_req_*`, `http_servir`, `http_siguiente`, `http_responder_archivo`, `http_metricas`, `http_responder_chunked`, streaming (`http_responder_inicio/enviar_chunk/responder_fin`), `https_escuchar`.
- `http_servir` ejecuta handlers por conexión con control de workers (`max_workers`) y límites configurables.
- Cliente HTTP (`http_get`/`http_post`) existe en `prototipo/src/http.rs`.

## 2. Verificación de runtime instalado vs fuente

### Binario instalado (sistema)
- Ejecutable: `/home/auron/.local/bin/bsk`
- Versión reportada: `BASILISCO 0.8.0` (`bsk version` / `bsk --version`)

Prueba real (instalado 0.8.0):
- `http_escuchar` / `http_cerrar_servidor`: **NO disponibles** (`variable no definida: http_escuchar`).
- Conclusión: el binario instalado 0.8.0 no expone los builtins de servidor WS3 presentes en la fuente actual.

### Binario de trabajo (fuente, aislado en target del prototipo)
- Binario: `prototipo/target/debug/bsk` (compilado desde fuente local)
- Ejecución WS3: **OK** en smoke/manual para servidor HTTP.

Clasificación solicitada:
1. **Implementado en repo fuente:** servidor WS3 HTTP + TLS básico/mTLS opcional (experimental).
2. **Compilado en binario de trabajo (source build):** sí.
3. **Accesible desde `.bsk` en binario de trabajo:** sí.
4. **Probado en ejecución real:** sí (smoke + tests WS3).
5. **Disponible en binario instalado 0.8.0:** servidor WS3 **no** (drift binario instalado vs fuente).

No se modificó runtime para ocultar drift de distribución.

## 3. Aplicación web construida

Ubicación: `examples/web_demo_basilisco/`

### Arquitectura
- `app.bsk`: entrypoint + router/handlers + respuestas JSON/HTML + validación básica.
- `public/index.html`: UI principal (responsive).
- `public/styles.css`: estilos.
- `public/app.js`: consumo real de API con `fetch`.
- `run.sh`: arranque (usa binario fuente por defecto).
- `test_smoke.sh`: prueba automática con `curl`.

### Endpoints (backend BASILISCO)
- `GET /` → HTML
- `GET /styles.css` → CSS
- `GET /app.js` → JS
- `GET /api/health` → JSON estado
- `GET /api/info` → JSON con métricas runtime (`http_metricas`)
- `GET /api/products` → JSON catálogo
- `GET /api/products/:id` (ruteo manual por prefijo) → JSON detalle o 404
- `POST /api/products` → valida body no vacío, parsea JSON, responde 201 (eco controlado)
- Rutas inexistentes → 404 JSON

### Funciones BASILISCO usadas (principales)
- Servidor: `http_escuchar`, `http_servir`, `http_responder`, `http_responder_archivo`, `http_metricas`
- Request: `http_req_metodo`, `http_req_path`, `http_req_cuerpo`
- Utilidades: `json_parsear`, `empieza_con`, `reemplazar`, `mostrar`

## 4. Pruebas ejecutadas (evidencia real)

### 4.1 Smoke automatizado (script)
Comando:
```bash
./examples/web_demo_basilisco/test_smoke.sh
```
Resultado: **OK** (salida observada)
- `/api/health` -> `{"status":"ok","service":"basilisco-web-demo","version":"0.8.0"}`
- `/api/info` -> JSON métricas (incluye `requests_total`, `responses_total`, `status_2xx/4xx/5xx`, `bytes_out`)
- `/api/products` -> lista JSON (3 productos)
- `/api/products/1` -> detalle JSON
- `/api/products/999` -> 404 JSON
- `POST /api/products` (JSON válido) -> 201 JSON eco
- `POST /api/products` body vacío -> 400 JSON
- `POST /api/products` JSON inválido -> 400 JSON (con `json_intentar_parsear`)
- `PUT /api/products` -> 405 JSON
- `/` `/styles.css` `/app.js` -> HTTP 200 con tamaños reales
- `/nope` -> 404 JSON

### 4.2 Prueba manual con curl (proceso externo)
Se validó arranque real y respuestas reales (ver también logs `/tmp/opencode/webdemo2.log`):
- GET health/info/products/detail/404: OK
- POST válido: 201 OK
- Archivos estáticos: 200 OK
- POST JSON inválido: handler falla por `json_parsear` (conexión cortada, sin respuesta 400 limpia). El servidor siguió vivo para requests siguientes.

### 4.3 VM y Tree-Walk
Comandos ejecutados (arranque real + curl externo):
- `./prototipo/target/debug/bsk --motor=vm run examples/web_demo_basilisco/app.bsk` -> **OK** (health/products/POST)
- `./prototipo/target/debug/bsk --motor=arbol run examples/web_demo_basilisco/app.bsk` -> **OK** (health/products/POST)

### 4.4 Tests WS3 del runtime (regresión local)
- `cargo test --test http_server_ws3 -- --test-threads=1` -> **PASS (21 passed, 0 failed)**.

## 5. Diferencias VM/Tree-Walk observadas
- En esta demo web: no se observó diferencia funcional en endpoints probados (VM y TW respondieron OK).
- Diferencia conocida del CLI: si VM falla, puede hacer fallback a Tree-Walk (se observó en sesiones previas por timeout de accept; bug corregido en fuente local durante el trabajo reciente).

## 6. Limitaciones detectadas (reales)
- **Drift de distribución:** `bsk 0.8.0` instalado no incluye WS3 server builtins; la demo requiere binario compilado desde fuente.
- **Sin try/catch en BSK:** para JSON inválido se agregó `json_intentar_parsear` (fuente local) y la demo devuelve 400 limpio; sigue faltando manejo general de excepciones en BSK.
- **Sin estado compartido seguro entre workers:** POST no persiste catálogo global compartido (se devuelve eco controlado).
- **Routing manual:** no hay router declarativo/middleware framework en runtime.
- **WS3 experimental/no productivo:** sin HTTP/2, sin hardening completo, observabilidad básica.
- **D2/D3 bloqueados externamente:** certificación multiplataforma y registry productivo no cerrados.

## 7. Capacidades que requieren desarrollo
- Manejo de errores recuperable general en BSK (try/catch o `intentar/resultado`) para errores de runtime no JSON.
- Estado compartido/almacenamiento concurrente seguro para apps web stateful.
- Router/middleware/framework DX nativo.
- Mejor 400/422 automático para parseo JSON inválido.
- Evidencia multiplataforma (D2) y packaging/registry productivo (D3) con gobernanza.

## 8. Estado final (honesto)
- **Completado:** demo web funcional con backend BASILISCO (fuente/binario de trabajo), endpoints reales, pruebas curl/VM/TW y smoke script.
- **No completado / bloqueado para “producto cerrado”:** paridad con binario instalado 0.8.0 (no trae WS3 server), manejo elegante de JSON inválido por falta de try/catch, certificación multiplataforma y release/productización.
