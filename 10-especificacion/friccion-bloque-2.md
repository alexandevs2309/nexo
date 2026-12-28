# Fricción real — Bloque 2 (dogfooding)

Fecha: 2026-12-28

## Frontend (proyecto notas)
1. **Alta — Copiar `pkg/` manualmente en cada proyecto.**  
   Fricción: hay que copiar `web/pkg` a cada app. Mitigación actual: script `web_app.sh`, pero no está integrado al flujo principal.
2. **Media — Render de listas manual en JS (`afterMount` + HTML string).**  
   Fricción: para listas hay que construir HTML y escapar a mano.
3. **Media — No hay dev server integrado en `bsk`.**  
   Fricción: se usa `python3 -m http.server` (solo sirve estáticos).
4. **Baja — API del framework aún experimental.**  
   Fricción: nombres/helpers pueden cambiar; falta guía más completa.

## Backend (proyecto API)
1. **Alta — Firmas HTTP fáciles de confundir (descubierto al usar).**  
   - `http_escuchar(host, puerto)` (no 1 solo string).
   - `http_responder(conn, status, headers, body)` (orden fácil de invertir).
   - `http_req_query(conn)` devuelve query string completa, no por clave.
2. **Alta — No hay router/middleware en BASILISCO, solo patrón manual.**  
   Fricción: muchos `si` y repetición.
3. **Media — Estado mutable compartido entre workers no está resuelto/documentado.**  
   Fricción: limita APIs con datos en memoria.
4. **Baja — Respuestas JSON armadas a mano con strings.**  
   Fricción: propenso a errores/escape.

## Prioridad sugerida (Bloque 3/4)
1. Documentar firmas HTTP con ejemplos claros (ya iniciado).
2. Añadir helpers/router mínimo backend (BASILISCO o stdlib).
3. Mejorar DX web (comando/flujo único, plantilla más guiada).
4. Evaluar helper de query param / JSON response.
