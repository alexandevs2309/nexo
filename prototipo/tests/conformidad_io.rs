use basilisco::{Entorno, ErrorEjecucion, Lexer, Parser, Valor};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn ejecutar(fuente: &str) -> Result<Option<Valor>, ErrorEjecucion> {
    let tokens = Lexer::nuevo(fuente).tokenizar().expect("léxico válido");
    let sentencias = Parser::nuevo(tokens)
        .parsear_programa()
        .expect("sintaxis válida");
    Entorno::nueva().ejecutar_programa(&sentencias)
}

fn dir_temporal() -> PathBuf {
    // D1-A: abrir valida ruta dentro de raíz/cwd; usar directorio bajo cwd.
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
    let tid = std::thread::current().id();
    let base = std::env::current_dir()
        .unwrap()
        .join("target")
        .join("tmp-c3-io");
    let ruta = base.join(format!("basilisco-io-{nanos}-{seq}-{tid:?}"));
    fs::create_dir_all(&ruta).unwrap();
    ruta
}

#[test]
fn archivo_escribir_y_leer() {
    let dir = dir_temporal();
    let ruta = dir.join("prueba.txt");
    let ruta_str = ruta.to_string_lossy().replace('\\', "/");
    let fuente = format!(
        "sea f = abrir(\"{ruta}\", \"escribir\")\nescribir_linea(f, \"hola\")\ncerrar(f)\nsea g = abrir(\"{ruta}\", \"leer\")\nsea linea = leer_linea(g)\ncerrar(g)\nlinea",
        ruta = ruta_str
    );
    let v = ejecutar(&fuente).expect("sin error").expect("valor");
    assert_eq!(v, Valor::Texto("hola".into()));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn abrir_inexistente_es_error() {
    let dir = dir_temporal();
    let ruta = dir.join("no_existe.txt");
    let ruta_str = ruta.to_string_lossy().replace('\\', "/");
    let fuente = format!("abrir(\"{ruta}\", \"leer\")", ruta = ruta_str);
    assert!(ejecutar(&fuente).is_err());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn cerrar_y_usar_es_error() {
    let dir = dir_temporal();
    let ruta = dir.join("prueba2.txt");
    let ruta_str = ruta.to_string_lossy().replace('\\', "/");
    let fuente = format!(
        "sea f = abrir(\"{ruta}\", \"escribir\")\ncerrar(f)\nleer_linea(f)",
        ruta = ruta_str
    );
    assert!(ejecutar(&fuente).is_err());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn leer_todo_devuelve_contenido() {
    let dir = dir_temporal();
    let ruta = dir.join("todo.txt");
    let ruta_str = ruta.to_string_lossy().replace('\\', "/");
    let fuente = format!(
        "sea f = abrir(\"{ruta}\", \"escribir\")\nescribir_linea(f, \"a\")\nescribir_linea(f, \"b\")\ncerrar(f)\nsea g = abrir(\"{ruta}\", \"leer\")\nsea t = leer_todo(g)\ncerrar(g)\nt",
        ruta = ruta_str
    );
    let v = ejecutar(&fuente).expect("sin error").expect("valor");
    match v {
        Valor::Texto(s) => {
            assert!(s.contains("a"));
            assert!(s.contains("b"));
        }
        otro => panic!("esperaba texto, got {otro:?}"),
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn existe_archivo_y_helpers_ruta() {
    // Helpers usan validar_ruta_archivo (raíz proyecto/cwd); crear dentro de cwd.
    let base = std::env::current_dir()
        .unwrap()
        .join("target")
        .join("tmp-c3-io");
    fs::create_dir_all(&base).unwrap();
    let ruta = base.join(format!("helper-{}.txt", std::process::id()));
    let ruta_str = ruta.to_string_lossy().replace('\\', "/");
    let fuente = format!(
        "escribir_archivo(\"{ruta}\", \"hola\")\nsea e = existe_archivo(\"{ruta}\")\nsea t = leer_archivo(\"{ruta}\")\n[e, t]",
        ruta = ruta_str
    );
    let v = ejecutar(&fuente).expect("sin error").expect("valor");
    match v {
        Valor::Lista(items) | Valor::Arreglo(items) => {
            assert_eq!(items[0], Valor::Logico(true));
            assert_eq!(items[1], Valor::Texto("hola".into()));
        }
        otro => panic!("esperaba lista/arreglo, got {otro:?}"),
    }
    let _ = fs::remove_file(&ruta);
}

#[test]
fn existe_archivo_falso_para_inexistente() {
    let base = std::env::current_dir()
        .unwrap()
        .join("target")
        .join("tmp-c3-io");
    fs::create_dir_all(&base).unwrap();
    let ruta = base.join(format!("nope-{}.txt", std::process::id()));
    let ruta_str = ruta.to_string_lossy().replace('\\', "/");
    let fuente = format!("existe_archivo(\"{ruta}\")", ruta = ruta_str);
    let v = ejecutar(&fuente).expect("sin error").expect("valor");
    assert_eq!(v, Valor::Logico(false));
}
