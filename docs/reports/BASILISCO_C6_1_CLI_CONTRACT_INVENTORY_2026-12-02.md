# BASILISCO C6.1 — Inventario de contrato CLI (borrador operativo)

> **Fecha:** 2026-12-02  
> **Tipo:** inventario inicial, basado en inspección de `prototipo/src/cli.rs` y estructura de tests.  
> **Estado:** BORRADOR — validar contra `prototipo/tests/cli.rs` antes de tratar como contrato estricto.

## 1. Comandos observados (cli.rs)

| Comando/alias | Handler observado | Notas |
|---|---|---|
| `--version`, `-V`, `version` | imprime versión | éxito |
| `--help`, `-h`, `ayuda` | imprime ayuda | éxito |
| `build`, `compilar` | compila/build | |
| `repl` | REPL interactivo | |
| `run`, `ejecutar`, `r` | ejecuta | |
| `fmt`, `formatear` | formatea | |
| `check`, `analizar` | chequea/analiza | |
| `inicializar`, `init` | inicializa proyecto | |
| `probar`, `test` | pruebas | |
| `lsp` | servidor LSP | |
| `doctor` | diagnóstico de entorno | |
| `self-update`, `selfupdate` | auto-actualización | |
| `bpk` / subcomandos paquete | gestión paquetes (observado en tests/área CLI) | verificar tabla completa |

## 2. Códigos de salida observados

| Código | Significado observado | Evidencia |
|---:|---|---|
| `0` (`ExitCode::SUCCESS`) | éxito | múltiples rutas en `cli.rs` |
| `1` (`ExitCode::from(1)`) | error de ejecución/validación/comando | múltiples rutas |
| `2` (`ExitCode::from(2)`) | uso inválido/argumentos inválidos | rutas de parseo/args |

> Nota: existen rutas específicas por comando; falta tabla exhaustiva comando×caso×código.

## 3. Gaps

- No hay matriz pública comando×error×exit code.
- `doctor` y `self-update` requieren contrato documentado (prerrequisitos, salida, códigos).
- `bpk` subcomandos necesitan inventario completo.

## 4. Siguiente slice C6.1

1. Extraer matriz desde `tests/cli.rs` (casos existentes).  
2. Documentar comandos y códigos estables.  
3. Agregar tests solo para huecos reales (no duplicar).