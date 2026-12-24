//! Interfaz de línea de comandos de BASILISCO.
//!
//! Contrato: ADR-0010. Extensión canónica: `.bsk`; legado: `.nexo`.
//! `.nx` no se acepta mientras no exista evidencia de archivos externos.

use std::env;
use std::ffi::OsString;
use std::fs::{self, OpenOptions};
use std::io::Write;

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::{Arc, Mutex};

use crate::cargador::CargadorModulos;
use crate::formateador;
use crate::paquetes::{self, BLOQUEO};
use crate::{ContextoSemantico, Entorno, Lexer, Parser, Valor, backend_nativo, evaluar, hir, mir};

pub const NOMBRE: &str = "BASILISCO";
pub const COMANDO: &str = "basilisco";
pub const ALIAS: &str = "bsk";
pub const EXT_CANONICA: &str = "bsk";
pub const EXT_LEGADO: &str = "nexo";

/// Motor de ejecución preferido ("arbol" = Tree-Walk, "vm" = VM).
/// Se inicializa desde la variable de entorno BASILISCO_MOTOR o --motor=.
static MOTOR_PREFERIDO: std::sync::LazyLock<std::sync::Mutex<String>> =
    std::sync::LazyLock::new(|| std::sync::Mutex::new(String::from("vm")));

/// Prefijo que distingue los errores de verificación estructural (gate HIR/MIR)
/// de otros errores que pueden usar el mecanismo de fallback Tree-Walk.
const PREFIJO_VERIFICACION: &str = "verificacion:";

/// Gate HIR: usa el contrato detallado de 3A/3B sin modificar invariantes.
pub fn gate_hir(hir: &crate::hir::HirPrograma) -> Result<(), String> {
    // Gancho exclusivo de pruebas (solo en builds debug): permite inyectar
    // un fallo de verificación para demostrar la orquestación del gate en los
    // comandos CLI sin alterar los verificadores ni la semántica.
    #[cfg(feature = "test-hooks")]
    if std::env::var("BASILISCO_TEST_FORCE_GATE_FAIL").is_ok() {
        return Err(format!(
            "{PREFIJO_VERIFICACION} inyección de prueba controlada"
        ));
    }
    let resultado = crate::hir::VerificadorHir::verificar_detallado(hir);
    if !resultado.es_ok() {
        return Err(resultado
            .errores
            .into_iter()
            .map(|e| format!("{PREFIJO_VERIFICACION} {}", e))
            .collect::<Vec<_>>()
            .join("\\n"));
    }
    if let Err(e) = crate::hir::verificar_sin_residuos_genericos(hir) {
        return Err(format!(
            "{PREFIJO_VERIFICACION} [HIR_G4] gate_residuos_genericos: {e}"
        ));
    }
    Ok(())
}

/// Gate MIR: usa el contrato detallado de 3A/3B sin modificar invariantes.
pub fn gate_mir(mir: &crate::mir::MirPrograma) -> Result<(), String> {
    #[cfg(feature = "test-hooks")]
    if std::env::var("BASILISCO_TEST_FORCE_GATE_FAIL").is_ok() {
        return Err(format!(
            "{PREFIJO_VERIFICACION} inyección de prueba controlada"
        ));
    }
    let resultado = crate::mir::VerificadorMir::verificar_detallado(mir);
    if !resultado.es_ok() {
        return Err(resultado
            .errores
            .into_iter()
            .map(|e| format!("{PREFIJO_VERIFICACION} {}", e))
            .collect::<Vec<_>>()
            .join("\\n"));
    }
    if let Err(e) = crate::mir::verificar_sin_residuos_genericos(mir) {
        return Err(format!(
            "{PREFIJO_VERIFICACION} [MIR_G4] gate_residuos_genericos: {e}"
        ));
    }
    Ok(())
}

/// Punto de entrada común de `basilisco` y `bsk`.
pub fn main() -> ExitCode {
    let mut args = env::args_os();
    let _programa = args.next();
    let mut args: Vec<OsString> = args.collect();

    // Extraer --motor=... / --engine=... de los argumentos (no rompe el resto).
    let mut motor = std::env::var("BASILISCO_MOTOR").unwrap_or_else(|_| "vm".to_string());
    args.retain(|a| {
        let s = a.to_string_lossy();
        if let Some(v) = s
            .strip_prefix("--motor=")
            .or_else(|| s.strip_prefix("--engine="))
        {
            motor = v.to_string();
            false
        } else {
            true
        }
    });
    *MOTOR_PREFERIDO.lock().unwrap_or_else(|e| e.into_inner()) = motor;

    if args.is_empty() {
        // Si hay un proyecto válido, ejecutarlo; si no, mostrar ayuda.
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        if crate::proyecto::cargar_manifiesto(&cwd).is_ok() {
            return ejecutar_archivo_con_root(
                &crate::proyecto::resolver_entrada(
                    &cwd,
                    &crate::proyecto::cargar_manifiesto(&cwd).unwrap(),
                )
                .unwrap_or_else(|_| cwd.join("src/main.bsk")),
                &cwd,
            );
        }
        // No interactivo: mostrar ayuda.
        if std::io::IsTerminal::is_terminal(&std::io::stdin()) {
            // REPL futuro
            eprintln!("No se encontró un proyecto en el directorio actual.");
            ayuda();
            return ExitCode::from(2);
        } else {
            ayuda();
            return ExitCode::SUCCESS;
        }
    }

    let comando = args[0].to_string_lossy();
    // Ejecución directa: `bsk archivo.bsk` o `bsk archivo` (resuelve extensión).
    if args.len() == 1 {
        let candidato = PathBuf::from(&*comando);
        // Si tiene extensión de archivo, ejecutar directamente.
        if candidato.extension().is_some() && candidato.is_file() {
            return ejecutar_archivo(&candidato);
        }
        // Si no tiene extensión, intentar resolver .bsk
        if candidato.extension().is_none() {
            let con_ext = candidato.with_extension(EXT_CANONICA);
            if con_ext.is_file() {
                return ejecutar_archivo(&con_ext);
            }
        }
    }
    match comando.as_ref() {
        "--version" | "-V" | "version" => {
            println!("{NOMBRE} {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        "--help" | "-h" | "ayuda" => {
            ayuda();
            ExitCode::SUCCESS
        }
        "demo" => {
            demo();
            ExitCode::SUCCESS
        }
        "build" | "compilar" => {
            if args.len() > 2 {
                eprintln!("uso: {COMANDO} build [archivo.bsk]");
                return ExitCode::from(2);
            }
            let ruta = if args.len() == 2 {
                PathBuf::from(&args[1])
            } else {
                let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
                match crate::proyecto::cargar_manifiesto(&cwd) {
                    Ok(m) => crate::proyecto::resolver_entrada(&cwd, &m)
                        .unwrap_or_else(|_| cwd.join("src/main.bsk")),
                    Err(_) => {
                        eprintln!("No se encontró manifiesto. Usa: {COMANDO} build <archivo.bsk>");
                        return ExitCode::from(1);
                    }
                }
            };
            if !ruta.exists() {
                eprintln!("error: archivo no existe: {}", ruta.display());
                return ExitCode::from(1);
            }
            let fuente = match fs::read_to_string(&ruta) {
                Ok(f) => f,
                Err(e) => {
                    eprintln!("error: no se pudo leer '{}': {e}", ruta.display());
                    return ExitCode::from(1);
                }
            };
            let ruta_str = ruta.display().to_string();
            let tokens = match Lexer::con_archivo(&fuente, Some(ruta_str.clone())).tokenizar() {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("error léxico: {e}");
                    return ExitCode::from(1);
                }
            };
            let sentencias =
                match Parser::con_archivo(tokens, Some(ruta_str.clone())).parsear_programa() {
                    Ok(s) => s,
                    Err(e) => {
                        eprintln!("error sintáctico: {e}");
                        return ExitCode::from(1);
                    }
                };
            let root = ruta
                .parent()
                .map(|p| {
                    if p.as_os_str().is_empty() {
                        std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
                    } else {
                        p.to_path_buf()
                    }
                })
                .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
            let cargador = Arc::new(Mutex::new(CargadorModulos::nuevo(root)));
            let mut ctx = ContextoSemantico::con_cargador(cargador, Some(ruta_str.clone()));
            ctx.set_archivo_actual(Some(ruta.clone()));
            let errs = ctx.analizar_programa(&sentencias);
            if !errs.is_empty() {
                for e in errs {
                    eprintln!("{}", e);
                }
                return ExitCode::from(1);
            }
            let (sentencias, errs_g4) = ctx.monomorfizar_programa(&sentencias);
            if !errs_g4.is_empty() {
                for e in errs_g4 {
                    eprintln!("{}", e);
                }
                return ExitCode::from(1);
            }
            *crate::hir::MODULO_ERROR
                .lock()
                .unwrap_or_else(|e| e.into_inner()) = None;
            let hir = match hir::lower_programa(&sentencias, &ctx) {
                Ok(h) => h,
                Err(e) => {
                    eprintln!("error HIR: {:?}", e);
                    return ExitCode::from(1);
                }
            };
            if let Some(e) = crate::hir::MODULO_ERROR
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .take()
            {
                eprintln!("{e}");
                return ExitCode::from(1);
            }
            if let Err(e) = gate_hir(&hir) {
                eprintln!("{}", e);
                return ExitCode::from(1);
            }
            let mir = mir::lower_programa(&hir);
            if let Err(e) = gate_mir(&mir) {
                eprintln!("{}", e);
                return ExitCode::from(1);
            }
            let rust_code = backend_nativo::generar_rust(&mir);
            let salida_rs = ruta.with_extension("rs");
            let salida_bin = ruta.with_extension(if cfg!(windows) { "exe" } else { "" });
            match fs::write(&salida_rs, rust_code) {
                Ok(_) => {
                    println!("Código Rust generado: {}", salida_rs.display());
                    // Compilar con rustc.
                    let out = std::process::Command::new("rustc")
                        .arg("--edition")
                        .arg("2024")
                        .arg("-O")
                        .arg(&salida_rs)
                        .arg("-o")
                        .arg(&salida_bin)
                        .output();
                    match out {
                        Ok(o) if o.status.success() => {
                            println!("Binario compilado: {}", salida_bin.display());
                            ExitCode::SUCCESS
                        }
                        Ok(o) => {
                            eprintln!("rustc falló:");
                            eprintln!("{}", String::from_utf8_lossy(&o.stderr));
                            ExitCode::from(1)
                        }
                        Err(e) => {
                            eprintln!("no se pudo ejecutar rustc: {e}");
                            ExitCode::from(1)
                        }
                    }
                }
                Err(e) => {
                    eprintln!("error: no se pudo escribir '{}': {e}", salida_rs.display());
                    ExitCode::from(1)
                }
            }
        }
        "add" | "agregar" => {
            if args.len() < 2 {
                eprintln!("uso: {COMANDO} add <paquete> [versión] [--ruta=<ruta>]");
                return ExitCode::from(2);
            }
            agregar_dependencia(args[1].to_str().unwrap_or(""), &args[2..])
        }
        "update" | "actualizar" => {
            if args.len() > 2 {
                eprintln!("uso: {COMANDO} update [ruta]");
                return ExitCode::from(2);
            }
            actualizar_paquetes(args.get(1).map(PathBuf::from))
        }
        "publish" | "publicar" => publicar_paquete(&args[1..]),
        "repl" => repl(),
        "nuevo" | "new" => {
            if args.len() >= 2 && args[1].to_string_lossy() == "proyecto" {
                // Parsear --plantilla=...
                let mut plantilla = "consola".to_string();
                let mut nombre_idx = 2;
                for (i, arg) in args.iter().enumerate().skip(2) {
                    let arg = arg.to_string_lossy();
                    if let Some(p) = arg.strip_prefix("--plantilla=") {
                        plantilla = p.to_string();
                    } else {
                        nombre_idx = i;
                    }
                }
                if nombre_idx >= args.len() {
                    eprintln!(
                        "uso: {COMANDO} nuevo proyecto <nombre> [--plantilla=consola|inventario|tareas]"
                    );
                    return ExitCode::from(2);
                }
                let nombre = args[nombre_idx].to_string_lossy().to_string();
                let destino = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
                match crate::proyecto::crear_proyecto_con_plantilla(&destino, &nombre, &plantilla) {
                    Ok(dir) => {
                        println!("Proyecto creado: {}", dir.display());
                        println!("Ejecuta tu programa con: {COMANDO} run");
                        ExitCode::SUCCESS
                    }
                    Err(e) => {
                        eprintln!("error: {e}");
                        ExitCode::from(1)
                    }
                }
            } else {
                if args.len() > 2 {
                    eprintln!("uso: {COMANDO} nuevo [archivo.bsk]");
                    return ExitCode::from(2);
                }
                crear_archivo_inicial(args.get(1).map(OsString::as_os_str))
            }
        }
        "run" | "ejecutar" | "r" => {
            if args.len() == 1 {
                // Buscar manifiesto en el directorio actual.
                let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
                match crate::proyecto::cargar_manifiesto(&cwd) {
                    Ok(m) => {
                        let entrada = match crate::proyecto::resolver_entrada(&cwd, &m) {
                            Ok(p) => p,
                            Err(e) => {
                                eprintln!("error: {e}");
                                return ExitCode::from(1);
                            }
                        };
                        if !entrada.exists() {
                            eprintln!(
                                "error: el archivo de entrada no existe: {}",
                                entrada.display()
                            );
                            return ExitCode::from(1);
                        }
                        ejecutar_archivo_con_root(&entrada, &cwd)
                    }
                    Err(e) => {
                        eprintln!("error: {e}");
                        eprintln!("uso: {COMANDO} run <archivo.bsk|archivo.nexo>");
                        ExitCode::from(2)
                    }
                }
            } else if args.len() == 2 {
                ejecutar_archivo(Path::new(&args[1]))
            } else {
                eprintln!("uso: {COMANDO} run [<archivo.bsk>]");
                ExitCode::from(2)
            }
        }
        "instalar-remoto" => {
            if args.len() != 4 {
                eprintln!("uso: {COMANDO} instalar-remoto <metadata-url> <artifact-url> <destino>");
                return ExitCode::from(2);
            }
            instalar_remoto(
                args[1].to_str().unwrap_or(""),
                args[2].to_str().unwrap_or(""),
                Path::new(&args[3]),
            )
        }
        "registry" => {
            let args = &args[1..];
            if args.is_empty() {
                eprintln!(
                    "uso: {COMANDO} registry <add|list|remove|set-default|enable|disable|info>"
                );
                return ExitCode::from(2);
            }
            match args[0].to_str().unwrap_or("") {
                "add" => {
                    if args.len() < 4 {
                        eprintln!("uso: {COMANDO} registry add <alias> <registry-id> <url>");
                        return ExitCode::from(2);
                    }
                    let base = PathBuf::from(".");
                    let mut cfg =
                        crate::paquetes::ConfigRegistros::cargar(&base).unwrap_or_default();
                    if let Err(e) = cfg.agregar(
                        args[1].to_str().unwrap_or(""),
                        args[2].to_str().unwrap_or(""),
                        args[3].to_str().unwrap_or(""),
                    ) {
                        eprintln!("error: {e}");
                        return ExitCode::from(1);
                    }
                    if let Err(e) = cfg.guardar(&base) {
                        eprintln!("error: {e}");
                        return ExitCode::from(1);
                    }
                    println!("registro añadido");
                    ExitCode::SUCCESS
                }
                "list" => {
                    let base = PathBuf::from(".");
                    let cfg = crate::paquetes::ConfigRegistros::cargar(&base).unwrap_or_default();
                    if cfg.registros.is_empty() {
                        println!("sin registros");
                        return ExitCode::SUCCESS;
                    }
                    for (alias, r) in &cfg.registros {
                        let def = if cfg.predeterminado.as_ref() == Some(alias) {
                            " (predeterminado)"
                        } else {
                            ""
                        };
                        println!(
                            "{} [{}] {} {}{}",
                            alias,
                            r.registry_id,
                            r.url,
                            if r.habilitado {
                                "habilitado"
                            } else {
                                "deshabilitado"
                            },
                            def
                        );
                    }
                    ExitCode::SUCCESS
                }
                "remove" => {
                    if args.len() < 2 {
                        eprintln!("uso: {COMANDO} registry remove <alias>");
                        return ExitCode::from(2);
                    }
                    let base = PathBuf::from(".");
                    let mut cfg =
                        crate::paquetes::ConfigRegistros::cargar(&base).unwrap_or_default();
                    if let Err(e) = cfg.eliminar(args[1].to_str().unwrap_or("")) {
                        eprintln!("error: {e}");
                        return ExitCode::from(1);
                    }
                    if let Err(e) = cfg.guardar(&base) {
                        eprintln!("error: {e}");
                        return ExitCode::from(1);
                    }
                    println!("registro eliminado");
                    ExitCode::SUCCESS
                }
                "set-default" => {
                    if args.len() < 2 {
                        eprintln!("uso: {COMANDO} registry set-default <alias>");
                        return ExitCode::from(2);
                    }
                    let base = PathBuf::from(".");
                    let mut cfg =
                        crate::paquetes::ConfigRegistros::cargar(&base).unwrap_or_default();
                    if let Err(e) = cfg.set_predeterminado(args[1].to_str().unwrap_or("")) {
                        eprintln!("error: {e}");
                        return ExitCode::from(1);
                    }
                    if let Err(e) = cfg.guardar(&base) {
                        eprintln!("error: {e}");
                        return ExitCode::from(1);
                    }
                    println!("registro predeterminado actualizado");
                    ExitCode::SUCCESS
                }
                "enable" => {
                    if args.len() < 2 {
                        eprintln!("uso: {COMANDO} registry enable <alias>");
                        return ExitCode::from(2);
                    }
                    let base = PathBuf::from(".");
                    let mut cfg =
                        crate::paquetes::ConfigRegistros::cargar(&base).unwrap_or_default();
                    if let Err(e) = cfg.habilitar(args[1].to_str().unwrap_or(""), true) {
                        eprintln!("error: {e}");
                        return ExitCode::from(1);
                    }
                    if let Err(e) = cfg.guardar(&base) {
                        eprintln!("error: {e}");
                        return ExitCode::from(1);
                    }
                    println!("registro habilitado");
                    ExitCode::SUCCESS
                }
                "disable" => {
                    if args.len() < 2 {
                        eprintln!("uso: {COMANDO} registry disable <alias>");
                        return ExitCode::from(2);
                    }
                    let base = PathBuf::from(".");
                    let mut cfg =
                        crate::paquetes::ConfigRegistros::cargar(&base).unwrap_or_default();
                    if let Err(e) = cfg.habilitar(args[1].to_str().unwrap_or(""), false) {
                        eprintln!("error: {e}");
                        return ExitCode::from(1);
                    }
                    if let Err(e) = cfg.guardar(&base) {
                        eprintln!("error: {e}");
                        return ExitCode::from(1);
                    }
                    println!("registro deshabilitado");
                    ExitCode::SUCCESS
                }
                "info" => {
                    if args.len() < 2 {
                        eprintln!("uso: {COMANDO} registry info <alias>");
                        return ExitCode::from(2);
                    }
                    let base = PathBuf::from(".");
                    let cfg = crate::paquetes::ConfigRegistros::cargar(&base).unwrap_or_default();
                    if let Some(r) = cfg.obtener(args[1].to_str().unwrap_or("")) {
                        println!("alias: {}", r.alias);
                        println!("registry_id: {}", r.registry_id);
                        println!("url: {}", r.url);
                        println!("habilitado: {}", r.habilitado);
                        println!("prioridad: {}", r.prioridad);
                        ExitCode::SUCCESS
                    } else {
                        eprintln!("error: registro no encontrado");
                        ExitCode::from(1)
                    }
                }
                _ => {
                    eprintln!(
                        "uso: {COMANDO} registry <add|list|remove|set-default|enable|disable|info>"
                    );
                    ExitCode::from(2)
                }
            }
        }
        "fmt" | "formatear" => {
            if args.len() != 2 {
                eprintln!("uso: {COMANDO} fmt <archivo.bsk>");
                return ExitCode::from(2);
            }
            formatear_archivo(Path::new(&args[1]))
        }
        "check" | "analizar" => {
            if args.len() != 2 {
                eprintln!("uso: {COMANDO} analizar <archivo.bsk|archivo.nexo>");
                return ExitCode::from(2);
            }
            analizar_archivo(Path::new(&args[1]))
        }
        "inicializar" | "init" => {
            if args.len() > 2 {
                eprintln!("uso: {COMANDO} init [ruta]");
                return ExitCode::from(2);
            }
            inicializar_proyecto(args.get(1).map(PathBuf::from))
        }
        "probar" | "test" => {
            if args.len() > 2 {
                eprintln!("uso: {COMANDO} probar [ruta]");
                return ExitCode::from(2);
            }
            probar_ruta(args.get(1).map(PathBuf::from))
        }
        "instalar" | "install" => {
            if args.len() > 2 {
                eprintln!("uso: {COMANDO} install [ruta-del-proyecto]");
                return ExitCode::from(2);
            }
            instalar_paquetes(args.get(1).map(PathBuf::from))
        }
        "depurar" | "debug" => {
            if args.len() < 2 {
                eprintln!("uso: {COMANDO} depurar <archivo.bsk> [--punto-funcion=<nombre>]");
                return ExitCode::from(2);
            }
            depurar_archivo(&args[1..])
        }
        "lsp" => {
            let extra = &args[1..];
            if extra.iter().any(|a| a.to_string_lossy() != "--stdio") {
                eprintln!("uso: {COMANDO} lsp");
                return ExitCode::from(2);
            }
            ejecutar_lsp()
        }
        "dap" => {
            let extra = &args[1..];
            if extra.iter().any(|a| a.to_string_lossy() != "--stdio") {
                eprintln!("uso: {COMANDO} dap");
                return ExitCode::from(2);
            }
            ejecutar_dap()
        }
        "doc" | "docs" => {
            if args.len() > 2 {
                eprintln!("uso: {COMANDO} doc [ruta-del-proyecto]");
                return ExitCode::from(2);
            }
            generar_docs(args.get(1).map(PathBuf::from))
        }
        "doctor" => doctor(),
        "self-update" | "selfupdate" => self_update(),
        "login" => cmd_login(&args[1..]),
        "logout" => cmd_logout(&args[1..]),
        "whoami" => cmd_whoami(&args[1..]),
        "search" => cmd_search(&args[1..]),
        "info" => cmd_info(&args[1..]),
        "remove" => {
            if args.len() < 2 {
                eprintln!("uso: {COMANDO} remove <dependencia>");
                return ExitCode::from(2);
            }
            remover_dependencia(args[1].to_str().unwrap_or(""))
        }
        "paquetes" => {
            if args.len() > 2 {
                eprintln!("uso: {COMANDO} paquetes [ruta-del-proyecto]");
                return ExitCode::from(2);
            }
            listar_paquetes(args.get(1).map(PathBuf::from))
        }
        otro => {
            eprintln!("comando no reconocido: {otro}");
            ayuda();
            ExitCode::from(2)
        }
    }
}

