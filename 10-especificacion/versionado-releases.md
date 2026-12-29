# Versionado y Releases (framework)

## Versión actual
- Framework web (JS): v0.1.0 (experimental-estable, API documentada en `framework-api-v1.md`)
- ABI WASM web: v1 congelada (`wasm-abi-web-v1.md`)
- Backend helpers (`util_http.bsk`): v0.1 (experimental)
- Runtime KV: v0.1 (experimental)

## Política
- Cambio incompatible => nueva versión mayor (v2) + nota de migración.
- ABI WASM v1 no se rompe sin v2.
- Smokes CI deben pasar antes de tag.

## Release (proceso mínimo)
1. CI verde.
2. Actualizar docs de estado/contrato.
3. Tag git `framework-v0.x.y`.
4. Registrar cambios en commit/tag message.

## Apps (dogfooding)
- Ver `dogfooding.md`. Apps pequeñas/medianas de referencia; no SLA.
