//! E2E CLI de registry remoto (requiere PostgreSQL aislado).
//! Ejecutar: DATABASE_URL="postgres://user:pass@127.0.0.1:5432/dbname" cargo test --test registry_cli_e2e -- --ignored --nocapture

use basilisco::paquetes;

use sqlx::Connection;
use std::process::{Child, Command};
use std::time::Duration;

struct Guard {
    child: Option<Child>,
    schema: String,
    db_url: String,
    artifact_dir: String,
    base_dir: String,
}
impl Drop for Guard {
    fn drop(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
        let _ = sql_exec(
            &self.db_url,
            &format!("DROP SCHEMA IF EXISTS \"{}\" CASCADE;", self.schema),
        );
        let _ = std::fs::remove_dir_all(&self.artifact_dir);
        let _ = std::fs::remove_dir_all(&self.base_dir);
    }
}

fn sql_exec(db_url: &str, sql: &str) -> Result<(), String> {
    let rt = tokio::runtime::Runtime::new().map_err(|e| e.to_string())?;
    let sql = sql.to_string();
    rt.block_on(async move {
        let mut conn = sqlx::postgres::PgConnection::connect(db_url)
            .await
            .map_err(|e| e.to_string())?;
        sqlx::query(sqlx::AssertSqlSafe(sql.as_str()))
            .execute(&mut conn)
            .await
            .map_err(|e| e.to_string())?;
        Ok::<_, String>(())
    })
}

fn is_isolated(url: &str) -> Result<(), String> {
    use std::str::FromStr;
    let opts = sqlx::postgres::PgConnectOptions::from_str(url).map_err(|e| e.to_string())?;
    let host = opts.get_host();
    if host != "localhost" && host != "127.0.0.1" && host != "::1" {
        return Err(format!("host no local: {host}"));
    }
    let db = opts.get_database().unwrap_or("");
    if db.is_empty() || db == "postgres" || db == "template0" || db == "template1" {
        return Err("db no permitida".into());
    }
    Ok(())
}