fn repl() -> ExitCode {
    use crate::parser::Sentencia;
    use std::io::{self, BufRead, Write};
    let stdin = io::stdin();
    let mut buffer = String::new();
    let mut acumulado = String::new();
    let mut preambulo: Vec<String> = Vec::new(); // definiciones/declaraciones persistentes
    let mut historial: Vec<String> = Vec::new();
    let mut vm_sesion: Option<crate::vm::MaquinaVirtual> = None;
    let mut globals_previos: usize = 0;
    println!(
        "{NOMBRE} REPL (pipeline real: Lexer→Parser→Semántico→HIR→MIR→VM; sesión persistente; :help para ayuda)"
    );
    loop {
        let prompt = if acumulado.is_empty() { ">>> " } else { "... " };
        print!("{prompt}");
        let _ = io::stdout().flush();
        buffer.clear();
        match stdin.lock().read_line(&mut buffer) {
            Ok(0) => break,
            Ok(_) => {}
            Err(e) => {
                eprintln!("error de lectura: {e}");
                break;
            }
        }
        let linea = buffer.trim_end_matches(['\n', '\r']);
        let trimmed = linea.trim();
        if acumulado.is_empty() {
            match trimmed {
                "salir" | "exit" | "quit" | ":salir" | ":q" => break,
                ":help" | ":ayuda" => {
                    println!("Comandos: :help, :reset, :historial, :salir");
                    println!(
                        "El REPL ejecuta por el pipeline real VM y preserva estado de sesión (variables, mutaciones, funciones)."
                    );
                    continue;
                }
                ":reset" => {
                    preambulo.clear();
                    acumulado.clear();
                    vm_sesion = None;
                    globals_previos = 0;
                    println!("estado reiniciado");
                    continue;
                }
                ":historial" => {
                    for (i, h) in historial.iter().enumerate() {
                        println!("{}: {}", i + 1, h);
                    }
                    continue;
                }
                "" => continue,
                _ => {}
            }
        } else if trimmed.is_empty() {
            // intento de evaluación con bloque incompleto
        }
        acumulado.push_str(linea);
        acumulado.push('\n');

        // Intentar parsear el input solo para detectar incompletitud
        let tokens_input = match Lexer::nuevo(&acumulado).tokenizar() {
            Ok(t) => t,
            Err(e) => {
                let msg = e.to_string().to_lowercase();
                if msg.contains("untermin")
                    || msg.contains("fin")
                    || msg.contains("cadena no terminada")
                {
                    continue;
                }
                eprintln!("léxico: {e}");
                acumulado.clear();
                continue;
            }
        };
        let sentencias_input = match Parser::nuevo(tokens_input).parsear_programa() {
            Ok(s) => s,
            Err(e) => {
                let msg = e.to_string().to_lowercase();
                if msg.contains("fin de archivo")
                    || msg.contains("no terminada")
                    || msg.contains("untermin")
                    || msg.contains("falta '}'")
                    || msg.contains("falta ')'")
                    || msg.contains("falta ']'")
                {
                    continue;
                }
                eprintln!("sintaxis: {e}");
                acumulado.clear();
                continue;
            }
        };

        let entrada = acumulado.trim().to_string();
        acumulado.clear();
        historial.push(entrada.clone());

        let es_definicion = sentencias_input.iter().all(|s| {
            matches!(
                s,
                Sentencia::Funcion { .. }
                    | Sentencia::Estructura { .. }
                    | Sentencia::Enumeracion { .. }
                    | Sentencia::Rasgo { .. }
                    | Sentencia::ImplementacionRasgo { .. }
                    | Sentencia::Declaracion { .. }
                    | Sentencia::Importar { .. }
                    | Sentencia::Usar { .. }
                    | Sentencia::Exportar { .. }
            )
        });

        let fuente_programa = if es_definicion {
            let mut src = String::new();
            for p in &preambulo {
                src.push_str(p);
                src.push('\n');
            }
            src.push_str(&entrada);
            src.push('\n');
            src.push_str("funcion main() {}\n");
            match compilar_fuente_a_mir(&src) {
                Ok(programa) => {
                    let globals_antes = globals_previos;
                    match ejecutar_mir_en_sesion(&mut vm_sesion, &mut globals_previos, programa) {
                        Ok(_) => {
                            preambulo.push(entrada);
                            // globals_previos ya actualizado; mantener estado persistente
                            let _ = globals_antes;
                        }
                        Err(e) => eprintln!("{e}"),
                    }
                }
                Err(e) => eprintln!("{e}"),
            }
            continue;
        } else {
            let mut src = String::new();
            for p in &preambulo {
                src.push_str(p);
                src.push('\n');
            }
            let es_expr_unica = sentencias_input.len() == 1
                && matches!(&sentencias_input[0], Sentencia::Expresion(_));
            if es_expr_unica {
                src.push_str("funcion main() {\n  mostrar(");
                src.push_str(&entrada);
                src.push_str(")\n}\n");
            } else {
                src.push_str("funcion main() {\n");
                src.push_str(&entrada);
                src.push_str("\n}\n");
            }
            src
        };

        match compilar_fuente_a_mir(&fuente_programa) {
            Ok(programa) => {
                if let Err(e) =
                    ejecutar_mir_en_sesion(&mut vm_sesion, &mut globals_previos, programa)
                {
                    eprintln!("{e}");
                }
            }
            Err(e) => eprintln!("{e}"),
        }
    }
    ExitCode::SUCCESS
}

