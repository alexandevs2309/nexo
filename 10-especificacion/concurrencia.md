# Concurrencia — Modelo actual (Fase 10 / C2.1)

> **Estado:** IMPLEMENTADO en subconjunto (Tree-Walk y VM), paridad cubierta por tests Fase 10.  
> **Alcance:** concurrencia por hilos OS + canales en memoria. **No es async/await ni scheduler verde.**

## 1. Primitivas

| Primitiva | Firma | Resultado | Errores observados |
|---|---|---|---|
| `iniciar_tarea(nombre)` | `texto -> entero` | id de tarea | función inexistente/no soportada |
| `esperar_tarea(id)` | `entero -> valor` | valor retornado por la tarea | tarea inexistente, ya esperada, tarea falló, pánico en tarea, **tarea cancelada** |
| `cancelar_tarea(id)` | `entero -> nulo` | nulo | tarea inexistente, ya esperada |
| `esperar_todas_tareas()` | `() -> nulo` | nulo | tarea falló, tarea cancelada (primer error) |
| `crear_canal()` | `() -> entero` | id de canal | - |
| `enviar(canal, valor)` | `entero, valor -> nulo` | nulo | canal inexistente, canal cerrado |
| `recibir(canal)` | `entero -> valor` | valor FIFO | canal inexistente, canal cerrado y vacío |
| `recibir(canal, timeout_ms)` | `entero, entero -> valor` | valor FIFO | canal inexistente, canal cerrado y vacío, **tiempo agotado** |
| `cerrar_canal(canal)` | `entero -> nulo` | nulo | canal inexistente |

## 2. Garantías (observadas / cubiertas por tests)

- **Aislamiento por ejecución top-level:** `instalar_contexto_ejecucion()` crea contexto fresco gestionado; ejecuciones paralelas no comparten ids/canales/tareas.
- **Propagación a tareas hijas:** tareas del mismo run heredan contexto de canales/tareas.
- **Canal FIFO:** mensajes se drenan en orden de inserción (`remove(0)`).
- **Recibir bloquea:** si buffer vacío y canal abierto, espera (`Condvar::wait`).
- **Cerrar desbloquea:** `cerrar_canal` marca cerrado y hace `notify_all`; receptores bloqueados despiertan y, si vacío, reciben error de canal cerrado y vacío.
- **Drenaje antes de error por cierre:** si hay mensajes en buffer, `recibir` los entrega aunque el canal esté cerrado.
- **Doble cierre:** idempotente (test Fase 10 lo espera).
- **Errores/pánicos de tarea:** `esperar_tarea` propaga fallo/pánico como error.

## 3. No-garantías / límites

- **No async/await:** modelo bloqueante con hilos OS.
- **No cancelación forzosa:** `cancelar_tarea` solo marca la tarea; no mata el hilo. En esta fase **no hay puntos de cancelación en bucles de usuario** (`mientras`, etc.), por lo que una tarea cancelada solo se detiene si está en `esperar_tarea`/`recibir` o llega a su retorno natural.
- **Timeout parcial:** `recibir(id, timeout_ms?)` soporta timeout opcional; `esperar_tarea` no tiene timeout. No hay `select` multiplexado.
- **Buffer ilimitado:** `enviar` no aplica backpressure/bounded capacity.
- **Orden entre productores:** no determinista cuando múltiples tareas envían concurrentemente; la suma/contenido puede verificarse, el orden no debe asumirse.
- **Multi-receptor:** varios receptores compiten por mensajes (cada mensaje se entrega a un receptor). No documentar como broadcast.
- **Estado compartido:** globals/salida/canales se comparten según implementación VM/TW. `Valor` clona superficialmente variantes con `Arc` interior (celdas/archivos/entornos de clausura/módulos); mutación concurrente sobre ese estado es avanzada y no endurecida. Usar canales como mecanismo principal de coordinación.
- **Diagnósticos:** varios errores de concurrencia se reportan hoy como `NoSoportado` con mensaje; códigos estables específicos son mejora pendiente (C2.2).
- **Escalabilidad:** cada tarea crea un hilo OS; no apto para miles de tareas livianas.
- **Fin de main sin join global implícito:** las tareas activas sobrevuelven al retorno de `main` y pueden fugar hilos si quedan bloqueadas/no esperadas; usar `esperar_todas_tareas()` de forma explícita si se requiere sincronización antes de terminar.

### 3.1 Limitación wasm32 (REC-01-WASM)

- En target `wasm32-unknown-unknown` el núcleo compila, pero las primitivas de tareas (`iniciar_tarea`, `esperar_tarea`, `esperar_todas_tareas`) retornan error tipado/controlado `NoSoportado` ("... no disponibles en backend wasm32 (sin hilos OS)"). No hay spawn de hilos OS.
- `cancelar_tarea`, canales (`crear_canal/enviar/recibir/cerrar_canal`) permanecen como estructuras en memoria; el uso combinado con tareas no está soportado en wasm32 por ausencia de hilos.
- No se mapea a Web Workers/event loop en este alcance (diferido).

## 4. Ejemplo mínimo

```bsk
funcion worker() -> entero {
  enviar(0, 42)
  retornar 0
}

funcion main() -> entero {
  sea c = crear_canal()
  sea t = iniciar_tarea("worker")
  sea v = recibir(c)
  esperar_tarea(t)
  retornar v
}
```

## 5. Recomendaciones de uso

- Usar canales para comunicar datos entre tareas; evitar mutación compartida no sincronizada.
- Cerrar canales cuando no haya más productores, para desbloquear receptores.
- Tratar ids de canal/tarea como handles opacos del runtime actual.
- No depender de orden entre productores concurrentes.