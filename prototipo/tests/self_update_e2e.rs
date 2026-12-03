use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn ejecutar(bin: &str, args: &[&str], envs: &[(&str, &str)]) -> std::process::Output {
    let mut cmd = Command::new(bin);
    cmd.args(args);
    for (k, v) in envs {
        cmd.env(k, v);
    }
    cmd.output()
        .unwrap_or_else(|e| panic!("no se pudo ejecutar {bin}: {e}"))
}

fn temp_dir(nombre: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("bsk_selfupd_{nombre}_{nanos}"));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn sha256_hex(bytes: &[u8]) -> String {
    basilisco::paquetes::sha256_hex(bytes)
}

fn make_keypair() -> (ed25519_dalek::SigningKey, String) {
    let seed: [u8; 32] = [7u8; 32];
    let sk = ed25519_dalek::SigningKey::from_bytes(&seed);
    let pk_hex = hex::encode(sk.verifying_key().to_bytes());
    (sk, pk_hex)
}

fn sign_manifest(sk: &ed25519_dalek::SigningKey, version: &str, url: &str, sha: &str) -> String {
    use ed25519_dalek::Signer;
    let msg = format!("{version}\n{url}\n{sha}");
    let sig = sk.sign(msg.as_bytes());
    hex::encode(sig.to_bytes())
}

fn write_manifest(
    dir: &std::path::Path,
    version: &str,
    url: &str,
    sha: &str,
    sig: &str,
) -> PathBuf {
    let p = dir.join("manifest.json");
    let json = serde_json::json!({
        "version": version,
        "url": url,
        "sha256": sha,
        "signature": sig,
    });
    fs::write(&p, serde_json::to_vec(&json).unwrap()).unwrap();
    p
}