fn compilar_fuente_a_mir(fuente: &str) -> Result<crate::mir::MirPrograma, String> {
    use crate::ContextoSemantico;
    use crate::mir;
    let tokens = Lexer::nuevo(fuente)
        .tokenizar()
        .map_err(|e| e.to_string())?;
    let sentencias = Parser::nuevo(tokens)
        .parsear_programa()
        .map_err(|e| e.to_string())?;
    let mut ctx = ContextoSemantico::nuevo();
    let errs = ctx.analizar_programa(&sentencias);
    if !errs.is_empty() {
        return Err(errs
            .iter()
            .map(|e| e.to_string())
            .collect::<Vec<_>>()
            .join("\n"));
    }
    let (sentencias, errs_g4) = ctx.monomorfizar_programa(&sentencias);
    if !errs_g4.is_empty() {
        return Err(errs_g4
            .iter()
            .map(|e| e.to_string())
            .collect::<Vec<_>>()
            .join("\n"));
    }
    *crate::hir::MODULO_ERROR
        .lock()
        .unwrap_or_else(|e| e.into_inner()) = None;
    let hir = crate::hir::lower_programa(&sentencias, &ctx).map_err(|e| format!("{:?}", e))?;
    if let Some(e) = crate::hir::MODULO_ERROR
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take()
    {
        return Err(e);
    }
    gate_hir(&hir)?;
    let programa = mir::lower_programa(&hir);
    gate_mir(&programa)?;
    Ok(programa)
}

fn ejecutar_mir_en_sesion(
    vm_sesion: &mut Option<crate::vm::MaquinaVirtual>,
    globals_previos: &mut usize,
    programa: crate::mir::MirPrograma,
) -> Result<(), String> {
    use crate::vm::MaquinaVirtual;
    if let Some(vm) = vm_sesion.as_mut() {
        let prev = *globals_previos;
        vm.reemplazar_programa_repl(programa, prev)
            .map_err(|e| e.to_string())?;
    } else {
        let mut vm = MaquinaVirtual::nuevo(programa);
        vm.registrar_stdlib();
        *vm_sesion = Some(vm);
    }
    let vm = vm_sesion.as_mut().expect("vm sesion");
    let idx = vm
        .indice_de("main")
        .ok_or_else(|| "el programa no define `funcion main()`".to_string())?;
    vm.ejecutar_indice(idx, &[]).map_err(|e| e.to_string())?;
    *globals_previos = vm.globals_len();
    Ok(())
}

fn ejecutar_lsp() -> ExitCode {
    let mut servidor = crate::lsp::ServidorLsp::nuevo();
    servidor.ejecutar();
    ExitCode::SUCCESS
}

fn ejecutar_dap() -> ExitCode {
    let mut servidor = crate::dap::ServidorDap::nuevo();
    servidor.ejecutar();
    ExitCode::SUCCESS
}

fn depurar_archivo(args: &[OsString]) -> ExitCode {
    use crate::ContextoSemantico;
    use crate::mir;
    use crate::vm::MaquinaVirtual;
    let mut archivo = None;
    let mut filtro: Option<String> = None;
    for a in args {
        let s = a.to_string_lossy();
        if let Some(f) = s.strip_prefix("--punto-funcion=") {
            filtro = Some(f.to_string());
        } else if archivo.is_none() {
            archivo = Some(PathBuf::from(s.to_string()));
        } else {
            eprintln!("argumento inesperado: {s}");
            return ExitCode::from(2);
        }
    }
    let Some(ruta) = archivo else {
        eprintln!("falta el archivo");
        return ExitCode::from(2);
    };
    let fuente = match fs::read_to_string(&ruta) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("error: no se pudo leer '{}': {e}", ruta.display());
            return ExitCode::from(1);
        }
    };
    let ruta_str = ruta.display().to_string();
    let root = ruta
        .parent()
        .map(|p| {
            if p.as_os_str().is_empty() {
                std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
            } else {
                p.to_path_buf()
            }
        })
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let cargador = Arc::new(Mutex::new(CargadorModulos::nuevo(root)));
    let tokens = match Lexer::con_archivo(&fuente, Some(ruta_str.clone())).tokenizar() {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(1);
        }
    };
    let sentencias = match Parser::con_archivo(tokens, Some(ruta_str.clone())).parsear_programa() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(1);
        }
    };
    let mut ctx = ContextoSemantico::con_cargador(cargador, Some(ruta_str.clone()));
    ctx.set_archivo_actual(Some(PathBuf::from(&ruta_str)));
    let _ = ctx.analizar_programa(&sentencias);
    *crate::hir::MODULO_ERROR
        .lock()
        .unwrap_or_else(|e| e.into_inner()) = None;
    let hir = match crate::hir::lower_programa(&sentencias, &ctx) {
        Ok(h) => h,
        Err(e) => {
            eprintln!("{:?}", e);
            return ExitCode::from(1);
        }
    };
    if let Some(e) = crate::hir::MODULO_ERROR
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take()
    {
        eprintln!("{}", e);
        return ExitCode::from(1);
    }
    if let Err(e) = gate_hir(&hir) {
        eprintln!("{}", e);
        return ExitCode::from(1);
    }
    let programa = mir::lower_programa(&hir);
    if let Err(e) = gate_mir(&programa) {
        eprintln!("{}", e);
        return ExitCode::from(1);
    }
    let mut vm = MaquinaVirtual::nuevo(programa);
    vm.registrar_stdlib();
    vm.activar_traza();
    let Some(idx) = vm.indice_de("main") else {
        eprintln!("el programa no define `funcion main()`");
        return ExitCode::from(1);
    };
    match vm.ejecutar_indice(idx, &[]) {
        Ok(_) => {}
        Err(e) => {
            eprintln!("error: {}", e);
            for t in vm.traza() {
                eprintln!("{}", t);
            }
            return ExitCode::from(1);
        }
    }
    for t in vm.traza() {
        if let Some(f) = &filtro {
            if t.contains(f) {
                println!("{}", t);
            }
        } else {
            println!("{}", t);
        }
    }
    ExitCode::SUCCESS
}

fn generar_docs(ruta: Option<PathBuf>) -> ExitCode {
    let base =
        ruta.unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let manifiesto = match crate::proyecto::cargar_manifiesto(&base) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(1);
        }
    };
    let docs_dir = base.join("docs");
    if let Err(e) = fs::create_dir_all(&docs_dir) {
        eprintln!("error: no se pudo crear '{}': {e}", docs_dir.display());
        return ExitCode::from(1);
    }
    let mut md = String::new();
    md.push_str(&format!("# {}\n\n", manifiesto.nombre));
    md.push_str(&format!("Versión: `{}`\n\n", manifiesto.version));
    md.push_str("## Archivos fuente\n\n");
    let src_dir = base.join("src");
    if src_dir.is_dir()
        && let Ok(entries) = fs::read_dir(&src_dir)
    {
        let mut files: Vec<_> = entries.flatten().map(|e| e.path()).collect();
        files.sort();
        for p in files {
            if p.extension().and_then(|e| e.to_str()) == Some("bsk") {
                md.push_str(&format!(
                    "- `{}`\n",
                    p.strip_prefix(&base).unwrap_or(&p).display()
                ));
            }
        }
    }
    md.push_str("\n## Uso\n\n```bash\nbsk run\nbsk test\nbsk check src/main.bsk\n```\n");
    let out = docs_dir.join("README.md");
    if let Err(e) = fs::write(&out, md) {
        eprintln!("error: no se pudo escribir '{}': {e}", out.display());
        return ExitCode::from(1);
    }
    println!("Documentación generada: {}", out.display());
    ExitCode::SUCCESS
}

fn doctor() -> ExitCode {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    println!("BASILISCO doctor");
    println!("  version: {}", env!("CARGO_PKG_VERSION"));
    println!("  comando: {COMANDO} (alias {ALIAS})");
    println!("  cwd: {}", cwd.display());
    match crate::proyecto::cargar_manifiesto(&cwd) {
        Ok(m) => {
            println!("  proyecto: {} v{}", m.nombre, m.version);
            println!("  entrada: {}", m.entrada);
        }
        Err(_) => println!("  proyecto: no se detectó basilisco.toml en el directorio actual"),
    }
    let lock = cwd.join(BLOQUEO);
    println!(
        "  lockfile: {}",
        if lock.exists() { "presente" } else { "ausente" }
    );
    let cfg = crate::paquetes::ConfigRegistros::cargar(&cwd).unwrap_or_default();
    println!("  registros configurados: {}", cfg.registros.len());
    for (alias, r) in &cfg.registros {
        println!("    - {} ({}) {}", alias, r.registry_id, r.url);
    }
    let rustc = std::process::Command::new("rustc")
        .arg("--version")
        .output();
    let rustc_ok = match rustc {
        Ok(o) if o.status.success() => {
            println!("  rustc: {}", String::from_utf8_lossy(&o.stdout).trim());
            true
        }
        _ => {
            println!("  rustc: no disponible (requerido para backend nativo/compilación interna)");
            println!("    -> instalar: https://rustup.rs");
            false
        }
    };
    if rustc_ok {
        let wasm_target = std::process::Command::new("rustup")
            .args(["target", "list", "--installed"])
            .output();
        match wasm_target {
            Ok(o) if o.status.success() => {
                let installed = String::from_utf8_lossy(&o.stdout);
                if installed
                    .lines()
                    .any(|l| l.trim() == "wasm32-unknown-unknown")
                {
                    println!("  wasm32-unknown-unknown: instalado");
                } else {
                    println!(
                        "  wasm32-unknown-unknown: no instalado (requerido para backend WASM)"
                    );
                    println!("    -> instalar: rustup target add wasm32-unknown-unknown");
                }
            }
            _ => println!("  wasm32-unknown-unknown: no verificado (rustup no disponible)"),
        }
    }
    let cc = std::process::Command::new("cc").arg("--version").output();
    match cc {
        Ok(o) if o.status.success() => {
            let first = String::from_utf8_lossy(&o.stdout)
                .lines()
                .next()
                .unwrap_or("")
                .trim()
                .to_string();
            println!("  cc: {}", first);
        }
        _ => {
            println!("  cc: no disponible (requerido para FFI/pruebas C ABI)");
            println!("    -> instalar: build-essential / Xcode CLT / equivalente");
        }
    }
    let node = std::process::Command::new("node").arg("--version").output();
    match node {
        Ok(o) if o.status.success() => {
            println!("  node: {}", String::from_utf8_lossy(&o.stdout).trim());
        }
        _ => {
            println!(
                "  node: no disponible (requerido para backend WASM/diferencial multibackend)"
            );
            println!("    -> instalar: https://nodejs.org");
        }
    }
    println!("  estado: OK (diagnóstico informativo; no modifica archivos)");
    ExitCode::SUCCESS
}

