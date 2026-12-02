# BASILISCO C4 — Auditoría de stdlib (estado actual)

> **Fecha:** 2026-12-02  
> **Bloque:** C4 Stdlib consistente (Fase C)  
> **Tipo:** auditoría/inventario rápido, sin cambios de comportamiento

## 1. Resumen ejecutivo

La stdlib está implementada principalmente como **builtins en evaluador/VM** (no como módulos stdlib separados). Hay buena cobertura en áreas básicas (texto, colecciones, conversiones, archivos, JSON, fechas, HTTP cliente mínimo, concurrencia, FFI). La consistencia de errores/nombres/contratos es mixta y hay smells ya identificados.

**Dictamen C4 actual:** **PARCIAL / FUNCIONAL, CONSISTENCIA PENDIENTE**.

## 2. Inventario (NOMBRES_RESERVADOS observados en evaluador)

- **Control/flujo:** si, sino, mientras, para, cada, en, romper, continuar, intentar, rescatar, retornar, funcion, sea, var, dato, const
- **Salida/entrada:** mostrar, mostrar_sin_salto, leer, leer_entero, leer_decimal, leer_real
- **Texto:** longitud, contiene, empieza_con, termina_con, es_vacio, mayusculas, minusculas, recortar, reemplazar, subcadena, dividir, unir, a_entero, a_decimal, a_real, texto
- **Numérico:** abs, max, min, raiz, potencia, redondear, piso, techo
- **Colecciones:** map, filtrar, reducir, posicion, repetir, agregar, eliminar, invertir, ordenar
- **Archivos:** abrir, leer_linea, leer_todo, escribir, escribir_linea, cerrar, fin_de_archivo, existe_archivo, leer_archivo, escribir_archivo
- **Concurrencia:** iniciar_tarea, crear_canal, enviar, recibir, cerrar_canal, esperar_tarea
- **FFI:** cargar_ffi, llamar_ffi, descargar_ffi
- **JSON:** json_parsear, json_serializar, json_obtener
- **Fecha/hora:** ahora, fecha_actual, formatear_fecha
- **HTTP:** http_get, http_post

## 3. Cobertura de tests conformidad observada

`prototipo/tests/conformidad_*.rs`: arreglos_listas, control, conversiones, funciones_extra, funciones, io, json, precedencia, semantica, texto_ops, texto, tipos, vm_helper. Buena base de conformidad; profundidad variable por módulo.

## 4. Hallazgos

### S4-1 — Errores no uniformes (MEDIO)
- HTTP mapeado a `FFIInvalido/ErrorInvocacion` (N2).
- Concurrencia usa `NoSoportado` con mensajes (C2.2 diferido).
- Algunas áreas usan causas específicas, otras genéricas. Falta catálogo consistente por dominio.

### S4-2 — Política de rutas inconsistente (MEDIO)
- `abrir` sin `validar_ruta_archivo`; helpers archivo sí (N6). Riesgo de seguridad/consistencia.

### S4-3 — Stdlib como builtins monolíticos (BAJO/MEDIO técnico)
- Implementación concentrada en evaluador/vm; dificulta mantenimiento y pruebas por módulo. No es bug de usuario, pero afecta evolución.

### S4-4 — Contratos de retorno/errores no documentados por módulo (MEDIO)
- Falta doc de referencia por función (args, retorno, errores, ejemplos, límites).

### S4-5 — Gaps previsibles (a confirmar con inventario detallado)
- Colecciones: falta documentación clara de mutabilidad/copia; posibles funciones comunes ausentes (ej. slice, contains en mapas, claves/valores) - requiere verificación.
- HTTP: muy mínimo (C3).
- I/O: sin streams/buffers ricos.

## 5. Slices recomendados

1. **C4.1 Inventario detallado por función**: firma, comportamiento, errores, tests, estado. (doc)
2. **C4.2 Normalización de errores de alto impacto**: HTTP no-FFI, concurrencia códigos específicos; cambios sensibles, con plan de compatibilidad.
3. **C4.3 Consistencia rutas archivo**: decidir política unificada (seguridad vs compatibilidad).
4. **C4.4 Tests/docs por módulo**: priorizar módulos más usados (texto, colecciones, archivos, json).