#[test]
fn self_update_valido_verifica_y_aplica() {
    let dir = temp_dir("ok");
    let (sk, pk_hex) = make_keypair();
    let artifact = dir.join("artifact.bin");
    let bytes = b"#!/bin/sh\necho nuevo\n".to_vec();
    fs::write(&artifact, &bytes).unwrap();
    let sha = sha256_hex(&bytes);
    let url = format!("file://{}", artifact.display());
    let sig = sign_manifest(&sk, "99.0.0", &url, &sha);
    let manifest = write_manifest(&dir, "99.0.0", &url, &sha, &sig);
    let dest = dir.join("bsk-dest");
    fs::write(&dest, b"viejo").unwrap();

    let out = ejecutar(
        env!("CARGO_BIN_EXE_bsk"),
        &["self-update"],
        &[
            (
                "BSK_UPDATE_MANIFEST",
                &format!("file://{}", manifest.display()),
            ),
            ("BSK_UPDATE_PUBLIC_KEY", &pk_hex),
            ("BSK_SELF_UPDATE_DEST", dest.to_str().unwrap()),
        ],
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "stdout={stdout}\nstderr={stderr}");
    assert_eq!(fs::read(&dest).unwrap(), bytes);
    assert!(dir.join("bsk-dest.bak").exists() || stdout.contains("respaldo"));
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn self_update_rechaza_firma_invalida() {
    let dir = temp_dir("bad_sig");
    let (sk, _pk_hex) = make_keypair();
    let (_sk2, pk2_hex) = {
        let sk2 = ed25519_dalek::SigningKey::from_bytes(&[9u8; 32]);
        let pk2 = hex::encode(sk2.verifying_key().to_bytes());
        (sk2, pk2)
    };
    let artifact = dir.join("artifact.bin");
    let bytes = b"binario".to_vec();
    fs::write(&artifact, &bytes).unwrap();
    let sha = sha256_hex(&bytes);
    let url = format!("file://{}", artifact.display());
    let sig = sign_manifest(&sk, "99.0.0", &url, &sha); // firmado con otra clave
    let manifest = write_manifest(&dir, "99.0.0", &url, &sha, &sig);
    let dest = dir.join("bsk-dest");
    fs::write(&dest, b"viejo").unwrap();

    let out = ejecutar(
        env!("CARGO_BIN_EXE_bsk"),
        &["self-update"],
        &[
            (
                "BSK_UPDATE_MANIFEST",
                &format!("file://{}", manifest.display()),
            ),
            ("BSK_UPDATE_PUBLIC_KEY", &pk2_hex),
            ("BSK_SELF_UPDATE_DEST", dest.to_str().unwrap()),
        ],
    );
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("firma") || err.contains("inválida"));
    assert_eq!(fs::read(&dest).unwrap(), b"viejo");
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn self_update_rechaza_sha256_invalido() {
    let dir = temp_dir("bad_sha");
    let (sk, pk_hex) = make_keypair();
    let artifact = dir.join("artifact.bin");
    let bytes = b"binario-real".to_vec();
    fs::write(&artifact, &bytes).unwrap();
    let sha = sha256_hex(b"otro");
    let url = format!("file://{}", artifact.display());
    let sig = sign_manifest(&sk, "99.0.0", &url, &sha);
    let manifest = write_manifest(&dir, "99.0.0", &url, &sha, &sig);
    let dest = dir.join("bsk-dest");
    fs::write(&dest, b"viejo").unwrap();

    let out = ejecutar(
        env!("CARGO_BIN_EXE_bsk"),
        &["self-update"],
        &[
            (
                "BSK_UPDATE_MANIFEST",
                &format!("file://{}", manifest.display()),
            ),
            ("BSK_UPDATE_PUBLIC_KEY", &pk_hex),
            ("BSK_SELF_UPDATE_DEST", dest.to_str().unwrap()),
        ],
    );
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("sha256"));
    assert_eq!(fs::read(&dest).unwrap(), b"viejo");
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn self_update_rechaza_downgrade() {
    let dir = temp_dir("downgrade");
    let (sk, pk_hex) = make_keypair();
    let artifact = dir.join("artifact.bin");
    let bytes = b"viejo-bin".to_vec();
    fs::write(&artifact, &bytes).unwrap();
    let sha = sha256_hex(&bytes);
    let url = format!("file://{}", artifact.display());
    let sig = sign_manifest(&sk, "0.0.1", &url, &sha);
    let manifest = write_manifest(&dir, "0.0.1", &url, &sha, &sig);

    let out = ejecutar(
        env!("CARGO_BIN_EXE_bsk"),
        &["self-update"],
        &[
            (
                "BSK_UPDATE_MANIFEST",
                &format!("file://{}", manifest.display()),
            ),
            ("BSK_UPDATE_PUBLIC_KEY", &pk_hex),
        ],
    );
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("downgrade"));
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn self_update_verify_only_sin_destino_no_aplica() {
    let dir = temp_dir("verify_only");
    let (sk, pk_hex) = make_keypair();
    let artifact = dir.join("artifact.bin");
    let bytes = b"nuevo".to_vec();
    fs::write(&artifact, &bytes).unwrap();
    let sha = sha256_hex(&bytes);
    let url = format!("file://{}", artifact.display());
    let sig = sign_manifest(&sk, "99.0.0", &url, &sha);
    let manifest = write_manifest(&dir, "99.0.0", &url, &sha, &sig);

    let out = ejecutar(
        env!("CARGO_BIN_EXE_bsk"),
        &["self-update"],
        &[
            (
                "BSK_UPDATE_MANIFEST",
                &format!("file://{}", manifest.display()),
            ),
            ("BSK_UPDATE_PUBLIC_KEY", &pk_hex),
        ],
    );
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("verificación: OK") || stdout.contains("no se aplicó"));
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn self_update_rechaza_version_no_semver() {
    let dir = temp_dir("nonsemver");
    let (sk, pk_hex) = make_keypair();
    let artifact = dir.join("artifact.bin");
    let bytes = b"bin".to_vec();
    fs::write(&artifact, &bytes).unwrap();
    let sha = sha256_hex(&bytes);
    let url = format!("file://{}", artifact.display());
    let sig = sign_manifest(&sk, "nightly-2026", &url, &sha);
    let manifest = write_manifest(&dir, "nightly-2026", &url, &sha, &sig);

    let out = ejecutar(
        env!("CARGO_BIN_EXE_bsk"),
        &["self-update"],
        &[
            (
                "BSK_UPDATE_MANIFEST",
                &format!("file://{}", manifest.display()),
            ),
            ("BSK_UPDATE_PUBLIC_KEY", &pk_hex),
        ],
    );
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("no comparable como semver") || err.contains("rechazada por seguridad"));
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn self_update_lock_existente_bloquea() {
    let dir = temp_dir("lock");
    let (sk, pk_hex) = make_keypair();
    let artifact = dir.join("artifact.bin");
    let bytes = b"nuevo".to_vec();
    fs::write(&artifact, &bytes).unwrap();
    let sha = sha256_hex(&bytes);
    let url = format!("file://{}", artifact.display());
    let sig = sign_manifest(&sk, "99.0.0", &url, &sha);
    let manifest = write_manifest(&dir, "99.0.0", &url, &sha, &sig);
    let dest = dir.join("bsk-dest");
    fs::write(&dest, b"viejo").unwrap();
    fs::write(dest.with_extension("update.lock"), b"lock").unwrap();

    let out = ejecutar(
        env!("CARGO_BIN_EXE_bsk"),
        &["self-update"],
        &[
            (
                "BSK_UPDATE_MANIFEST",
                &format!("file://{}", manifest.display()),
            ),
            ("BSK_UPDATE_PUBLIC_KEY", &pk_hex),
            ("BSK_SELF_UPDATE_DEST", dest.to_str().unwrap()),
        ],
    );
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("lock") || err.contains("actualización"));
    assert_eq!(fs::read(&dest).unwrap(), b"viejo");
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn self_update_rechaza_manifest_inalcanzable_localhost() {
    let dir = temp_dir("unreachable");
    let (_sk, pk_hex) = make_keypair();
    let out = ejecutar(
        env!("CARGO_BIN_EXE_bsk"),
        &["self-update"],
        &[
            ("BSK_UPDATE_MANIFEST", "http://127.0.0.1:9/manifest.json"),
            ("BSK_UPDATE_PUBLIC_KEY", &pk_hex),
        ],
    );
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("manifiesto") || err.contains("obtener") || err.contains("error"),
        "stderr inesperado: {err}"
    );
    let _ = fs::remove_dir_all(dir);
}