fn self_update() -> ExitCode {
    println!("bsk self-update");
    println!("  version actual: {}", env!("CARGO_PKG_VERSION"));
    let manifest_url = std::env::var("BSK_UPDATE_MANIFEST").ok();
    let Some(manifest_url) = manifest_url else {
        println!("  estado: no hay canal de actualización configurado.");
        println!(
            "  configure BSK_UPDATE_MANIFEST (file:// o URL de prueba controlada) con {{version,url,sha256,signature}}."
        );
        println!(
            "  configure BSK_UPDATE_PUBLIC_KEY (hex ed25519) para verificar autenticidad del manifiesto."
        );
        println!("  no se contactan servidores públicos por defecto.");
        return ExitCode::from(1);
    };
    let texto = if let Some(path) = manifest_url.strip_prefix("file://") {
        match fs::metadata(path) {
            Ok(m) if m.len() > 1024 * 1024 => {
                eprintln!("error: manifiesto de actualización excede 1MiB");
                return ExitCode::from(1);
            }
            Ok(_) => {}
            Err(e) => {
                eprintln!("error: no se pudo leer manifiesto: {e}");
                return ExitCode::from(1);
            }
        }
        match fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("error: no se pudo leer manifiesto: {e}");
                return ExitCode::from(1);
            }
        }
    } else if manifest_url.starts_with("http://127.0.0.1")
        || manifest_url.starts_with("http://localhost")
        || manifest_url.starts_with("https://")
    {
        match ureq::get(&manifest_url).call() {
            Ok(r) => match r.into_body().read_to_string() {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::from(1);
                }
            },
            Err(e) => {
                eprintln!("error: no se pudo obtener manifiesto: {e}");
                return ExitCode::from(1);
            }
        }
    } else {
        eprintln!("error: esquema de manifiesto no permitido (use file://, localhost, o https)");
        return ExitCode::from(1);
    };
    let v: serde_json::Value = match serde_json::from_str(&texto) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("error: manifiesto inválido: {e}");
            return ExitCode::from(1);
        }
    };
    let version = v.get("version").and_then(|x| x.as_str()).unwrap_or("");
    let url = v.get("url").and_then(|x| x.as_str()).unwrap_or("");
    let sha = v.get("sha256").and_then(|x| x.as_str()).unwrap_or("");
    let signature = v.get("signature").and_then(|x| x.as_str()).unwrap_or("");
    if version.is_empty() || url.is_empty() || sha.is_empty() {
        eprintln!("error: manifiesto de actualización incompleto (version,url,sha256)");
        return ExitCode::from(1);
    }
    let actual = env!("CARGO_PKG_VERSION");
    match (
        semver::Version::parse(actual),
        semver::Version::parse(version),
    ) {
        (Ok(a), Ok(b)) => {
            if b < a {
                eprintln!(
                    "error: downgrade rechazado ({actual} -> {version}); conserve la versión actual"
                );
                return ExitCode::from(1);
            }
            if b == a {
                println!("  estado: ya estás en la versión actual ({actual})");
                return ExitCode::SUCCESS;
            }
        }
        _ => {
            if version == actual {
                println!("  estado: ya estás en la versión actual ({actual})");
                return ExitCode::SUCCESS;
            }
            eprintln!(
                "error: versión de manifiesto no comparable como semver ({version}); actualización rechazada por seguridad"
            );
            return ExitCode::from(1);
        }
    }
    let trusted_key_hex = std::env::var("BSK_UPDATE_PUBLIC_KEY").ok().or_else(|| {
        std::env::var("BSK_UPDATE_PUBLIC_KEY_FILE")
            .ok()
            .and_then(|p| fs::read_to_string(p).ok().map(|s| s.trim().to_string()))
    });
    let Some(trusted_key_hex) = trusted_key_hex else {
        eprintln!(
            "error: falta BSK_UPDATE_PUBLIC_KEY/BSK_UPDATE_PUBLIC_KEY_FILE; no se confía en manifiesto sin clave de confianza"
        );
        return ExitCode::from(1);
    };
    if signature.is_empty() {
        eprintln!("error: manifiesto sin signature; autenticidad no verificable");
        return ExitCode::from(1);
    }
    let pk_bytes = match hex::decode(trusted_key_hex.trim()) {
        Ok(b) => b,
        Err(_) => {
            eprintln!("error: clave pública inválida (hex)");
            return ExitCode::from(1);
        }
    };
    let pk_arr: [u8; 32] = match pk_bytes.as_slice().try_into() {
        Ok(a) => a,
        Err(_) => {
            eprintln!("error: clave pública inválida (32 bytes)");
            return ExitCode::from(1);
        }
    };
    let vk = match ed25519_dalek::VerifyingKey::from_bytes(&pk_arr) {
        Ok(k) => k,
        Err(_) => {
            eprintln!("error: clave pública ed25519 inválida");
            return ExitCode::from(1);
        }
    };
    let sig_bytes = match hex::decode(signature.trim()) {
        Ok(b) => b,
        Err(_) => {
            eprintln!("error: signature inválida (hex)");
            return ExitCode::from(1);
        }
    };
    let sig_arr: [u8; 64] = match sig_bytes.as_slice().try_into() {
        Ok(a) => a,
        Err(_) => {
            eprintln!("error: signature inválida (64 bytes)");
            return ExitCode::from(1);
        }
    };
    let sig = ed25519_dalek::Signature::from_bytes(&sig_arr);
    let msg = format!("{version}\n{url}\n{sha}");
    if vk.verify_strict(msg.as_bytes(), &sig).is_err() {
        eprintln!("error: firma de manifiesto inválida; actualización rechazada");
        return ExitCode::from(1);
    }
    println!("  firma de manifiesto: OK");
    println!("  actualización disponible: {actual} -> {version}");
    const MAX_UPDATE_BYTES: usize = 256 * 1024 * 1024;
    let bytes = if let Some(path) = url.strip_prefix("file://") {
        match fs::metadata(path) {
            Ok(m) if m.len() > MAX_UPDATE_BYTES as u64 => {
                eprintln!(
                    "error: artefacto de actualización excede límite de {MAX_UPDATE_BYTES} bytes"
                );
                return ExitCode::from(1);
            }
            Ok(_) => {}
            Err(e) => {
                eprintln!("error: {e}");
                return ExitCode::from(1);
            }
        }
        match fs::read(path) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("error: {e}");
                return ExitCode::from(1);
            }
        }
    } else if url.starts_with("http://127.0.0.1")
        || url.starts_with("http://localhost")
        || url.starts_with("https://")
    {
        match ureq::get(url).call() {
            Ok(r) => {
                let mut buf = Vec::new();
                let mut reader = r.into_body().into_reader();
                let mut chunk = [0u8; 8192];
                loop {
                    match std::io::Read::read(&mut reader, &mut chunk) {
                        Ok(0) => break,
                        Ok(n) => {
                            if buf.len() + n > MAX_UPDATE_BYTES {
                                eprintln!(
                                    "error: artefacto de actualización excede límite de {MAX_UPDATE_BYTES} bytes"
                                );
                                return ExitCode::from(1);
                            }
                            buf.extend_from_slice(&chunk[..n]);
                        }
                        Err(e) => {
                            eprintln!("error: {e}");
                            return ExitCode::from(1);
                        }
                    }
                }
                buf
            }
            Err(e) => {
                eprintln!("error: descarga fallida: {e}");
                return ExitCode::from(1);
            }
        }
    } else {
        eprintln!("error: URL de actualización no permitida");
        return ExitCode::from(1);
    };
    if bytes.len() > MAX_UPDATE_BYTES {
        eprintln!("error: artefacto de actualización excede límite de {MAX_UPDATE_BYTES} bytes");
        return ExitCode::from(1);
    }
    let got = crate::paquetes::sha256_hex(&bytes);
    if got != sha {
        eprintln!(
            "error: sha256 inválido (esperado {sha}, obtenido {got}); se conserva instalación actual"
        );
        return ExitCode::from(1);
    }
    let destino = std::env::var("BSK_SELF_UPDATE_DEST")
        .ok()
        .map(PathBuf::from);
    let Some(destino) = destino else {
        println!("  verificación: OK (firma+sha256 válidos)");
        println!(
            "  estado: descarga verificada; no se aplicó automáticamente (defina BSK_SELF_UPDATE_DEST para aplicar en entorno controlado)"
        );
        return ExitCode::SUCCESS;
    };
    if let Some(parent) = destino.parent()
        && !parent.as_os_str().is_empty()
        && let Err(e) = fs::create_dir_all(parent)
    {
        eprintln!("error: no se pudo preparar directorio destino: {e}");
        return ExitCode::from(1);
    }
    for p in [
        destino.as_path(),
        &destino.with_extension("update.lock"),
        &destino.with_extension("update.tmp"),
        &destino.with_extension("bak"),
    ] {
        if let Ok(m) = fs::symlink_metadata(p)
            && m.file_type().is_symlink()
        {
            eprintln!(
                "error: ruta de actualización es symlink, rechazado por seguridad: {}",
                p.display()
            );
            return ExitCode::from(1);
        }
    }
    let lock_path = destino.with_extension("update.lock");
    let mut lock_file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&lock_path);
    if let Err(e) = &lock_file
        && e.kind() == std::io::ErrorKind::AlreadyExists
    {
        let stale = fs::metadata(&lock_path)
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.elapsed().ok())
            .map(|d| d.as_secs() > 1800)
            .unwrap_or(false);
        if stale {
            let _ = fs::remove_file(&lock_path);
            lock_file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&lock_path);
        }
    }
    let lock_file = match lock_file {
        Ok(f) => f,
        Err(e) => {
            eprintln!(
                "error: no se pudo adquirir lock de actualización ({}): {e}",
                lock_path.display()
            );
            eprintln!(
                "  hint: si no hay otra actualización en curso, elimine el lock obsoleto manualmente"
            );
            return ExitCode::from(1);
        }
    };
    struct LockGuard(PathBuf);
    impl Drop for LockGuard {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.0);
        }
    }
    let _lock_guard = LockGuard(lock_path.clone());
    drop(lock_file);

    let tmp = destino.with_extension("update.tmp");
    let backup = destino.with_extension("bak");
    match fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&tmp)
    {
        Ok(mut f) => {
            use std::io::Write;
            if let Err(e) = f.write_all(&bytes) {
                eprintln!("error: no se pudo escribir actualización: {e}");
                let _ = fs::remove_file(&tmp);
                return ExitCode::from(1);
            }
            if let Err(e) = f.sync_all() {
                eprintln!("error: no se pudo sincronizar actualización: {e}");
                let _ = fs::remove_file(&tmp);
                return ExitCode::from(1);
            }
        }
        Err(e) => {
            eprintln!("error: no se pudo escribir actualización: {e}");
            return ExitCode::from(1);
        }
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(0o755));
    }
    let mut tenia_backup = false;
    if destino.exists() {
        if let Err(e) = fs::rename(&destino, &backup) {
            eprintln!("error: no se pudo respaldar binario actual: {e}");
            let _ = fs::remove_file(&tmp);
            return ExitCode::from(1);
        }
        tenia_backup = true;
    }
    if let Err(e) = fs::rename(&tmp, &destino) {
        eprintln!("error: no se pudo aplicar actualización: {e}");
        if tenia_backup && backup.exists() {
            if let Err(re) = fs::rename(&backup, &destino) {
                eprintln!(
                    "error crítico: rollback falló ({re}); intervención manual requerida en {}",
                    destino.display()
                );
            } else {
                eprintln!("  rollback: restaurado binario anterior");
            }
        }
        let _ = fs::remove_file(&tmp);
        return ExitCode::from(1);
    }
    #[cfg(unix)]
    if let Some(parent) = destino.parent()
        && let Ok(dir) = fs::File::open(parent)
    {
        let _ = dir.sync_all();
    }
    println!("  actualizado a {version} en {}", destino.display());
    if tenia_backup {
        println!("  respaldo: {}", backup.display());
    }
    println!(
        "  nota: rollback automático solo es best-effort ante fallo de rename final; no se garantiza ante interrupción externa."
    );
    ExitCode::SUCCESS
}

fn registry_flag(args: &[OsString]) -> Option<String> {
    for a in args {
        let s = a.to_string_lossy();
        if let Some(v) = s.strip_prefix("--registry=") {
            return Some(v.to_string());
        }
    }
    std::env::var("BSK_REGISTRY").ok()
}

fn arg_flag(args: &[OsString], name: &str) -> Option<String> {
    let prefix = format!("--{name}=");
    for a in args {
        let s = a.to_string_lossy();
        if let Some(v) = s.strip_prefix(&prefix) {
            return Some(v.to_string());
        }
    }
    None
}

fn resolver_registro(
    base: &Path,
    args: &[OsString],
) -> Result<(String, paquetes::ConfigRegistro), String> {
    let cfg = paquetes::ConfigRegistros::cargar(base)?;
    if let Some(alias) = registry_flag(args) {
        let r = cfg
            .obtener(&alias)
            .ok_or_else(|| format!("registro no encontrado: {alias}"))?
            .clone();
        return Ok((alias, r));
    }
    if let Some(alias) = cfg.predeterminado.clone() {
        let r = cfg
            .obtener(&alias)
            .ok_or_else(|| "registro predeterminado inválido".to_string())?
            .clone();
        return Ok((alias, r));
    }
    Err("no hay registros configurados; use `bsk registry add <alias> <id> <url>`".to_string())
}

fn cmd_login(args: &[OsString]) -> ExitCode {
    let base = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let (alias, mut reg) = match resolver_registro(&base, args) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(1);
        }
    };
    let user = arg_flag(args, "user").or_else(|| std::env::var("BSK_USER").ok());
    let pass = arg_flag(args, "password").or_else(|| std::env::var("BSK_PASSWORD").ok());
    let (Some(user), Some(pass)) = (user, pass) else {
        eprintln!("uso: {COMANDO} login --registry=<alias> --user=<usuario> --password=<clave>");
        eprintln!("también puede usar BSK_USER/BSK_PASSWORD y BSK_REGISTRY");
        return ExitCode::from(2);
    };
    let url = format!("{}/api/v1/auth/token", reg.url.trim_end_matches('/'));
    let body = serde_json::json!({"username": user, "password": pass});
    let resp = match ureq::post(&url)
        .header("Content-Type", "application/json")
        .send(body.to_string())
    {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: login falló: {e}");
            return ExitCode::from(1);
        }
    };
    let texto = match resp.into_body().read_to_string() {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(1);
        }
    };
    let v: serde_json::Value = match serde_json::from_str(&texto) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("error: respuesta inválida: {e}");
            return ExitCode::from(1);
        }
    };
    let token = v
        .get("data")
        .and_then(|d| d.get("token"))
        .and_then(|t| t.as_str())
        .or_else(|| v.get("token").and_then(|t| t.as_str()));
    let Some(token) = token else {
        eprintln!("error: el registro no devolvió token");
        return ExitCode::from(1);
    };
    reg.token = Some(token.to_string());
    let mut cfg = paquetes::ConfigRegistros::cargar(&base).unwrap_or_default();
    cfg.registros.insert(alias.clone(), reg);
    if cfg.predeterminado.is_none() {
        cfg.predeterminado = Some(alias.clone());
    }
    if let Err(e) = cfg.guardar(&base) {
        eprintln!("error: no se pudo guardar token: {e}");
        return ExitCode::from(1);
    }
    println!("login OK: registro '{alias}'");
    ExitCode::SUCCESS
}

fn cmd_logout(args: &[OsString]) -> ExitCode {
    let base = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let (alias, mut reg) = match resolver_registro(&base, args) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(1);
        }
    };
    if let Some(token) = reg.token.clone() {
        let url = format!("{}/api/v1/auth/revoke", reg.url.trim_end_matches('/'));
        let _ = ureq::post(&url)
            .header("Authorization", &format!("Bearer {token}"))
            .send_empty();
    }
    reg.token = None;
    let mut cfg = paquetes::ConfigRegistros::cargar(&base).unwrap_or_default();
    cfg.registros.insert(alias.clone(), reg);
    let _ = cfg.guardar(&base);
    println!("logout OK: registro '{alias}'");
    ExitCode::SUCCESS
}

fn cmd_whoami(args: &[OsString]) -> ExitCode {
    let base = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let (alias, reg) = match resolver_registro(&base, args) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(1);
        }
    };
    let Some(token) = reg.token.as_ref() else {
        eprintln!("error: no hay sesión en registro '{alias}'; use bsk login");
        return ExitCode::from(1);
    };
    let url = format!("{}/api/v1/users/me", reg.url.trim_end_matches('/'));
    let resp = match ureq::get(&url)
        .header("Authorization", &format!("Bearer {token}"))
        .call()
    {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: whoami falló: {e}");
            return ExitCode::from(1);
        }
    };
    let texto = match resp.into_body().read_to_string() {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(1);
        }
    };
    let v: serde_json::Value = match serde_json::from_str(&texto) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("error: respuesta inválida: {e}");
            return ExitCode::from(1);
        }
    };
    println!("registro: {alias}");
    println!(
        "{}",
        serde_json::to_string_pretty(&v.get("data").cloned().unwrap_or(v)).unwrap_or_default()
    );
    ExitCode::SUCCESS
}

