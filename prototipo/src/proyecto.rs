//! Proyecto BASILISCO: manifiesto `basilisco.toml` y scaffolding.
//!
//! Contrato canónico (unificado con `paquetes.rs`): el manifiesto puede ser
//! plano (`nombre/version/entrada`) o con tabla `[paquete]`, y opcionalmente
//! incluir `[dependencias]`. `proyecto.rs` expone la vista de proyecto
//! (nombre, versión, entrada) y valida reglas de ejecución.

use std::fs;
use std::path::{Path, PathBuf};

/// Manifiesto de un proyecto BASILISCO.
#[derive(Debug, Clone)]
pub struct Manifiesto {
    pub nombre: String,
    pub version: String,
    pub entrada: String,
}

/// Error de manifiesto.
#[derive(Debug, Clone)]
pub struct ErrorManifiesto {
    pub mensaje: String,
    pub linea: usize,
}

impl std::fmt::Display for ErrorManifiesto {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.linea > 0 {
            write!(f, "error de manifiesto [{}]: {}", self.linea, self.mensaje)
        } else {
            write!(f, "error de manifiesto: {}", self.mensaje)
        }
    }
}

/// Parsea un manifiesto `basilisco.toml` desde su contenido.
/// Acepta formato plano y formato con tabla `[paquete]`; tolera `[dependencias]`.
pub fn parsear_manifiesto(contenido: &str) -> Result<Manifiesto, ErrorManifiesto> {
    let canonico = crate::paquetes::parsear_manifiesto(contenido).map_err(|e| ErrorManifiesto {
        mensaje: e,
        linea: 0,
    })?;

    let nombre = canonico.paquete.nombre;
    let version = canonico.paquete.version;
    let entrada = canonico
        .entrada
        .unwrap_or_else(|| "src/main.bsk".to_string());

    // Validar versión semántica estricta para manifiesto de proyecto.
    if !es_version_semantica(&version) {
        return Err(ErrorManifiesto {
            mensaje: format!("versión inválida: '{}' (se espera X.Y.Z)", version),
            linea: 0,
        });
    }

    validar_entrada(&entrada)?;

    Ok(Manifiesto {
        nombre,
        version,
        entrada,
    })
}

fn validar_entrada(entrada: &str) -> Result<(), ErrorManifiesto> {
    if std::path::Path::new(entrada).is_absolute() {
        return Err(ErrorManifiesto {
            mensaje: format!("'entrada' no puede ser una ruta absoluta: '{}'", entrada),
            linea: 0,
        });
    }
    for comp in std::path::Path::new(entrada).components() {
        if comp == std::path::Component::ParentDir {
            return Err(ErrorManifiesto {
                mensaje: format!("'entrada' no puede contener '..': '{}'", entrada),
                linea: 0,
            });
        }
    }
    Ok(())
}

fn es_version_semantica(v: &str) -> bool {
    let partes: Vec<&str> = v.split('.').collect();
    if partes.len() != 3 {
        return false;
    }
    for p in &partes {
        if p.is_empty() || !p.chars().all(|c| c.is_ascii_digit()) {
            return false;
        }
    }
    true
}

/// Lee y parsea un manifiesto desde un directorio de proyecto.
pub fn cargar_manifiesto(dir: &Path) -> Result<Manifiesto, ErrorManifiesto> {
    let ruta = dir.join("basilisco.toml");
    let contenido = fs::read_to_string(&ruta).map_err(|e| ErrorManifiesto {
        mensaje: format!("no se pudo leer '{}': {e}", ruta.display()),
        linea: 0,
    })?;
    parsear_manifiesto(&contenido)
}

/// Resuelve la ruta de entrada relativa a la raíz del proyecto.
pub fn resolver_entrada(dir: &Path, manifiesto: &Manifiesto) -> Result<PathBuf, ErrorManifiesto> {
    let entrada = Path::new(&manifiesto.entrada);
    if entrada.is_absolute() {
        return Err(ErrorManifiesto {
            mensaje: format!("'entrada' no puede ser absoluta: '{}'", manifiesto.entrada),
            linea: 0,
        });
    }
    for comp in entrada.components() {
        if comp == std::path::Component::ParentDir {
            return Err(ErrorManifiesto {
                mensaje: format!("'entrada' no puede contener '..': '{}'", manifiesto.entrada),
                linea: 0,
            });
        }
    }
    Ok(dir.join(entrada))
}

