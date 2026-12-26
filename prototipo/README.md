# BASILISCO

BASILISCO es un lenguaje de programación con sintaxis orientada al español y una toolchain escrita en Rust. El crate `basilisco` publica el intérprete, la CLI `bsk` y componentes asociados para ejecutar, validar, formatear y trabajar con proyectos BASILISCO.

> **Estado de versión:** `prototipo/Cargo.toml` declara `0.8.2` (en preparación, **aún no publicada**). La última versión publicada en crates.io y GitHub Releases es `0.8.1`. No se debe asumir que capacidades pendientes o no certificadas estén disponibles en producción.
> **Sitio oficial:** [https://basilisco.lat/](https://basilisco.lat/) · [Documentación](https://basilisco.lat/docs/intro/) · [Playground](https://basilisco.lat/playground) · [Instaladores](https://basilisco.lat/install/)

## Qué incluye

- **Lenguaje BASILISCO:** sintaxis en español, módulos/importaciones, manifiestos de proyecto, stdlib y ejecución por intérprete/VM según capacidades del proyecto.
- **CLI `bsk`** (alias `basilisco`): creación de proyectos, ejecución, chequeo, formateo, documentación básica, diagnóstico, gestión de dependencias y flujos de registry.
- **Gestión de paquetes:** manifiesto `basilisco.toml`, lockfile, resolución/instalación local, artefactos BPK, verificación de hash/firma según el flujo soportado.
- **Registry:** soporte local/remoto verificable en entornos controlados; no se afirma operación de servicio público productivo por defecto.
- **Tooling del repositorio:** LSP/DAP/REPL/formatter/extensión VS Code existen en el monorepo; su estado y certificación se documentan en los reportes del repositorio.

## Para quién es este crate

1. **Usuarios del lenguaje BASILISCO:** pueden usar la CLI `bsk` para crear y ejecutar proyectos `.bsk`.
2. **Desarrolladores Rust:** pueden integrar componentes del crate `basilisco` mediante Cargo (API pública en evolución `0.x`).
3. **Distribución para usuarios finales:** la meta del proyecto es que usuarios finales no necesiten Rust/Cargo; la certificación de distribución inicial documentada es Linux x86_64. Otras plataformas quedan pendientes de certificación.

## Instalación

### Binario Linux x86_64 (sin Cargo, verificado)

Descarga desde [GitHub Release v0.8.1](https://github.com/alexandevs2309/nexo/releases/tag/v0.8.1) (última release publicada):

```sh
sha256sum -c basilisco-0.8.1-linux-x86_64.tar.gz.sha256
tar -xzf basilisco-0.8.1-linux-x86_64.tar.gz
cd basilisco-0.8.1-linux-x86_64
./install.sh            # o ./install.sh ~/.local
```

> Verificado por smoke test en Linux x86_64 (build desde tag v0.8.0, PATH limpio, `bsk --version` y ejecución de `hola.bsk`). macOS/Windows: sin binario certificado/publicado en esta release.

También disponible con el instalador oficial: `curl -fsSL https://basilisco.lat/get-basilisco.sh | bash`.

### Desde crates.io (requiere Rust)

```sh
cargo install basilisco --version 0.8.1
```

### Desde el repositorio (requiere Rust)

```sh
git clone https://github.com/alexandevs2309/nexo.git
cd nexo/prototipo
cargo install --path .
```

Verificar:

```sh
basilisco --version
bsk --version
bsk --help
```

## Requisitos

- **Para compilar/instalar el crate desde fuente:** Rust >= 1.94 (declarado en `rust-version`; piso observado por dependencias como sqlx 0.9.x) y dependencias del sistema requeridas por las crates nativas usadas por el proyecto.
- **Para usuarios finales de distribución binaria:** no se requiere Rust/Cargo en el flujo de usuario final; actualmente la certificación inicial documentada es Linux x86_64.
- **Para pruebas E2E de registry aisladas:** Docker/PostgreSQL pueden ser necesarios; esas pruebas están marcadas `#[ignore]` y no se ejecutan en `cargo test` por defecto.

## Uso rápido de la CLI

Crear un proyecto:

```sh
bsk init mi-proyecto
# o
bsk new proyecto mi-app
```

Ejecutar:

```sh
bsk run hola.bsk
bsk run
```

Validar y formatear:

```sh
bsk check src/main.bsk
bsk fmt src/main.bsk
```

Diagnóstico y documentación básica:

```sh
bsk doctor
bsk doc
```

Dependencias:

```sh
bsk add <dep> <version>
bsk remove <dep>
bsk install
bsk update
```

Registry (requiere configuración de registry y credenciales según el entorno):

```sh
bsk registry add <alias> <registry-id> <url>
bsk login --registry=<alias> --user=<usuario> --password=<clave>
bsk whoami --registry=<alias>
bsk search <query> --registry=<alias>
bsk info <paquete> --registry=<alias>
bsk publish --registry=<alias>
bsk logout --registry=<alias>
```

Self-update:

```sh
bsk self-update
```

El mecanismo de self-update verifica manifiesto/artefacto según configuración (firma Ed25519, SHA-256, anti-downgrade semver). No contacta servidores públicos por defecto; requiere configuración explícita (`BSK_UPDATE_MANIFEST`, `BSK_UPDATE_PUBLIC_KEY`/`_FILE`, y `BSK_SELF_UPDATE_DEST` para aplicar). La aplicación de actualización es best-effort con respaldo `.bak`; no se declara rollback garantizado ante interrupción externa/corte de energía.

## Ejemplo BASILISCO

```basilisco
funcion doble(n) {
  retornar n * 2
}

sea total = doble(21)
mostrar total
```

Guarda el archivo como `hola.bsk` y ejecútalo con:

```sh
bsk run hola.bsk
```

Consulta el [tutorial](tutorial/01-primer-programa.md) y los [ejemplos](examples/) incluidos en el crate.

## Manifiestos y paquetes

- `basilisco.toml`: manifiesto de proyecto/dependencias.
- `basilisco.lock`: lockfile para instalaciones reproducibles cuando aplica.
- BPK: formato de artefacto de paquete con verificación de integridad/firma en los flujos soportados.

La capacidad de registry remoto está verificada en entornos aislados de prueba; no se debe interpretar como disponibilidad de un registry público productivo administrado por el proyecto.

## Estado de plataformas

| Plataforma | Estado |
|---|---|
| Linux x86_64 | Certificación inicial documentada (distribución/instalación limpia sin Rust/Cargo en evidencia de Fase 15) |
| Windows x86_64 | Pendiente de certificación |
| macOS Intel (x86_64) | Pendiente de certificación |
| macOS Apple Silicon (ARM64) | Pendiente de certificación |
| Linux ARM64 | Pendiente de certificación |

La compilación automatizada en CI no equivale a certificación funcional.

## Limitaciones conocidas

- **API Rust del crate no garantizada (Política A, CLI-first):** el contrato público soportado es la CLI/comportamiento/formatos documentados. La API Rust (`pub mod`, `pub use`, tipos públicos) puede cambiar en cualquier release 0.x sin garantía de compatibilidad para consumidores externos.
- Registry remoto verificado en entorno aislado; no servicio público productivo declarado.
- Self-update requiere configuración explícita y pruebas E2E adicionales están pendientes.
- Algunas pruebas de integración requieren infraestructura externa (p. ej. PostgreSQL/Docker) y están marcadas `#[ignore]`.
- No se declaran certificaciones de plataforma no verificadas.

## Licencia y repositorio

- Licencia: [Apache-2.0](LICENSE)
- Repositorio: <https://github.com/alexandevs2309/nexo>
- Documentación API Rust: <https://docs.rs/basilisco> (cuando la versión esté publicada)