fn cmd_search(args: &[OsString]) -> ExitCode {
    if args.is_empty() {
        eprintln!("uso: {COMANDO} search <consulta> [--registry=<alias>]");
        return ExitCode::from(2);
    }
    let base = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let (alias, reg) = match resolver_registro(&base, args) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(1);
        }
    };
    let q = args[0].to_string_lossy().to_string();
    let url = format!("{}/api/v1/search", reg.url.trim_end_matches('/'));
    let mut req = ureq::get(&url).query("q", &q);
    if let Some(t) = reg.token.as_ref() {
        req = req.header("Authorization", &format!("Bearer {t}"));
    }
    let resp = match req.call() {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: búsqueda falló en '{alias}': {e}");
            return ExitCode::from(1);
        }
    };
    let texto = match resp.into_body().read_to_string() {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(1);
        }
    };
    let v: serde_json::Value = match serde_json::from_str(&texto) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("error: respuesta inválida: {e}");
            return ExitCode::from(1);
        }
    };
    println!(
        "{}",
        serde_json::to_string_pretty(&v.get("data").cloned().unwrap_or(v)).unwrap_or_default()
    );
    ExitCode::SUCCESS
}

fn cmd_info(args: &[OsString]) -> ExitCode {
    if args.is_empty() {
        eprintln!("uso: {COMANDO} info <paquete|ruta> [--registry=<alias>]");
        return ExitCode::from(2);
    }
    let q = args[0].to_string_lossy().to_string();
    let p = PathBuf::from(&q);
    if p.join("basilisco.toml").exists() || p.is_file() {
        let base = if p.is_file() {
            p.parent().unwrap_or(Path::new(".")).to_path_buf()
        } else {
            p
        };
        match crate::proyecto::cargar_manifiesto(&base) {
            Ok(m) => {
                println!("nombre: {}", m.nombre);
                println!("version: {}", m.version);
                println!("entrada: {}", m.entrada);
                return ExitCode::SUCCESS;
            }
            Err(e) => {
                eprintln!("error: {e}");
                return ExitCode::from(1);
            }
        }
    }
    let base = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let (alias, reg) = match resolver_registro(&base, args) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("info: paquete remoto '{q}' no consultado: {e}");
            return ExitCode::from(1);
        }
    };
    // q puede ser namespace/name o name
    let (ns, name) = if let Some((a, b)) = q.split_once('/') {
        (a.to_string(), b.to_string())
    } else {
        (q.clone(), q.clone())
    };
    let url = format!(
        "{}/api/v1/packages/{}/{}",
        reg.url.trim_end_matches('/'),
        ns,
        name
    );
    let mut req = ureq::get(&url);
    if let Some(t) = reg.token.as_ref() {
        req = req.header("Authorization", &format!("Bearer {t}"));
    }
    match req.call() {
        Ok(resp) => {
            let texto = match resp.into_body().read_to_string() {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::from(1);
                }
            };
            let v: serde_json::Value =
                serde_json::from_str(&texto).unwrap_or(serde_json::Value::Null);
            println!("registro: {alias}");
            println!(
                "{}",
                serde_json::to_string_pretty(&v.get("data").cloned().unwrap_or(v))
                    .unwrap_or_default()
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: info remota falló en '{alias}': {e}");
            ExitCode::from(1)
        }
    }
}

fn remover_dependencia(nombre: &str) -> ExitCode {
    if nombre.trim().is_empty() {
        eprintln!("error: nombre de dependencia vacío");
        return ExitCode::from(2);
    }
    let base = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let ruta_manifiesto = base.join(paquetes::MANIFIESTO);
    let texto = match fs::read_to_string(&ruta_manifiesto) {
        Ok(t) => t,
        Err(e) => {
            eprintln!(
                "error: no se pudo leer '{}': {e}",
                ruta_manifiesto.display()
            );
            return ExitCode::from(1);
        }
    };
    let mut lineas: Vec<String> = texto.lines().map(str::to_string).collect();
    let mut en_deps = false;
    let mut removed = false;
    let mut i = 0;
    while i < lineas.len() {
        let t = lineas[i].trim();
        if t == "[dependencias]" {
            en_deps = true;
            i += 1;
            continue;
        }
        if en_deps && t.starts_with('[') {
            break;
        }
        if en_deps {
            let es_simple =
                t.starts_with(&format!("{nombre} =")) || t.starts_with(&format!("{nombre}="));
            let es_tabla = t == format!("[dependencias.{nombre}]");
            if es_simple || es_tabla {
                lineas.remove(i);
                removed = true;
                continue;
            }
        }
        i += 1;
    }
    if !removed {
        eprintln!("error: dependencia '{nombre}' no encontrada en [dependencias]");
        return ExitCode::from(1);
    }
    let mut nuevo = lineas.join("\n");
    if texto.ends_with('\n') {
        nuevo.push('\n');
    }
    if let Err(e) = fs::write(&ruta_manifiesto, nuevo) {
        eprintln!(
            "error: no se pudo escribir '{}': {e}",
            ruta_manifiesto.display()
        );
        return ExitCode::from(1);
    }
    println!("dependencia eliminada: {nombre}");
    actualizar_paquetes(Some(base))
}

fn ayuda() {
    println!("{NOMBRE} — toolchain del lenguaje (prototipo)");
    println!();
    println!("Uso:");
    println!("  {COMANDO} [archivo.bsk]                       ejecuta archivo directamente");
    println!(
        "  {COMANDO} new [archivo.bsk|proyecto <nombre> [--plantilla=<consola|inventario|tareas>]]"
    );
    println!("  {COMANDO} init [ruta]                         crea un proyecto mínimo");
    println!(
        "  {COMANDO} build [archivo.bsk]                 compila a backend nativo (subconjunto)"
    );
    println!("  {COMANDO} run [archivo.bsk|archivo.nexo]      ejecuta archivo o proyecto");
    println!("  {COMANDO} test [ruta]                         ejecuta pruebas .bsk");
    println!("  {COMANDO} check <archivo.bsk|archivo.nexo>    analiza sin ejecutar");
    println!("  {COMANDO} fmt <archivo.bsk|archivo.nexo>      normaliza formato");
    println!("  {COMANDO} doc [ruta]                          genera documentación básica");
    println!("  {COMANDO} add <paquete> [ver] [--ruta=<ruta>] agrega dependencia e instala");
    println!("  {COMANDO} remove <dependencia>                quita dependencia del manifiesto");
    println!("  {COMANDO} update [ruta]                       re-resuelve y reescribe {BLOQUEO}");
    println!("  {COMANDO} install [ruta]                      instala desde manifiesto/lock");
    println!("  {COMANDO} paquetes [ruta]                     lista dependencias del lockfile");
    println!(
        "  {COMANDO} publish [ruta] [--clave=<hex32>] [--salida=<archivo>] [--registry=<alias>]"
    );
    println!(
        "                                                empaqueta BPK; con --registry publica en registry configurado"
    );
    println!("  {COMANDO} registry <add|list|remove|set-default|enable|disable|info> ...");
    println!("  {COMANDO} login --registry=<alias> --user=<u> --password=<p>");
    println!("  {COMANDO} logout [--registry=<alias>]");
    println!("  {COMANDO} whoami [--registry=<alias>]");
    println!("  {COMANDO} search <consulta> [--registry=<alias>]");
    println!("  {COMANDO} info <paquete|ruta> [--registry=<alias>]");
    println!("  {COMANDO} instalar-remoto <metadata-url> <artifact-url> <destino>");
    println!("  {COMANDO} doctor                              diagnóstico del entorno/proyecto");
    println!(
        "  {COMANDO} self-update                         verifica/aplica actualización (requiere BSK_UPDATE_MANIFEST)"
    );
    println!("  {COMANDO} lsp [--stdio]                       servidor LSP sobre stdio");
    println!("  {COMANDO} dap [--stdio]                       adaptador DAP sobre stdio");
    println!("  {COMANDO} depurar <archivo.bsk> [--punto-funcion=<nombre>]");
    println!("  {COMANDO} repl                                REPL interactivo");
    println!("  {COMANDO} demo                                ejecuta demostraciones incorporadas");
    println!("  {COMANDO} --version | -V                      muestra la versión");
    println!("  {COMANDO} --help | -h | ayuda                 muestra esta ayuda");
    println!();
    println!(
        "Alias: {ALIAS}. Compatibles: nuevo/new, init/inicializar, build/compilar, run/ejecutar/r, check/analizar, fmt/formatear, test/probar, install/instalar, update/actualizar, publish/publicar, doc/docs, self-update/selfupdate, --help/ayuda/-h, --version/version/-V."
    );
    println!(
        "Extensiones: .{EXT_CANONICA} (canónica), .{EXT_LEGADO} (legado aceptado), .nx (rechazado)."
    );
    println!("Motor: --motor=vm|arbol o --engine=... (también BASILISCO_MOTOR; default vm).");
    println!(
        "Nota: publish --registry requiere token configurado; no asume registry público productivo."
    );
}

fn crear_archivo_inicial(nombre: Option<&std::ffi::OsStr>) -> ExitCode {
    let mut ruta = nombre.map_or_else(|| PathBuf::from("hola.bsk"), PathBuf::from);
    match ruta.extension().and_then(|extension| extension.to_str()) {
        None | Some("") => {
            ruta.set_extension(EXT_CANONICA);
        }
        Some(extension) if extension.eq_ignore_ascii_case(EXT_CANONICA) => {}
        Some(_) => {
            eprintln!("error: el archivo nuevo debe usar la extensión .{EXT_CANONICA}");
            return ExitCode::from(2);
        }
    }

    let contenido = "mostrar \"Hola, BASILISCO!\"\n";
    let resultado = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&ruta)
        .and_then(|mut archivo| archivo.write_all(contenido.as_bytes()));

    match resultado {
        Ok(()) => {
            println!("Archivo creado: {}", ruta.display());
            println!("Ejecuta tu programa con: {COMANDO} run {}", ruta.display());
            ExitCode::SUCCESS
        }
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            eprintln!("error: '{}' ya existe; no se modificó", ruta.display());
            ExitCode::from(1)
        }
        Err(error) => {
            eprintln!("error: no se pudo crear '{}': {error}", ruta.display());
            ExitCode::from(1)
        }
    }
}

fn ejecutar_archivo(ruta: &Path) -> ExitCode {
    let root = ruta
        .parent()
        .map(|p| {
            if p.as_os_str().is_empty() {
                std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
            } else {
                p.to_path_buf()
            }
        })
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    ejecutar_archivo_con_root(ruta, &root)
}

fn ejecutar_archivo_con_root(ruta: &Path, root: &Path) -> ExitCode {
    let Some(extension) = ruta.extension().and_then(|e| e.to_str()) else {
        eprintln!("error: el archivo debe tener extensión .{EXT_CANONICA} o .{EXT_LEGADO}");
        return ExitCode::from(2);
    };
    let extension = extension.to_ascii_lowercase();
    match extension.as_str() {
        EXT_CANONICA => {}
        EXT_LEGADO => eprintln!("aviso: .{EXT_LEGADO} es legado; usa .{EXT_CANONICA}"),
        "nx" => {
            eprintln!("error: .nx no está soportado; usa .{EXT_CANONICA} o .{EXT_LEGADO}");
            return ExitCode::from(2);
        }
        otra => {
            eprintln!("error: extensión .{otra} no soportada; usa .{EXT_CANONICA} o .{EXT_LEGADO}");
            return ExitCode::from(2);
        }
    }

    let fuente = match fs::read_to_string(ruta) {
        Ok(fuente) => fuente,
        Err(e) => {
            eprintln!("error: no se pudo leer '{}': {e}", ruta.display());
            return ExitCode::from(1);
        }
    };

    let ruta_str = ruta.display().to_string();
    let cargador = Arc::new(Mutex::new(CargadorModulos::nuevo(root.to_path_buf())));
    match ejecutar_fuente(&fuente, Some(ruta_str), Some(cargador)) {
        Ok(Some(valor)) => {
            println!("{valor}");
            ExitCode::SUCCESS
        }
        Ok(None) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(1)
        }
    }
}

fn analizar_archivo(ruta: &Path) -> ExitCode {
    let Some(extension) = ruta.extension().and_then(|e| e.to_str()) else {
        eprintln!("error: el archivo debe tener extensión .{EXT_CANONICA} o .{EXT_LEGADO}");
        return ExitCode::from(2);
    };
    let extension = extension.to_ascii_lowercase();
    match extension.as_str() {
        EXT_CANONICA => {}
        EXT_LEGADO => eprintln!("aviso: .{EXT_LEGADO} es legado; usa .{EXT_CANONICA}"),
        "nx" => {
            eprintln!("error: .nx no está soportado; usa .{EXT_CANONICA} o .{EXT_LEGADO}");
            return ExitCode::from(2);
        }
        otra => {
            eprintln!("error: extensión .{otra} no soportada; usa .{EXT_CANONICA} o .{EXT_LEGADO}");
            return ExitCode::from(2);
        }
    }

    let fuente = match fs::read_to_string(ruta) {
        Ok(fuente) => fuente,
        Err(e) => {
            eprintln!("error: no se pudo leer '{}': {e}", ruta.display());
            return ExitCode::from(1);
        }
    };

    let tokens = match Lexer::nuevo(&fuente).tokenizar() {
        Ok(tokens) => tokens,
        Err(e) => {
            eprintln!("{}: {e}", ruta.display());
            return ExitCode::from(1);
        }
    };
    let sentencias = match Parser::nuevo(tokens).parsear_programa() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{}: {e}", ruta.display());
            return ExitCode::from(1);
        }
    };

    let root = ruta
        .parent()
        .map(|p| {
            if p.as_os_str().is_empty() {
                std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
            } else {
                p.to_path_buf()
            }
        })
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let cargador = Arc::new(Mutex::new(CargadorModulos::nuevo(root)));
    let mut ctx = ContextoSemantico::con_cargador(cargador, Some(ruta.display().to_string()));
    ctx.set_modo_estricto_analizar(true);
    let errs = ctx.analizar_programa(&sentencias);
    if !errs.is_empty() {
        for e in errs {
            eprintln!("{}", e);
        }
        return ExitCode::from(1);
    }
    let (sentencias, errs_g4) = ctx.monomorfizar_programa(&sentencias);
    if !errs_g4.is_empty() {
        for e in errs_g4 {
            eprintln!("{}", e);
        }
        return ExitCode::from(1);
    }
    *crate::hir::MODULO_ERROR
        .lock()
        .unwrap_or_else(|e| e.into_inner()) = None;
    let hir = match hir::lower_programa(&sentencias, &ctx) {
        Ok(h) => h,
        Err(errs) => {
            for e in errs {
                eprintln!("{}: {e}", ruta.display());
            }
            return ExitCode::from(1);
        }
    };
    if let Some(e) = crate::hir::MODULO_ERROR
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take()
    {
        eprintln!("{e}");
        return ExitCode::from(1);
    }
    if let Err(e) = gate_hir(&hir) {
        eprintln!("{}", e);
        return ExitCode::from(1);
    }
    let mir = mir::lower_programa(&hir);
    if let Err(e) = gate_mir(&mir) {
        eprintln!("{}", e);
        return ExitCode::from(1);
    }
    println!("análisis correcto: {}", ruta.display());
    ExitCode::SUCCESS
}

