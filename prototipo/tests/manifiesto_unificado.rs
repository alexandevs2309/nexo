use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn ejecutar(bin: &str, args: &[&str], cwd: &std::path::Path) -> std::process::Output {
    Command::new(bin)
        .args(args)
        .current_dir(cwd)
        .output()
        .unwrap_or_else(|e| panic!("no se pudo ejecutar {bin}: {e}"))
}

fn temp_dir(nombre: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("bsk_manifest_{nombre}_{nanos}"));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn manifiesto_plano_aceptado_por_paquetes_y_proyecto() {
    let contenido = "nombre = \"mi_app\"\nversion = \"1.2.3\"\nentrada = \"src/main.bsk\"\n";
    let m = basilisco::paquetes::parsear_manifiesto(contenido).expect("paquetes parsea plano");
    assert_eq!(m.paquete.nombre, "mi_app");
    assert_eq!(m.paquete.version, "1.2.3");
    assert_eq!(m.entrada.as_deref(), Some("src/main.bsk"));

    let p = basilisco::proyecto::parsear_manifiesto(contenido).expect("proyecto parsea plano");
    assert_eq!(p.nombre, "mi_app");
    assert_eq!(p.version, "1.2.3");
    assert_eq!(p.entrada, "src/main.bsk");
}

#[test]
fn manifiesto_con_dependencias_y_entrada_es_canonico() {
    let contenido = r#"
[paquete]
nombre = "mi_app"
version = "1.0.0"
entrada = "src/main.bsk"

[dependencias]
util = "1.0.0"
"#;
    let m = basilisco::paquetes::parsear_manifiesto(contenido).expect("paquetes parsea canonico");
    assert_eq!(m.entrada.as_deref(), Some("src/main.bsk"));
    assert_eq!(m.dependencias.len(), 1);
    assert_eq!(m.dependencias[0].nombre, "util");

    let p = basilisco::proyecto::parsear_manifiesto(contenido).expect("proyecto parsea canonico");
    assert_eq!(p.entrada, "src/main.bsk");
}

#[test]
fn resolver_desde_bloqueo_en_usa_base() {
    let base = temp_dir("lockbase");
    let dep = base.join("paquetes/dep/lib.bsk");
    fs::create_dir_all(dep.parent().unwrap()).unwrap();
    fs::write(&dep, "funcion hola() { retorno 1 }\n").unwrap();
    let hash = basilisco::paquetes::hash_archivo(&dep).unwrap();
    fs::write(
        base.join("basilisco.lock"),
        format!("version = 1\n\n[[dependencia]]\nnombre = \"dep\"\nversion = \"0.1.0\"\nruta = \"paquetes/dep/lib.bsk\"\nhash = \"{hash}\"\nverificado = true\n"),
    )
    .unwrap();
    let resuelto = basilisco::paquetes::resolver_desde_bloqueo_en("dep", &base);
    assert_eq!(resuelto, Some(dep));
    let _ = fs::remove_dir_all(base);
}

#[test]
fn cli_install_funciona_con_manifiesto_plano_init() {
    let base = temp_dir("cli_install_plano");
    let out = ejecutar(env!("CARGO_BIN_EXE_bsk"), &["init", "."], &base);
    assert!(
        out.status.success(),
        "init falló: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let out = ejecutar(env!("CARGO_BIN_EXE_bsk"), &["install", "."], &base);
    assert!(
        out.status.success(),
        "install falló: {} {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(base.join("basilisco.lock").exists());
    let _ = fs::remove_dir_all(base);
}
