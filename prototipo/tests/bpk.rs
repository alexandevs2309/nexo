use basilisco::cliente_remoto;
use std::io::Write;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

#[test]
fn bpk_valido() {
    let mut buf = Vec::new();
    {
        let mut zip = ZipWriter::new(std::io::Cursor::new(&mut buf));
        let opts = SimpleFileOptions::default();
        zip.start_file("BPK-MANIFEST.toml", opts).unwrap();
        zip.write_all(
            b"[format]\nname = \"BASILISCO_PACKAGE\"\nversion = \"1.0\"\n\n[package]\nnamespace = \"demo\"\nname = \"demo\"\nversion = \"0.1.0\"\ndescription = \"demo\"\nlicense = \"Apache-2.0\"\nauthors = [\"demo\"]\n\n[compatibility]\nbasilisco = \">=0.6.0\"\n\n[dependencies]\n\n[[files]]\npath = \"lib.bsk\"\nsize = 2\nsha256 = \"4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865\"\n",
        )
        .unwrap();
        zip.start_file("payload/lib.bsk", opts).unwrap();
        zip.write_all(b"1\n").unwrap();
        zip.finish().unwrap();
    }
    // cursor into buf? The cursor borrowed buf; need extract.
    // Rebuild simpler: use Vec directly.
    let mut buf2 = Vec::new();
    {
        let mut zip = ZipWriter::new(std::io::Cursor::new(&mut buf2));
        let opts = SimpleFileOptions::default();
        zip.start_file("BPK-MANIFEST.toml", opts).unwrap();
        zip.write_all(
            b"[format]\nname = \"BASILISCO_PACKAGE\"\nversion = \"1.0\"\n\n[package]\nnamespace = \"demo\"\nname = \"demo\"\nversion = \"0.1.0\"\ndescription = \"demo\"\nlicense = \"Apache-2.0\"\nauthors = [\"demo\"]\n\n[compatibility]\nbasilisco = \">=0.6.0\"\n\n[dependencies]\n\n[[files]]\npath = \"lib.bsk\"\nsize = 2\nsha256 = \"4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865\"\n",
        )
        .unwrap();
        zip.start_file("payload/lib.bsk", opts).unwrap();
        zip.write_all(b"1\n").unwrap();
        zip.finish().unwrap();
    }
    assert!(cliente_remoto::validar_bpk(&buf2).is_ok());
}

#[test]
fn bpk_sin_manifest() {
    let mut buf = Vec::new();
    {
        let mut zip = ZipWriter::new(std::io::Cursor::new(&mut buf));
        let opts = SimpleFileOptions::default();
        zip.start_file("lib.bsk", opts).unwrap();
        zip.write_all(b"1\n").unwrap();
        zip.finish().unwrap();
    }
    assert!(cliente_remoto::validar_bpk(&buf).is_err());
}

fn manifest_demo(files: &str) -> String {
    format!(
        "[format]\nname = \"BASILISCO_PACKAGE\"\nversion = \"1.0\"\n\n[package]\nnamespace = \"demo\"\nname = \"demo\"\nversion = \"0.1.0\"\ndescription = \"demo\"\nlicense = \"Apache-2.0\"\nauthors = [\"demo\"]\n\n[compatibility]\nbasilisco = \">=0.6.0\"\n\n[dependencies]\n\n{files}"
    )
}

fn build_bpk(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut buf = Vec::new();
    let mut zip = ZipWriter::new(std::io::Cursor::new(&mut buf));
    let opts = SimpleFileOptions::default();
    for (name, content) in entries {
        zip.start_file(*name, opts).unwrap();
        zip.write_all(content).unwrap();
    }
    zip.finish().unwrap();
    buf
}

#[test]
fn bpk_rechaza_path_traversal() {
    let files = "[[files]]\npath = \"lib.bsk\"\nsize = 2\nsha256 = \"4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865\"\n";
    let buf = build_bpk(&[
        ("BPK-MANIFEST.toml", manifest_demo(files).as_bytes()),
        ("payload/lib.bsk", b"1\n"),
        ("payload/../evil.txt", b"x\n"),
    ]);
    assert!(cliente_remoto::validar_bpk(&buf).is_err());
    let dir = std::env::temp_dir().join(format!("bpk-trav-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(cliente_remoto::extraer_bpk(&buf, &dir).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn bpk_rechaza_ruta_absoluta_y_backslash() {
    let files = "[[files]]\npath = \"lib.bsk\"\nsize = 2\nsha256 = \"4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865\"\n";
    let buf_abs = build_bpk(&[
        ("BPK-MANIFEST.toml", manifest_demo(files).as_bytes()),
        ("payload/lib.bsk", b"1\n"),
        ("/etc/passwd", b"x\n"),
    ]);
    assert!(cliente_remoto::validar_bpk(&buf_abs).is_err());
    let buf_bs = build_bpk(&[
        ("BPK-MANIFEST.toml", manifest_demo(files).as_bytes()),
        ("payload\\lib.bsk", b"1\n"),
    ]);
    assert!(cliente_remoto::validar_bpk(&buf_bs).is_err());
}

#[test]
fn bpk_rechaza_hash_o_tamano_incorrecto() {
    let bad_hash = manifest_demo(
        "[[files]]\npath = \"lib.bsk\"\nsize = 2\nsha256 = \"0000000000000000000000000000000000000000000000000000000000000000\"\n",
    );
    let buf1 = build_bpk(&[
        ("BPK-MANIFEST.toml", bad_hash.as_bytes()),
        ("payload/lib.bsk", b"1\n"),
    ]);
    assert!(cliente_remoto::validar_bpk(&buf1).is_err());
    let bad_size = manifest_demo(
        "[[files]]\npath = \"lib.bsk\"\nsize = 99\nsha256 = \"4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865\"\n",
    );
    let buf2 = build_bpk(&[
        ("BPK-MANIFEST.toml", bad_size.as_bytes()),
        ("payload/lib.bsk", b"1\n"),
    ]);
    assert!(cliente_remoto::validar_bpk(&buf2).is_err());
}

#[test]
fn bpk_rechaza_archivo_no_declarado_o_fuera_payload() {
    let files = "[[files]]\npath = \"lib.bsk\"\nsize = 2\nsha256 = \"4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865\"\n";
    let undeclared = build_bpk(&[
        ("BPK-MANIFEST.toml", manifest_demo(files).as_bytes()),
        ("payload/lib.bsk", b"1\n"),
        ("payload/extra.bsk", b"2\n"),
    ]);
    assert!(cliente_remoto::validar_bpk(&undeclared).is_err());
    let outside = build_bpk(&[
        ("BPK-MANIFEST.toml", manifest_demo(files).as_bytes()),
        ("payload/lib.bsk", b"1\n"),
        ("other/lib.bsk", b"1\n"),
    ]);
    assert!(cliente_remoto::validar_bpk(&outside).is_err());
}

#[test]
fn bpk_rechaza_vacio() {
    assert!(cliente_remoto::validar_bpk(&[]).is_err());
}
