# Estado de Estabilidad (BASILISCO)

Fecha: 2026-12-28  
Regla: no marcar estable sin evidencia repetible.

## Estable (uso normal, evitar romper)
- Núcleo del lenguaje y CLI base (`bsk check/run/test/fmt` según docs existentes).
- ABI Web v1 (contrato documentado): `version`, `ejecutar_fuente`, `invocar_funcion`, `invocar_funcion_con_args` y variantes `_async`.
  - Congelada: no romper nombres/parámetros/formato JSON sin nota de versión y migración.

## Experimental (puede cambiar)
- Framework web frontend (`prototipo/web/framework.js`, plantilla y ejemplos).
  - API puede cambiar (`crearApp`, `montarApp`, `crearRouter`, helpers `data-bsk-*`).
- Backend web nativo (patrón/framework mínimo).
  - Se basa en primitivas HTTP nativas existentes; la capa de conveniencia/ejemplos puede cambiar.
- Host imports web (`web_*`) y empaquetado web (pueden ampliar/cambiar con cuidado).

## No soportado / límite actual
- Async dentro de BASILISCO VM (usar frontera JS/host).
- Reactividad/virtual DOM/router avanzado tipo frameworks grandes.
- Garantía de producción/escala para web/backend.

## Regla de cambio
- Cambio estable: requiere doc + prueba/smoke + nota de compatibilidad.
- Cambio experimental: requiere doc y ejemplo actualizado.
