# Estado objetivo framework grande/serio

## Completado (evidencia)
- ABI WASM web v1 congelada.
- Módulos nativos (`usar/importar`) + bundler web multi-nivel.
- Async web modelo estable: frontera JS explícita (`obtenerJson`, `accionAsync`), VM sync.
- Backend HTTP nativo + helpers (`util_http.bsk`) + contrato v0.
- Estado compartido: KV global (mutex) + atómico (`kv_sumar`, `kv_guardar_si_no_existe`) + lista atómica (`kv_lista_agregar/leer`).
- Hardening mínimo: validación, errores uniformes, auth Bearer hook, métricas `http_metricas`.
- Smokes CI: web, backend, concurrencia, carga, KV, fullstack.
- Dogfooding: frontend-notas/notas-pro/web-async/web-tareas-v3, backend-api/backend-tareas, fullstack-hola/fullstack-kv/fullstack-tareas.
- Fix correctness: `==/!=` con `nulo`/mixtos.

## Aún experimental / no “grande/serio completo”
- Async dentro de VM/runtime (no hay suspensión/await nativo) — reservado para estudio aparte.
- Concurrencia avanzada: KV/lista atómica (sin colas/transacciones/locks de app).
- Seguridad/carga producción: hardening básico (JWT HS256, rate-limit mínimo, auth hook), sin OAuth provider SaaS ni auditoría.
- DB: SQLite embebido disponible (`db_ejecutar/db_consultar`); sin Postgres/ORM/migraciones.
- Observabilidad: métricas JSON/logs; sin Prometheus/OTel SaaS.
- Módulos/distribución: sin package manager remoto completo; bundler web es textual/simple.
- Releases: proceso mínimo + tag; faltan releases sostenidos en el tiempo.

## Conclusión honesta
Base sólida y usable para frameworks pequeños/medianos y prototipos reales. “Grande/serio completo” requiere madurez adicional en async VM, storage/estado concurrente avanzado, seguridad/carga productiva y releases sostenidos.