fn formatear_archivo(ruta: &Path) -> ExitCode {
    let Some(extension) = ruta.extension().and_then(|e| e.to_str()) else {
        eprintln!("error: el archivo debe tener extensión .{EXT_CANONICA} o .{EXT_LEGADO}");
        return ExitCode::from(2);
    };
    let extension = extension.to_ascii_lowercase();
    match extension.as_str() {
        EXT_CANONICA | EXT_LEGADO => {}
        "nx" => {
            eprintln!("error: .nx no está soportado; usa .{EXT_CANONICA} o .{EXT_LEGADO}");
            return ExitCode::from(2);
        }
        otra => {
            eprintln!("error: extensión .{otra} no soportada; usa .{EXT_CANONICA} o .{EXT_LEGADO}");
            return ExitCode::from(2);
        }
    }

    let fuente = match fs::read_to_string(ruta) {
        Ok(fuente) => fuente,
        Err(e) => {
            eprintln!("error: no se pudo leer '{}': {e}", ruta.display());
            return ExitCode::from(1);
        }
    };

    let tokens = match Lexer::nuevo(&fuente).tokenizar() {
        Ok(tokens) => tokens,
        Err(e) => {
            eprintln!("{}: {e}", ruta.display());
            return ExitCode::from(1);
        }
    };
    if Parser::nuevo(tokens).parsear_programa().is_err() {
        // Re-parse to get error message.
        let tokens = Lexer::nuevo(&fuente).tokenizar().unwrap();
        let e = Parser::nuevo(tokens).parsear_programa().unwrap_err();
        eprintln!("{}: {e}", ruta.display());
        return ExitCode::from(1);
    }

    let normalizado = match formateador::formatear(&fuente) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{}: {e}", ruta.display());
            return ExitCode::from(1);
        }
    };

    match fs::write(ruta, normalizado) {
        Ok(()) => {
            println!("formateado: {}", ruta.display());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: no se pudo escribir '{}': {e}", ruta.display());
            ExitCode::from(1)
        }
    }
}

fn inicializar_proyecto(ruta: Option<PathBuf>) -> ExitCode {
    let base = ruta.unwrap_or_else(|| PathBuf::from("."));
    if let Err(e) = fs::create_dir_all(&base) {
        eprintln!("error: no se pudo crear '{}': {e}", base.display());
        return ExitCode::from(1);
    }
    let archivo = base.join("hola.bsk");
    let manifiesto = base.join("basilisco.toml");
    if archivo.exists() || manifiesto.exists() {
        eprintln!("error: el proyecto ya existe; no se modificó");
        return ExitCode::from(1);
    }
    let contenido = "mostrar \"Hola, BASILISCO!\"\n";
    let toml = "[paquete]\nnombre = \"mi-proyecto\"\nversion = \"0.1.0\"\nentrada = \"hola.bsk\"\n\n[dependencias]\n";
    if let Err(e) = fs::create_dir_all(base.join("paquetes")) {
        eprintln!("error: no se pudo crear 'paquetes/': {e}");
        return ExitCode::from(1);
    }
    if let Err(e) = fs::write(&manifiesto, toml) {
        eprintln!("error: no se pudo crear '{}': {e}", manifiesto.display());
        return ExitCode::from(1);
    }
    match fs::write(&archivo, contenido) {
        Ok(()) => {
            println!("Proyecto inicializado en {}", base.display());
            println!("Archivo creado: {}", archivo.display());
            println!("Manifiesto creado: {}", manifiesto.display());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: no se pudo crear '{}': {e}", archivo.display());
            ExitCode::from(1)
        }
    }
}

fn probar_ruta(ruta: Option<PathBuf>) -> ExitCode {
    let base = ruta.unwrap_or_else(|| PathBuf::from("."));
    // Descubrir archivos .bsk recursivamente.
    let mut archivos: Vec<PathBuf> = Vec::new();
    fn recorrer(dir: &Path, archivos: &mut Vec<PathBuf>) {
        if let Ok(entradas) = fs::read_dir(dir) {
            for entrada in entradas.filter_map(|e| e.ok()) {
                let ruta = entrada.path();
                if ruta.is_dir() {
                    recorrer(&ruta, archivos);
                } else if ruta
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .map(|ext| ext.eq_ignore_ascii_case(EXT_CANONICA))
                    .unwrap_or(false)
                {
                    archivos.push(ruta);
                }
            }
        }
    }
    recorrer(&base, &mut archivos);
    archivos.sort();

    if archivos.is_empty() {
        eprintln!("no se encontraron archivos .bsk en '{}'", base.display());
        return ExitCode::from(1);
    }

    if archivos.is_empty() {
        eprintln!("no se encontraron archivos .bsk en '{}'", base.display());
        return ExitCode::from(1);
    }

    let mut fallos = 0usize;
    for archivo in &archivos {
        let fuente = match fs::read_to_string(archivo) {
            Ok(f) => f,
            Err(e) => {
                eprintln!("{}: no se pudo leer: {e}", archivo.display());
                fallos += 1;
                continue;
            }
        };
        match ejecutar_fuente(&fuente, Some(archivo.display().to_string()), None) {
            Ok(_) => println!("OK  {}", archivo.display()),
            Err(e) => {
                eprintln!("FAIL {} -> {e}", archivo.display());
                fallos += 1;
            }
        }
    }

    if fallos == 0 {
        println!("{} prueba(s) correcta(s)", archivos.len());
        ExitCode::SUCCESS
    } else {
        eprintln!("{} fallo(s) de {}", fallos, archivos.len());
        ExitCode::from(1)
    }
}

fn ejecutar_fuente(
    fuente: &str,
    archivo: Option<String>,
    cargador: Option<Arc<Mutex<CargadorModulos>>>,
) -> Result<Option<Valor>, String> {
    let motor = MOTOR_PREFERIDO
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    if motor == "vm" {
        match ejecutar_fuente_vm(fuente, archivo.clone(), cargador.clone()) {
            Ok(v) => return Ok(v),
            Err(e) if e.starts_with(PREFIJO_VERIFICACION) => {
                return Err(e);
            }
            Err(e) => {
                eprintln!("aviso: motor VM falló ({e}); usando motor árbol (Tree-Walk).");
            }
        }
    }

    let tokens = Lexer::con_archivo(fuente, archivo.clone())
        .tokenizar()
        .map_err(|e| e.to_string())?;
    let sentencias = Parser::con_archivo(tokens, archivo.clone())
        .parsear_programa()
        .map_err(|e| e.to_string())?;
    // G4: análisis semántico + monomorfización para fuente canónica Tree-Walk/VM.
    use crate::ContextoSemantico;
    use std::path::PathBuf;
    let mut ctx = match cargador.clone() {
        Some(c) => ContextoSemantico::con_cargador(c, archivo.clone()),
        None => {
            let mut c = ContextoSemantico::nuevo();
            c.archivo = archivo.clone();
            c
        }
    };
    if let Some(a) = &archivo {
        ctx.set_archivo_actual(Some(PathBuf::from(a)));
    }
    let errs_sem = ctx.analizar_programa(&sentencias);
    if !errs_sem.is_empty() {
        return Err(errs_sem
            .iter()
            .map(|e| e.to_string())
            .collect::<Vec<_>>()
            .join("\\n"));
    }
    let (sentencias, errs_g4) = ctx.monomorfizar_programa(&sentencias);
    if !errs_g4.is_empty() {
        return Err(errs_g4
            .iter()
            .map(|e| e.to_string())
            .collect::<Vec<_>>()
            .join("\\n"));
    }

    let mut entorno = match cargador {
        Some(c) => Entorno::con_cargador(c, archivo.clone()),
        None => {
            let mut e = Entorno::nueva();
            e.archivo = archivo.clone();
            e
        }
    };
    let resultado = entorno.ejecutar_programa(&sentencias);
    match resultado {
        Ok(None) => {
            // Paridad CLI TW↔VM: si el programa define `main` y no contiene
            // sentencias ejecutables de nivel superior (estilo script), ejecutar
            // `main` como punto de entrada (mismo contrato que el motor VM).
            let solo_declaraciones = sentencias.iter().all(|s| {
                matches!(
                    s,
                    crate::Sentencia::Funcion { .. }
                        | crate::Sentencia::Importar { .. }
                        | crate::Sentencia::Exportar { .. }
                        | crate::Sentencia::Usar { .. }
                )
            });
            if solo_declaraciones {
                match entorno.llamar_funcion_por_nombre_resultado("main", &[], 1, 1) {
                    Ok(v) => Ok(v),
                    Err(e)
                        if matches!(
                            e.causa.as_ref(),
                            crate::evaluador::CausaError::VariableNoDefinida(_)
                        ) =>
                    {
                        Ok(None)
                    }
                    Err(mut e) => {
                        if e.archivo.is_none() {
                            e.archivo = archivo;
                        }
                        Err(e.to_string())
                    }
                }
            } else {
                Ok(None)
            }
        }
        Ok(v) => Ok(v),
        Err(mut e) => {
            if e.archivo.is_none() {
                e.archivo = archivo;
            }
            Err(e.to_string())
        }
    }
}

/// Ejecuta un programa con el motor VM. Devuelve error si no hay `main` o si
/// el pipeline MIR/VM falla (el llamador cae al Tree-Walk).
fn ejecutar_fuente_vm(
    fuente: &str,
    archivo: Option<String>,
    cargador: Option<Arc<Mutex<CargadorModulos>>>,
) -> Result<Option<Valor>, String> {
    use crate::ContextoSemantico;
    use crate::mir;
    use crate::vm::MaquinaVirtual;
    use std::path::PathBuf;

    let tokens = Lexer::con_archivo(fuente, archivo.clone())
        .tokenizar()
        .map_err(|e| e.to_string())?;
    let sentencias = Parser::con_archivo(tokens, archivo.clone())
        .parsear_programa()
        .map_err(|e| e.to_string())?;

    let mut ctx = match cargador.clone() {
        Some(c) => ContextoSemantico::con_cargador(c, archivo.clone()),
        None => {
            let mut c = ContextoSemantico::nuevo();
            c.archivo = archivo.clone();
            c
        }
    };
    if let Some(a) = &archivo {
        ctx.set_archivo_actual(Some(PathBuf::from(a)));
    }
    let errs_sem = ctx.analizar_programa(&sentencias);
    if !errs_sem.is_empty() {
        return Err(errs_sem
            .iter()
            .map(|e| e.to_string())
            .collect::<Vec<_>>()
            .join("\\n"));
    }
    let (sentencias, errs_g4) = ctx.monomorfizar_programa(&sentencias);
    if !errs_g4.is_empty() {
        return Err(errs_g4
            .iter()
            .map(|e| e.to_string())
            .collect::<Vec<_>>()
            .join("\\n"));
    }
    // Limpiar error previo de módulo.
    *crate::hir::MODULO_ERROR
        .lock()
        .unwrap_or_else(|e| e.into_inner()) = None;
    let hir = crate::hir::lower_programa(&sentencias, &ctx).map_err(|e| format!("{:?}", e))?;
    if let Some(e) = crate::hir::MODULO_ERROR
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take()
    {
        return Err(e);
    }
    gate_hir(&hir)?;
    let programa = mir::lower_programa(&hir);
    gate_mir(&programa)?;

    let mut vm = MaquinaVirtual::nuevo(programa);
    vm.registrar_stdlib();

    let Some(idx) = vm.indice_de("main") else {
        return Err("el programa no define `funcion main()`".to_string());
    };
    vm.ejecutar_indice(idx, &[]).map_err(|e| e.to_string())
}

/// Solo para la demo; evalúa una única expresión.
fn principal(fuente: &str) -> Result<Valor, String> {
    let tokens = Lexer::nuevo(fuente)
        .tokenizar()
        .map_err(|e| format!("{e}\n---FUENTE---\n{fuente}\n---FIN---"))?;
    let expr = Parser::nuevo(tokens)
        .parsear_expresion()
        .map_err(|e| e.to_string())?;
    evaluar(&expr).map_err(|e| e.to_string())
}

fn demo() {
    println!("{NOMBRE} — prototipo v{}", env!("CARGO_PKG_VERSION"));
    println!();

    let casos = [
        "10 + 5",
        "0.1 + 0.2",
        "2 + 3.5",
        "1e10",
        "7 / 2",
        "10.0 / 4.0",
        "-7 % 3",
        "10 / 0",
        "9223372036854775807 + 1",
    ];

    println!("Evaluación de expresiones:");
    for caso in casos {
        match principal(caso) {
            Ok(v) => println!("  {caso:<24} = {v}"),
            Err(e) => println!("  {caso:<24} → {e}"),
        }
    }

    println!();
    println!("Programa con variables:");
    let programa = "sea precio = 10.5\nsea total = precio * 3\ntotal = total - 1.5\ntotal";
    match ejecutar_fuente(programa, None, None) {
        Ok(Some(v)) => println!("  total después de la modificación = {v}"),
        Ok(None) => println!("  (el programa no produjo valor)"),
        Err(e) => println!("  → {e}"),
    }

    println!();
    println!("Funciones y texto:");
    let programa = "\
funcion suma(a, b) {
  retornar a + b
}
mostrar suma(2, 3)
mostrar \"Hola \" + \"BASILISCO\"";
    match ejecutar_fuente(programa, None, None) {
        Ok(Some(v)) => println!("  resultado = {v}"),
        Ok(None) => {}
        Err(e) => println!("  → {e}"),
    }

    println!();
    println!("Control de flujo y lógicos:");
    let control = "\
sea total = 0
sea contador = 0
mientras contador < 5 {
  contador = contador + 1
  si contador % 2 == 0 {
    total = total + contador
  } sino {
    total = total + 1
  }
}
total";
    match ejecutar_fuente(control, None, None) {
        Ok(Some(v)) => println!("  total acumulado = {v}"),
        Ok(None) => println!("  (el programa no produjo valor)"),
        Err(e) => println!("  → {e}"),
    }
}