#[cfg(unix)]
#[test]
fn self_update_rechaza_destino_sin_permisos() {
    use std::os::unix::fs::PermissionsExt;
    let dir = temp_dir("noperm");
    let (sk, pk_hex) = make_keypair();
    let artifact = dir.join("artifact.bin");
    let bytes = b"nuevo".to_vec();
    fs::write(&artifact, &bytes).unwrap();
    let sha = sha256_hex(&bytes);
    let url = format!("file://{}", artifact.display());
    let sig = sign_manifest(&sk, "99.0.0", &url, &sha);
    let manifest = write_manifest(&dir, "99.0.0", &url, &sha, &sig);
    let readonly = dir.join("readonly");
    fs::create_dir_all(&readonly).unwrap();
    fs::set_permissions(&readonly, fs::Permissions::from_mode(0o555)).unwrap();
    let dest = readonly.join("bsk-dest");

    let out = ejecutar(
        env!("CARGO_BIN_EXE_bsk"),
        &["self-update"],
        &[
            (
                "BSK_UPDATE_MANIFEST",
                &format!("file://{}", manifest.display()),
            ),
            ("BSK_UPDATE_PUBLIC_KEY", &pk_hex),
            ("BSK_SELF_UPDATE_DEST", dest.to_str().unwrap()),
        ],
    );
    // Restaurar permisos para limpieza
    fs::set_permissions(&readonly, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("destino")
            || err.contains("lock")
            || err.contains("directorio")
            || err.contains("Permission")
            || err.contains("permiso"),
        "stderr inesperado: {err}"
    );
    let _ = fs::remove_dir_all(dir);
}
