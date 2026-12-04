# Basilisco Web Demo

Aplicación web demostrativa con backend escrito en BASILISCO (`.bsk`).

## Qué demuestra
- Servidor HTTP real con `http_escuchar` / `http_servir`
- Ruteo manual por método/ruta
- Endpoints JSON (`/api/health`, `/api/info`, `/api/products`, `/api/products/:id`)
- POST con lectura de cuerpo (`http_req_cuerpo`) y parseo JSON (`json_parsear`)
- Respuestas HTML/CSS/JS servidas por el backend (`http_responder_archivo`)
- 404 para rutas inexistentes
- 400 para body vacío en POST

## Requisitos / runtime
- Ejecutar desde la raíz del repo (las rutas de archivos estáticos son relativas).
- Binario recomendado: `prototipo/target/debug/bsk` (compilado desde este repo).
- El binario instalado `bsk 0.8.0` verificado en esta máquina **no** expone los builtins de servidor WS3 (`http_escuchar`, etc.), por lo que esta demo requiere un binario construido desde fuente que incluya WS3.

## Ejecutar
```bash
cd /home/auron/Escritorio/nexo-base-ultra-completa-0.2/nexo-base-ultra-completa-0.2
./examples/web_demo_basilisco/run.sh
# abrir http://127.0.0.1:8080
```

## Prueba rápida
```bash
./examples/web_demo_basilisco/test_smoke.sh
```

## Limitaciones conocidas (demo)
- Sin persistencia compartida entre workers (estado en memoria no compartido entre hilos/workers).
- Routing manual (sin router declarativo).
- No TLS en esta demo (el runtime tiene `https_escuchar` experimental en fuente).
- Persistencia real/stateful compartido requiere diseño adicional (canales/almacenamiento externo).

## Nota runtime
- La demo usa `json_intentar_parsear` (fuente actual) para devolver 400 limpio ante JSON inválido.