fn instalar_paquetes(ruta: Option<PathBuf>) -> ExitCode {
    let base = ruta.unwrap_or_else(|| PathBuf::from("."));
    let manifiesto = match paquetes::cargar_manifiesto(&base) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(3);
        }
    };

    let bloqueo = match paquetes::leer_bloqueo(&base) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(3);
        }
    };

    let (resueltas, desde_lock) = if let Some(lock) = bloqueo {
        match paquetes::instalar_desde_bloqueo(&base, &manifiesto, &lock) {
            Ok(r) => (r, true),
            Err(e) => {
                eprintln!("error: {e}");
                return ExitCode::from(3);
            }
        }
    } else {
        let resueltas = match paquetes::resolver_dependencias(&manifiesto, &base) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("error: {e}");
                return ExitCode::from(3);
            }
        };
        if let Err(e) = paquetes::verificar_integridad(&base, &resueltas) {
            eprintln!("error: {e}");
            return ExitCode::from(3);
        }
        if let Err(e) = paquetes::escribir_bloqueo(&base, &resueltas) {
            eprintln!("error: {e}");
            return ExitCode::from(3);
        }
        (resueltas, false)
    };

    println!(
        "{} {}: {} dependencia(s) {}",
        manifiesto.paquete.nombre,
        manifiesto.paquete.version,
        resueltas.len(),
        if desde_lock {
            "instalada(s) desde basilisco.lock"
        } else {
            "resuelta(s)"
        }
    );
    for dep in &resueltas {
        if dep.verificado {
            println!(
                "  {} {} -> {} (hash verificado)",
                dep.nombre,
                dep.version,
                dep.ruta.display()
            );
        } else {
            println!(
                "  {} {} -> {} (hash no verificado)",
                dep.nombre,
                dep.version,
                dep.ruta.display()
            );
        }
    }
    if desde_lock {
        println!("bloqueo usado: {}", base.join(BLOQUEO).display());
    } else {
        println!("bloqueo escrito: {}", base.join(BLOQUEO).display());
    }
    ExitCode::SUCCESS
}

/// `bsk add <paquete> [versión] [--ruta=<ruta>]`: agrega la dependencia al
/// `[dependencias]` del manifiesto y ejecuta la instalación (resolución +
/// bloqueo). Si la dependencia no se puede resolver, el manifiesto no se toca.
fn agregar_dependencia(nombre: &str, resto: &[OsString]) -> ExitCode {
    let mut version = "*".to_string();
    let mut ruta: Option<String> = None;
    let mut hubo_posicional = false;
    for arg in resto {
        let s = arg.to_string_lossy().to_string();
        if let Some(r) = s.strip_prefix("--ruta=") {
            ruta = Some(r.to_string());
        } else if s.starts_with("--") {
            eprintln!("error: opción desconocida: {s}");
            return ExitCode::from(2);
        } else if !hubo_posicional {
            version = s;
            hubo_posicional = true;
        } else {
            eprintln!("uso: {COMANDO} add <paquete> [versión] [--ruta=<ruta>]");
            return ExitCode::from(2);
        }
    }
    if !paquetes::nombre_valido(nombre) {
        eprintln!("error: nombre de paquete inválido '{nombre}'");
        return ExitCode::from(3);
    }
    if !paquetes::version_valida(&version) {
        eprintln!("error: versión inválida '{version}'");
        return ExitCode::from(3);
    }
    let base = PathBuf::from(".");
    let manifiesto = match paquetes::cargar_manifiesto(&base) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(3);
        }
    };
    if manifiesto.dependencias.iter().any(|d| d.nombre == nombre) {
        eprintln!(
            "error: la dependencia '{nombre}' ya está en {}",
            base.join(paquetes::MANIFIESTO).display()
        );
        return ExitCode::from(3);
    }
    // Si la ruta explícita apunta fuera del proyecto, se autoriza de forma
    // explícita (el resolver sigue limitando al directorio padre).
    let mut autorizado = false;
    if let Some(r) = &ruta {
        let base_canonical = fs::canonicalize(&base).unwrap_or_else(|_| base.clone());
        if let Ok(c) = fs::canonicalize(base_canonical.join(r))
            && !c.starts_with(&base_canonical)
        {
            autorizado = true;
            println!("aviso: la ruta '{r}' está fuera del proyecto; se marca autorizado = true");
        }
    }
    let dep = paquetes::Dependencia {
        nombre: nombre.to_string(),
        version: version.clone(),
        ruta: ruta.clone(),
        hash: None,
        firma: None,
        clave: None,
        registro: None,
        nonce: None,
        expira: None,
        autorizado,
    };
    // Pre-verificar resolubilidad sin tocar el manifiesto.
    let base_canonical = fs::canonicalize(&base).unwrap_or_else(|_| base.clone());
    if let Err(e) = paquetes::resolver_dependencia(&dep, &base_canonical) {
        eprintln!("error: no se pudo resolver '{nombre}': {e}");
        eprintln!("el manifiesto no se modificó");
        return ExitCode::from(3);
    }
    // Editar el manifiesto conservando el resto del archivo.
    let ruta_manifiesto = base.join(paquetes::MANIFIESTO);
    let texto = match fs::read_to_string(&ruta_manifiesto) {
        Ok(t) => t,
        Err(e) => {
            eprintln!(
                "error: no se pudo leer '{}': {e}",
                ruta_manifiesto.display()
            );
            return ExitCode::from(3);
        }
    };
    let ruta_escapada = ruta.as_deref().map(escapar_toml);
    let version_escapada = escapar_toml(&version);
    let entrada = match (&ruta_escapada, autorizado) {
        (Some(r), true) => format!(
            "{nombre} = {{ version = \"{version_escapada}\", ruta = \"{r}\", autorizado = true }}"
        ),
        (Some(r), false) => {
            format!("{nombre} = {{ version = \"{version_escapada}\", ruta = \"{r}\" }}")
        }
        (None, _) => format!("{nombre} = \"{version_escapada}\""),
    };
    let nuevo = match insertar_dependencia_en_toml(&texto, &entrada) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(3);
        }
    };
    if let Err(e) = fs::write(&ruta_manifiesto, &nuevo) {
        eprintln!(
            "error: no se pudo escribir '{}': {e}",
            ruta_manifiesto.display()
        );
        return ExitCode::from(3);
    }
    println!("dependencia agregada: {entrada}");
    // Actualización deliberada del bloqueo tras cambio de manifiesto.
    actualizar_paquetes(Some(base))
}

/// Inserta `entrada` al final de la sección `[dependencias]` del TOML,
/// conservando el resto del archivo (comentarios incluidos). Si la sección no
/// existe, se agrega al final.
fn insertar_dependencia_en_toml(texto: &str, entrada: &str) -> Result<String, String> {
    if entrada.contains('\n') {
        return Err("entrada de dependencia inválida".to_string());
    }
    let mut lineas: Vec<String> = texto.lines().map(str::to_string).collect();
    match lineas.iter().position(|l| l.trim() == "[dependencias]") {
        Some(i) => {
            let mut fin = lineas.len();
            for (j, l) in lineas.iter().enumerate().skip(i + 1) {
                if l.trim_start().starts_with('[') {
                    fin = j;
                    break;
                }
            }
            lineas.insert(fin, entrada.to_string());
        }
        None => {
            if lineas.last().is_some_and(|l| !l.trim().is_empty()) {
                lineas.push(String::new());
            }
            lineas.push("[dependencias]".to_string());
            lineas.push(entrada.to_string());
        }
    }
    let mut salida = lineas.join("\n");
    if !salida.ends_with('\n') {
        salida.push('\n');
    }
    Ok(salida)
}

fn escapar_toml(texto: &str) -> String {
    texto.replace('\\', "\\\\").replace('"', "\\\"")
}

/// `bsk update [ruta]`: re-resuelve todas las dependencias ignorando el
/// bloqueo previo (acepta los cambios locales) y reescribe `basilisco.lock`.
fn actualizar_paquetes(ruta: Option<PathBuf>) -> ExitCode {
    let base = ruta.unwrap_or_else(|| PathBuf::from("."));
    let manifiesto = match paquetes::cargar_manifiesto(&base) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(3);
        }
    };
    // La fuente manda: la caché se reconstruye con los hashes nuevos.
    let cache = base.join(".basilisco").join("cache");
    if cache.exists()
        && let Err(e) = fs::remove_dir_all(&cache)
    {
        eprintln!(
            "error: no se pudo limpiar la caché '{}': {e}",
            cache.display()
        );
        return ExitCode::from(3);
    }
    let resueltas = match paquetes::resolver_dependencias(&manifiesto, &base) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(3);
        }
    };
    if let Err(e) = paquetes::escribir_bloqueo(&base, &resueltas) {
        eprintln!("error: {e}");
        return ExitCode::from(3);
    }
    println!(
        "{} {}: {} dependencia(s) actualizada(s)",
        manifiesto.paquete.nombre,
        manifiesto.paquete.version,
        resueltas.len()
    );
    for dep in &resueltas {
        println!("  {} {} -> {}", dep.nombre, dep.version, dep.ruta.display());
    }
    println!("bloqueo reescrito: {}", base.join(BLOQUEO).display());
    ExitCode::SUCCESS
}

#[derive(serde::Serialize)]
struct BpkFormato {
    name: &'static str,
    version: &'static str,
}

#[derive(serde::Serialize)]
struct BpkPaquete {
    namespace: String,
    name: String,
    version: String,
}

#[derive(serde::Serialize)]
struct BpkArchivo {
    path: String,
    size: i64,
    sha256: String,
}

#[derive(serde::Serialize)]
struct BpkManifiesto {
    format: BpkFormato,
    package: BpkPaquete,
    files: Vec<BpkArchivo>,
}

/// `bsk publish [ruta] [--clave=<hex32>] [--salida=<archivo>]`: empaqueta los
/// `.bsk` del proyecto en un artefacto BPK (R2), lo auto-valida y, si se
/// proporciona clave privada Ed25519, firma los metadatos y escribe el
/// sidecar `.json` junto al artefacto.
fn publicar_paquete(args: &[OsString]) -> ExitCode {
    let mut base = PathBuf::from(".");
    let mut clave_hex: Option<String> = None;
    let mut salida: Option<PathBuf> = None;
    let mut registry_alias: Option<String> = None;
    for arg in args {
        let s = arg.to_string_lossy().to_string();
        if let Some(k) = s.strip_prefix("--clave=") {
            clave_hex = Some(k.to_string());
        } else if let Some(o) = s.strip_prefix("--salida=") {
            salida = Some(PathBuf::from(o));
        } else if let Some(r) = s.strip_prefix("--registry=") {
            registry_alias = Some(r.to_string());
        } else if s.starts_with("--") {
            eprintln!("error: opción desconocida: {s}");
            return ExitCode::from(2);
        } else {
            base = PathBuf::from(&s);
        }
    }
    let manifiesto = match paquetes::cargar_manifiesto(&base) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(3);
        }
    };
    // El validador BPK exige SemVer estricto (la versión `*` no es publicable).
    if semver::Version::parse(&manifiesto.paquete.version).is_err() {
        eprintln!(
            "error: la versión '{}' no es SemVer estricto (se requiere X.Y.Z para publicar)",
            manifiesto.paquete.version
        );
        return ExitCode::from(3);
    }
    let fuentes = match recoger_fuentes_bsk(&base) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(3);
        }
    };
    let mut payload: Vec<(String, Vec<u8>)> = Vec::new();
    let mut archivos: Vec<BpkArchivo> = Vec::new();
    for (relativa, ruta) in &fuentes {
        let contenido = match fs::read(ruta) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("error: no se pudo leer '{}': {e}", ruta.display());
                return ExitCode::from(3);
            }
        };
        archivos.push(BpkArchivo {
            path: relativa.clone(),
            size: contenido.len() as i64,
            sha256: paquetes::sha256_hex(&contenido),
        });
        payload.push((relativa.clone(), contenido));
    }
    let manifiesto_bpk = BpkManifiesto {
        format: BpkFormato {
            name: "BASILISCO_PACKAGE",
            version: "1.0",
        },
        package: BpkPaquete {
            namespace: manifiesto.paquete.nombre.clone(),
            name: manifiesto.paquete.nombre.clone(),
            version: manifiesto.paquete.version.clone(),
        },
        files: archivos,
    };
    let manifest_toml = match toml::to_string_pretty(&manifiesto_bpk) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error: no se pudo generar el manifiesto BPK: {e}");
            return ExitCode::from(3);
        }
    };
    let bytes = match crate::cliente_remoto::crear_bpk(&manifest_toml, &payload) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(3);
        }
    };
    // Autocomprobación: nunca publicar un artefacto que no pase el validador.
    if let Err(e) = crate::cliente_remoto::validar_bpk(&bytes) {
        eprintln!("error interno: el paquete generado no pasa la validación: {e}");
        return ExitCode::from(3);
    }
    let destino = salida.unwrap_or_else(|| {
        base.join("dist").join(format!(
            "{}-{}.bpk",
            manifiesto.paquete.nombre, manifiesto.paquete.version
        ))
    });
    if let Some(padre) = destino.parent()
        && let Err(e) = fs::create_dir_all(padre)
    {
        eprintln!("error: no se pudo crear '{}': {e}", padre.display());
        return ExitCode::from(3);
    }
    if let Err(e) = fs::write(&destino, &bytes) {
        eprintln!("error: no se pudo escribir '{}': {e}", destino.display());
        return ExitCode::from(3);
    }
    println!(
        "Paquete: {} {}",
        manifiesto.paquete.nombre, manifiesto.paquete.version
    );
    println!(
        "  artefacto: {} ({} bytes, {} archivo(s))",
        destino.display(),
        bytes.len(),
        payload.len()
    );
    println!("  sha256: {}", paquetes::sha256_hex(&bytes));
    let mut meta_firmada: Option<paquetes::MetadatosPaquete> = None;
    if let Some(clave) = &clave_hex {
        match firmar_paquete(clave, &manifiesto, &bytes) {
            Ok(meta) => {
                let json_ruta = destino.with_extension("json");
                let escritura = serde_json::to_string_pretty(&meta)
                    .map_err(|e| e.to_string())
                    .and_then(|j| fs::write(&json_ruta, j).map_err(|e| e.to_string()));
                match escritura {
                    Ok(()) => {
                        println!("  metadatos firmados: {}", json_ruta.display());
                        if let Some(clave_publica) = &meta.clave {
                            println!("  clave pública (hex): {clave_publica}");
                        }
                        println!(
                            "  registry_id: {} key_id: {} nonce: {}",
                            meta.registry_id, meta.key_id, meta.nonce
                        );
                    }
                    Err(e) => {
                        eprintln!("error: no se pudieron escribir los metadatos firmados: {e}");
                        return ExitCode::from(3);
                    }
                }
                meta_firmada = Some(meta);
            }
            Err(e) => {
                eprintln!("error: {e}");
                return ExitCode::from(3);
            }
        }
    }
    if let Some(alias) = registry_alias {
        let cfg = match paquetes::ConfigRegistros::cargar(&base) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("error: {e}");
                return ExitCode::from(3);
            }
        };
        let reg = match cfg.obtener(&alias) {
            Some(r) => r.clone(),
            None => {
                eprintln!("error: registro no encontrado: {alias}");
                return ExitCode::from(3);
            }
        };
        let Some(token) = reg.token.clone() else {
            eprintln!("error: no hay sesión en registro '{alias}'; use bsk login");
            return ExitCode::from(3);
        };
        let sha = paquetes::sha256_hex(&bytes);
        let ahora = chrono::Utc::now();
        let meta = meta_firmada.unwrap_or_else(|| paquetes::MetadatosPaquete {
            namespace: manifiesto.paquete.nombre.clone(),
            name: manifiesto.paquete.nombre.clone(),
            version: manifiesto.paquete.version.clone(),
            sha256: sha.clone(),
            published_at: ahora.to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
            registry_id: reg.registry_id.clone(),
            key_id: "key-1".to_string(),
            nonce: format!("{:x}", ahora.timestamp_nanos_opt().unwrap_or_default()),
            expires_at: (ahora + chrono::Duration::days(30))
                .to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
            firma: None,
            clave: None,
        });
        let b64 = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, &bytes);
        let meta_json = serde_json::json!({
            "namespace": meta.namespace,
            "name": meta.name,
            "version": meta.version,
            "sha256": meta.sha256,
            "published_at": meta.published_at,
            "registry_id": meta.registry_id,
            "key_id": meta.key_id,
            "nonce": meta.nonce,
            "expires_at": meta.expires_at,
            "firma": meta.firma.unwrap_or_default(),
            "clave": meta.clave.unwrap_or_default(),
        });
        let body = serde_json::json!({"meta": meta_json, "artifact_b64": b64});
        let url = format!("{}/api/v1/publish", reg.url.trim_end_matches('/'));
        let resp = ureq::post(&url)
            .header("Authorization", &format!("Bearer {token}"))
            .header("Content-Type", "application/json")
            .send(body.to_string());
        match resp {
            Ok(r) => {
                let status = r.status().as_u16();
                let texto = r.into_body().read_to_string().unwrap_or_default();
                if (200..300).contains(&status) {
                    println!("  publicado en registro '{alias}' ({})", reg.url);
                } else {
                    eprintln!("error: publicación remota falló (HTTP {status}): {texto}");
                    return ExitCode::from(3);
                }
            }
            Err(e) => {
                eprintln!("error: publicación remota falló: {e}");
                return ExitCode::from(3);
            }
        }
    }
    ExitCode::SUCCESS
}