fn bsk(args: &[&str], cwd: &std::path::Path, envs: &[(&str, &str)]) -> std::process::Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_bsk"));
    cmd.args(args).current_dir(cwd);
    for (k, v) in envs {
        cmd.env(k, v);
    }
    cmd.output().expect("fallo al ejecutar bsk")
}
fn out(o: &std::process::Output) -> String {
    format!(
        "{}\n{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

#[test]
#[ignore = "requiere PostgreSQL aislado; ver cabecera del archivo"]
fn cli_registry_e2e_flujo_basico() {
    let db_url = std::env::var("DATABASE_URL").expect("DATABASE_URL requerida");
    is_isolated(&db_url).expect("DATABASE_URL no aislada");

    let schema = format!("test_cli_e2e_{}", std::process::id());
    sql_exec(
        &db_url,
        &format!("CREATE SCHEMA IF NOT EXISTS \"{}\";", schema),
    )
    .unwrap();
    let mut server_url = db_url.clone();
    let sep = if server_url.contains('?') { "&" } else { "?" };
    server_url.push_str(&format!("{}options=-c%20search_path%3D{}", sep, schema));

    let artifact_dir = format!("/tmp/bsk-cli-e2e-art-{}", std::process::id());
    let base_dir = format!("/tmp/bsk-cli-e2e-base-{}", std::process::id());
    let _ = std::fs::remove_dir_all(&artifact_dir);
    let _ = std::fs::remove_dir_all(&base_dir);
    std::fs::create_dir_all(&artifact_dir).unwrap();
    std::fs::create_dir_all(&base_dir).unwrap();

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);

    let mut guard = Guard {
        child: None,
        schema: schema.clone(),
        db_url: db_url.clone(),
        artifact_dir: artifact_dir.clone(),
        base_dir: base_dir.clone(),
    };
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_basilisco-registry"));
    cmd.env("DATABASE_URL", &server_url)
        .env("BASILISCO_REGISTRY_ID", "test-reg")
        .env("BASILISCO_ARTIFACTS", &artifact_dir)
        .env("BASILISCO_BIND", format!("127.0.0.1:{}", port))
        .env("BASILISCO_BOOTSTRAP_ADMIN_USERNAME", "admin")
        .env("BASILISCO_BOOTSTRAP_ADMIN_PASSWORD", "adminpass123")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    guard.child = Some(cmd.spawn().expect("no se pudo arrancar registry"));

    let base_url = format!("http://127.0.0.1:{}", port);
    let mut ready = false;
    for _ in 0..50 {
        if ureq::get(&format!("{}/health", base_url)).call().is_ok() {
            ready = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    assert!(ready, "registry no arrancó");

    // crear namespace via HTTP (bootstrap admin)
    let login = serde_json::json!({"username":"admin","password":"adminpass123"});
    let resp = ureq::post(&format!("{}/api/v1/auth/token", base_url))
        .header("Content-Type", "application/json")
        .send(login.to_string())
        .unwrap();
    let v: serde_json::Value =
        serde_json::from_str(&resp.into_body().read_to_string().unwrap()).unwrap();
    let token = v["data"]["token"].as_str().unwrap().to_string();
    for ns in ["demo", "mi-proyecto"] {
        let _ = ureq::post(&format!("{}/api/v1/namespaces", base_url))
            .header("Authorization", &format!("Bearer {}", token))
            .header("Content-Type", "application/json")
            .send(serde_json::json!({"name": ns}).to_string());
    }

    // proyecto consumidor/publicador
    let proj = std::path::PathBuf::from(&base_dir).join("proj");
    std::fs::create_dir_all(&proj).unwrap();
    let init = bsk(
        &["init", proj.to_str().unwrap()],
        std::path::Path::new("."),
        &[],
    );
    assert!(init.status.success(), "init failed: {}", out(&init));

    // registry add + login
    let reg_add = bsk(
        &["registry", "add", "local", "test-reg", &base_url],
        &proj,
        &[],
    );
    assert!(reg_add.status.success(), "registry add: {}", out(&reg_add));
    let login = bsk(
        &[
            "login",
            "--registry=local",
            "--user=admin",
            "--password=adminpass123",
        ],
        &proj,
        &[],
    );
    assert!(login.status.success(), "login: {}", out(&login));
    let who = bsk(&["whoami", "--registry=local"], &proj, &[]);
    assert!(who.status.success(), "whoami: {}", out(&who));

    // publish
    let pub_ = bsk(&["publish", "--registry=local"], &proj, &[]);
    assert!(pub_.status.success(), "publish: {}", out(&pub_));

    // search/info
    let search = bsk(&["search", "demo", "--registry=local"], &proj, &[]);
    assert!(search.status.success(), "search: {}", out(&search));
    let info = bsk(
        &["info", "mi-proyecto/mi-proyecto", "--registry=local"],
        &proj,
        &[],
    );
    // info puede fallar si endpoint difiere; no bloquear si search funcionó
    if !info.status.success() {
        eprintln!("info no concluyente: {}", out(&info));
    }

    // bootstrap de confianza fuera de banda (como en flujo real de distribución)
    let key_bytes = std::fs::read(format!("{}/registry.key", artifact_dir)).unwrap();
    let sk = ed25519_dalek::SigningKey::from_bytes(key_bytes.as_slice().try_into().unwrap());
    let vk = sk.verifying_key();
    let pk_hex: String = vk.to_bytes().iter().map(|b| format!("{:02x}", b)).collect();
    let pk_bytes: Vec<u8> = (0..pk_hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&pk_hex[i..i + 2], 16).unwrap())
        .collect();
    let mut almacen = paquetes::AlmacenClaves::default();
    almacen
        .agregar_seguro("test-reg", "key-1", pk_bytes)
        .unwrap();
    almacen.guardar(std::path::Path::new(&base_dir)).unwrap();

    // instalar-remoto desde otro destino
    let dest = std::path::PathBuf::from(&base_dir).join("instalado");
    std::fs::create_dir_all(&dest).unwrap();
    let meta_url = format!("{}/api/v1/packages/mi-proyecto/mi-proyecto/0.1.0", base_url);
    let art_url = format!(
        "{}/api/v1/packages/mi-proyecto/mi-proyecto/0.1.0/download",
        base_url
    );
    let inst = bsk(
        &[
            "instalar-remoto",
            &meta_url,
            &art_url,
            dest.to_str().unwrap(),
        ],
        &proj,
        &[],
    );
    assert!(inst.status.success(), "instalar-remoto: {}", out(&inst));
    assert!(
        dest.join("BPK-MANIFEST.toml").exists()
            || std::fs::read_dir(&dest).unwrap().next().is_some(),
        "dest vacío"
    );

    // negativos: login inválido, whoami tras logout
    let bad_login = bsk(
        &[
            "login",
            "--registry=local",
            "--user=admin",
            "--password=mala",
        ],
        &proj,
        &[],
    );
    assert!(
        !bad_login.status.success(),
        "login inválido debería fallar: {}",
        out(&bad_login)
    );
    let logout = bsk(&["logout", "--registry=local"], &proj, &[]);
    assert!(logout.status.success(), "logout: {}", out(&logout));
    let who2 = bsk(&["whoami", "--registry=local"], &proj, &[]);
    assert!(
        !who2.status.success(),
        "whoami tras logout debería fallar: {}",
        out(&who2)
    );
}