/// Valida un nombre de proyecto (contrato canónico alineado con paquetes).
pub fn validar_nombre_proyecto(nombre: &str) -> Result<(), ErrorManifiesto> {
    if nombre.is_empty() || nombre.len() > 64 {
        return Err(ErrorManifiesto {
            mensaje: "el nombre del proyecto debe tener entre 1 y 64 caracteres".to_string(),
            linea: 0,
        });
    }
    if !nombre
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err(ErrorManifiesto {
            mensaje: format!(
                "nombre de proyecto inválido: '{nombre}' (solo letras, dígitos, _ y -)"
            ),
            linea: 0,
        });
    }
    if !nombre
        .chars()
        .next()
        .map(|c| c.is_ascii_alphanumeric())
        .unwrap_or(false)
    {
        return Err(ErrorManifiesto {
            mensaje: "el nombre del proyecto debe empezar con una letra o dígito".to_string(),
            linea: 0,
        });
    }
    Ok(())
}

/// Crea un proyecto nuevo en `destino/<nombre>`.
pub fn crear_proyecto(destino: &Path, nombre: &str) -> Result<PathBuf, ErrorManifiesto> {
    crear_proyecto_con_plantilla(destino, nombre, "consola")
}

pub fn crear_proyecto_con_plantilla(
    destino: &Path,
    nombre: &str,
    plantilla: &str,
) -> Result<PathBuf, ErrorManifiesto> {
    validar_nombre_proyecto(nombre)?;

    let proyecto_dir = destino.join(nombre);
    if proyecto_dir.exists() {
        return Err(ErrorManifiesto {
            mensaje: format!("el directorio '{}' ya existe", proyecto_dir.display()),
            linea: 0,
        });
    }

    // Crear directorio raíz.
    fs::create_dir_all(&proyecto_dir).map_err(|e| ErrorManifiesto {
        mensaje: format!("no se pudo crear '{}': {e}", proyecto_dir.display()),
        linea: 0,
    })?;

    // Crear subdirectorios.
    let src_dir = proyecto_dir.join("src");
    fs::create_dir_all(&src_dir).map_err(|e| ErrorManifiesto {
        mensaje: format!("no se pudo crear '{}': {e}", src_dir.display()),
        linea: 0,
    })?;

    // Archivos a crear.
    let archivos: Vec<(PathBuf, String)> = vec![
        (
            proyecto_dir.join("basilisco.toml"),
            format!(
                "nombre = \"{}\"\nversion = \"0.1.0\"\nentrada = \"src/main.bsk\"\n",
                nombre
            ),
        ),
        (
            src_dir.join("main.bsk"),
            match plantilla {
                "consola" => "mostrar \"Hola, BASILISCO!\"\n".to_string(),
                "inventario" => "usar \"lib.bsk\" { Inventario, agregar_producto }\n\nsea inv = Inventario()\nagregar_producto(inv, \"manzana\", 10)\nmostrar inv\n".to_string(),
                "tareas" => "sea id = iniciar_tarea(\"tarea\")\nmostrar esperar_tarea(id)\n".to_string(),
                _ => "mostrar \"Hola, BASILISCO!\"\n".to_string(),
            },
        ),
        (
            src_dir.join("lib.bsk"),
            match plantilla {
                "consola" => "publico funcion saludar(nombre) {\n  retornar \"Hola, \" + nombre\n}\n".to_string(),
                "inventario" => "publico funcion Inventario() {\n  retornar { \"productos\": [] }\n}\n\npublico funcion agregar_producto(inv, nombre, cantidad) {\n  // agregar producto al inventario\n}\n".to_string(),
                "tareas" => "publico funcion tarea() {\n  retornar 42\n}\n".to_string(),
                _ => "publico funcion saludar(nombre) {\n  retornar \"Hola, \" + nombre\n}\n".to_string(),
            },
        ),
        (
            proyecto_dir.join("README.md"),
            format!("# {}\n\nProyecto BASILISCO.\n", nombre),
        ),
        (proyecto_dir.join(".gitignore"), "target/\n".to_string()),
    ];

    // Escribir archivos (create_new para no sobrescribir).
    for (ruta, contenido) in &archivos {
        use std::io::Write;
        let mut f = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(ruta)
            .map_err(|e| ErrorManifiesto {
                mensaje: format!("no se pudo crear '{}': {e}", ruta.display()),
                linea: 0,
            })?;
        f.write_all(contenido.as_bytes())
            .map_err(|e| ErrorManifiesto {
                mensaje: format!("no se pudo escribir '{}': {e}", ruta.display()),
                linea: 0,
            })?;
    }

    Ok(proyecto_dir)
}