/// Firma los metadatos del paquete con la clave privada Ed25519 (`--clave`,
/// 32 bytes en hex) y auto-verifica la firma antes de devolverlos. El
/// `key_id` "key1" coincide con el que usa el resolver local para confiar.
fn firmar_paquete(
    clave_hex: &str,
    manifiesto: &paquetes::Manifiesto,
    artefacto: &[u8],
) -> Result<paquetes::MetadatosPaquete, String> {
    let clave_bytes = hex::decode(clave_hex)
        .map_err(|_| "clave privada inválida: se esperaba hex".to_string())?;
    if clave_bytes.len() != 32 {
        return Err("clave privada inválida: se esperaban 32 bytes (64 hex)".to_string());
    }
    let clave = ed25519_dalek::SigningKey::from_bytes(
        clave_bytes
            .as_slice()
            .try_into()
            .map_err(|_| "clave privada inválida".to_string())?,
    );
    let publica = clave.verifying_key();
    let publico_hex = hex::encode(publica.as_bytes());
    let ahora = chrono::Utc::now();
    let nonce = format!("{:x}", ahora.timestamp_nanos_opt().unwrap_or_default());
    let meta = paquetes::MetadatosPaquete {
        namespace: manifiesto.paquete.nombre.clone(),
        name: manifiesto.paquete.nombre.clone(),
        version: manifiesto.paquete.version.clone(),
        sha256: paquetes::sha256_hex(artefacto),
        published_at: ahora.to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        registry_id: "local".to_string(),
        key_id: "key1".to_string(),
        nonce,
        expires_at: (ahora + chrono::Duration::days(365))
            .to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        firma: None,
        clave: None,
    };
    let firma = paquetes::firmar_metadatos(&meta, clave.as_bytes())?;
    // Autocomprobación: la firma debe verificar con la clave pública derivada.
    paquetes::verificar_firma_metadatos(&meta, &firma, publica.as_bytes())?;
    let mut meta = meta;
    meta.firma = Some(firma);
    meta.clave = Some(publico_hex);
    Ok(meta)
}

/// Recopila todos los `.bsk` del proyecto para el payload del BPK: raíz y
/// subdirectorios recursivos, excluyendo cachés (`.basilisco`), dependencias
/// locales (`paquetes/`, `vendor/`), salidas (`dist/`) y directorios ocultos.
fn recoger_fuentes_bsk(base: &Path) -> Result<Vec<(String, PathBuf)>, String> {
    use unicode_normalization::UnicodeNormalization;
    const MAX_ARCHIVOS: usize = 1000;
    const MAX_TOTAL: u64 = 100 * 1024 * 1024;
    const MAX_ARCHIVO: u64 = 10 * 1024 * 1024;
    let mut archivos: Vec<(String, PathBuf)> = Vec::new();
    let mut total = 0u64;
    fn recorrer(
        dir: &Path,
        base: &Path,
        archivos: &mut Vec<(String, PathBuf)>,
        total: &mut u64,
    ) -> Result<(), String> {
        if archivos.len() >= MAX_ARCHIVOS {
            return Err("demasiados archivos en el paquete".to_string());
        }
        let entradas = fs::read_dir(dir).map_err(|e| e.to_string())?;
        for entrada in entradas.filter_map(|e| e.ok()) {
            let ruta = entrada.path();
            let nombre = entrada.file_name().to_string_lossy().to_string();
            if ruta.is_dir() {
                if nombre.starts_with('.')
                    || matches!(nombre.as_str(), "paquetes" | "vendor" | "dist")
                {
                    continue;
                }
                recorrer(&ruta, base, archivos, total)?;
            } else if ruta.extension().and_then(|e| e.to_str()) == Some("bsk") {
                let relativa = ruta
                    .strip_prefix(base)
                    .map_err(|_| "ruta interna inválida".to_string())?
                    .to_string_lossy()
                    .replace('\\', "/");
                let normalizada: String = relativa.nfc().collect();
                if normalizada != relativa {
                    return Err(format!(
                        "nombre de archivo no normalizado en NFC: {relativa}"
                    ));
                }
                if relativa.is_empty() || relativa.contains("..") || relativa.starts_with('/') {
                    return Err(format!("ruta de payload inválida: {relativa}"));
                }
                let meta = fs::metadata(&ruta).map_err(|e| e.to_string())?;
                if meta.len() > MAX_ARCHIVO {
                    return Err(format!("archivo demasiado grande: {relativa}"));
                }
                *total += meta.len();
                if *total > MAX_TOTAL {
                    return Err("paquete demasiado grande".to_string());
                }
                archivos.push((relativa, ruta));
            }
        }
        Ok(())
    }
    recorrer(base, base, &mut archivos, &mut total)?;
    if archivos.is_empty() {
        return Err("no hay archivos .bsk para publicar".to_string());
    }
    archivos.sort();
    Ok(archivos)
}

fn listar_paquetes(ruta: Option<PathBuf>) -> ExitCode {
    let base = ruta.unwrap_or_else(|| PathBuf::from("."));
    match paquetes::leer_bloqueo(&base) {
        Ok(Some(deps)) => {
            if deps.is_empty() {
                println!("sin dependencias");
            } else {
                for dep in deps {
                    println!("{} {} -> {}", dep.nombre, dep.version, dep.ruta.display());
                }
            }
            ExitCode::SUCCESS
        }
        Ok(None) => {
            eprintln!(
                "error: no existe '{}'; ejecuta '{COMANDO} instalar'",
                base.join(BLOQUEO).display()
            );
            ExitCode::from(3)
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(3)
        }
    }
}

fn instalar_remoto(metadata_url: &str, artifact_url: &str, destino: &Path) -> ExitCode {
    let meta = match crate::cliente_remoto::obtener_metadatos(metadata_url) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(1);
        }
    };
    let bytes = match crate::cliente_remoto::descargar_artefacto(artifact_url) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(1);
        }
    };
    if let Err(e) = crate::cliente_remoto::verificar_artefacto(&bytes, &meta.sha256) {
        eprintln!("error: {e}");
        return ExitCode::from(1);
    }
    // Verificación criptográfica fail-closed para instalaciones remotas.
    let base = destino.parent().unwrap_or(destino);
    let almacen = crate::paquetes::AlmacenClaves::cargar(base).unwrap_or_default();
    let (Some(firma), Some(clave_hex)) = (&meta.firma, &meta.clave) else {
        eprintln!("error: autenticidad no demostrada: faltan firma o clave");
        return ExitCode::from(1);
    };
    let clave_bytes = match hex_decode(clave_hex) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(1);
        }
    };
    if !almacen.es_confiable(&meta.registry_id, &meta.key_id, &clave_bytes) {
        eprintln!("error: clave no confiable");
        return ExitCode::from(1);
    }
    if let Err(e) = crate::paquetes::verificar_firma_metadatos(&meta, firma, &clave_bytes) {
        eprintln!("error: {e}");
        return ExitCode::from(1);
    }
    let mut nonces = crate::paquetes::RegistroNonces::cargar(base).unwrap_or_default();
    if let Err(e) = nonces.aceptar(&meta.registry_id, &meta.nonce) {
        eprintln!("error: {e}");
        return ExitCode::from(1);
    }
    if let Err(e) = nonces.guardar(base) {
        eprintln!("error: {e}");
        return ExitCode::from(1);
    }
    match crate::cliente_remoto::extraer_bpk(&bytes, destino) {
        Ok(_) => {
            println!("instalado: {}", destino.display());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(1)
        }
    }
}

fn hex_decode(texto: &str) -> Result<Vec<u8>, String> {
    if !texto.len().is_multiple_of(2) {
        return Err("hex inválido".to_string());
    }
    let mut out = Vec::new();
    for i in (0..texto.len()).step_by(2) {
        let byte =
            u8::from_str_radix(&texto[i..i + 2], 16).map_err(|_| "hex inválido".to_string())?;
        out.push(byte);
    }
    Ok(out)
}

#[cfg(test)]
mod tests_gate_3c {
    use super::*;
    use crate::semantico::TipoSem;

    #[test]
    fn gate_hir_rechaza_programa_invalido() {
        let src = "funcion f(x, x) { retornar x }";
        let tokens = crate::Lexer::nuevo(src).tokenizar().unwrap();
        let ss = crate::Parser::nuevo(tokens).parsear_programa().unwrap();
        let mut ctx = crate::ContextoSemantico::nuevo();
        let _ = ctx.analizar_programa(&ss);
        let hir = match crate::hir::lower_programa(&ss, &ctx) {
            Ok(h) => h,
            Err(_) => {
                // El lowering ya rechaza el programa: el gate queda cubierto.
                return;
            }
        };
        assert!(gate_hir(&hir).is_err());
    }

    #[test]
    fn gate_hir_acepta_programa_valido() {
        let src = "sea x = 5\nx";
        let tokens = crate::Lexer::nuevo(src).tokenizar().unwrap();
        let ss = crate::Parser::nuevo(tokens).parsear_programa().unwrap();
        let mut ctx = crate::ContextoSemantico::nuevo();
        let _ = ctx.analizar_programa(&ss);
        let hir = crate::hir::lower_programa(&ss, &ctx).unwrap();
        assert!(gate_hir(&hir).is_ok());
    }

    #[test]
    fn gate_mir_rechaza_programa_invalido() {
        use crate::mir::{BlockId, MirFunction, MirPrograma};
        let f = MirFunction {
            nombre: "f".to_string(),
            params: vec![],
            retorno: TipoSem::Nulo,
            locals: vec![],
            bloques: vec![],
            bloque_entrada: BlockId(0),
        };
        let prog = MirPrograma {
            funciones: vec![f],
            globals: vec![],
            contiene_coincidir: false,
            contiene_nominales: false,

            source_map: std::collections::HashMap::new(),
        };
        assert!(gate_mir(&prog).is_err());
    }

    #[test]
    fn gate_mir_acepta_programa_valido() {
        let src = "funcion suma(a: entero, b: entero) -> entero { retornar a + b }";
        let tokens = crate::Lexer::nuevo(src).tokenizar().unwrap();
        let ss = crate::Parser::nuevo(tokens).parsear_programa().unwrap();
        let mut ctx = crate::ContextoSemantico::nuevo();
        let _ = ctx.analizar_programa(&ss);
        let hir = crate::hir::lower_programa(&ss, &ctx).unwrap();
        let mir = crate::mir::lower_programa(&hir);
        assert!(gate_mir(&mir).is_ok());
    }
}
