# BASILISCO — Checklist de seguridad para runtime/framework web (borrador)

> **Fecha:** 2026-12-04 | **Estado:** Borrador | **Aplica a:** WS2/WS3/WS6

## Entrada/red
- [ ] Timeout lectura/escritura/idle configurado.
- [ ] Límites: request line, headers, body, conexiones, backlog.
- [ ] Parser HTTP estricto; rechaza malformado con código adecuado.
- [ ] Fuzz de parser antes de exponer.

## Ejecución
- [ ] Sin panic por input externo; errores diagnósticos controlados.
- [ ] Sin ejecución de shell/comandos desde request.
- [ ] Sin acceso FS arbitrario desde handlers por defecto.
- [ ] Límites de CPU/memoria por proceso/handler documentados.

## Datos/logs
- [ ] No loguear secretos/headers sensibles/body completo por defecto.
- [ ] Redacción de credenciales en logs.
- [ ] Errores internos no exponen stack/paths sensibles al cliente.

## Dependencias/suministro
- [ ] Dependencias auditadas (`cargo audit`/política equivalente) cuando aplique.
- [ ] Builds reproducibles donde sea posible.
- [ ] Artefactos con SHA256.

## Verificación
- [ ] Tests de límites (413/408/431/400).
- [ ] Prueba de carga básica (no DoS trivial).
- [ ] Revisión de código enfocada en seguridad antes de anunciar.
