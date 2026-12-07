use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

fn test_lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

fn bsk_bin() -> String {
    if let Ok(p) = std::env::var("CARGO_BIN_EXE_bsk") {
        return p;
    }
    let mut p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/debug/bsk");
    if cfg!(windows) {
        p.set_extension("exe");
    }
    if p.exists() {
        return p.to_string_lossy().to_string();
    }
    "bsk".to_string()
}

fn escribir_script(contenido: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join("basilisco_ws3_tests");
    fs::create_dir_all(&dir).unwrap();
    let p = dir.join(format!(
        "test_{}.bsk",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::write(&p, contenido).unwrap();
    p
}

fn iniciar_server(script: &std::path::Path) -> Child {
    Command::new(bsk_bin())
        .args(["run", script.to_string_lossy().as_ref()])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn bsk")
}

fn esperar_puerto(port: u16, timeout_ms: u64) -> bool {
    let inicio = Instant::now();
    while inicio.elapsed() < Duration::from_millis(timeout_ms) {
        if TcpStream::connect_timeout(
            &format!("127.0.0.1:{port}").parse().unwrap(),
            Duration::from_millis(100),
        )
        .is_ok()
        {
            // Give server a moment to enter accept loop
            std::thread::sleep(Duration::from_millis(100));
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    false
}

fn http_raw(port: u16, req: &str) -> String {
    let mut s = TcpStream::connect(format!("127.0.0.1:{port}")).expect("connect");
    s.set_read_timeout(Some(Duration::from_secs(3))).ok();
    s.write_all(req.as_bytes()).unwrap();
    s.flush().ok();
    let mut buf = Vec::new();
    let _ = s.read_to_end(&mut buf);
    String::from_utf8_lossy(&buf).to_string()
}

fn kill_child(mut c: Child) {
    // SIGTERM primero para dar oportunidad de flush; fallback a SIGKILL.
    #[cfg(unix)]
    {
        let _ = std::process::Command::new("kill")
            .args(["-TERM", &c.id().to_string()])
            .status();
        std::thread::sleep(std::time::Duration::from_millis(100));
        if c.try_wait().ok().flatten().is_none() {
            let _ = c.kill();
        }
    }
    #[cfg(not(unix))]
    {
        let _ = c.kill();
    }
    let _ = c.wait();
}

#[test]
fn ws3_http_get_200() {
    let _lock = test_lock();
    let port = 18101u16;
    let script = escribir_script(&format!(
        r#"
funcion main() {{
  sea srv = http_escuchar("127.0.0.1", {port})
  mostrar "ready"
  sea c = http_aceptar(srv, 5000)
  si http_req_ruta(c) == "/hola" {{
    http_responder(c, 200, "", "ok")
  }} sino {{
    http_responder(c, 404, "", "nf")
  }}
  http_cerrar_servidor(srv)
}}
"#
    ));
    let child = iniciar_server(&script);
    assert!(esperar_puerto(port, 8000), "server no arrancó");
    let resp = http_raw(port, "GET /hola HTTP/1.1\r\nHost: localhost\r\n\r\n");
    assert!(resp.contains("200"), "resp: {resp}");
    assert!(resp.contains("ok"), "resp: {resp}");
    kill_child(child);
}

#[test]
fn ws3_http_404() {
    let _lock = test_lock();
    let port = 18102u16;
    let script = escribir_script(&format!(
        r#"
funcion main() {{
  sea srv = http_escuchar("127.0.0.1", {port})
  mostrar "ready"
  sea c = http_aceptar(srv, 5000)
  http_responder(c, 404, json_parsear("{{\"Content-Type\":\"application/json\"}}"), "{{\"error\":\"nf\"}}")
  http_cerrar_servidor(srv)
}}
"#
    ));
    let child = iniciar_server(&script);
    assert!(esperar_puerto(port, 8000));
    let resp = http_raw(port, "GET /nope HTTP/1.1\r\nHost: localhost\r\n\r\n");
    assert!(resp.contains("404"), "resp: {resp}");
    assert!(
        resp.contains("no encontrado") || resp.contains("nf"),
        "resp: {resp}"
    );
    kill_child(child);
}

#[test]
fn ws3_http_post_echo() {
    let _lock = test_lock();
    let port = 18103u16;
    let script = escribir_script(&format!(
        r#"
funcion main() {{
  sea srv = http_escuchar("127.0.0.1", {port})
  mostrar "ready"
  sea c = http_aceptar(srv, 5000)
  sea body = http_req_cuerpo(c)
  http_responder(c, 200, "", body)
  http_cerrar_servidor(srv)
}}
"#
    ));
    let child = iniciar_server(&script);
    assert!(esperar_puerto(port, 8000));
    let req = "POST /echo HTTP/1.1\r\nHost: localhost\r\nContent-Length: 4\r\n\r\nping";
    let resp = http_raw(port, req);
    assert!(resp.contains("200"), "resp: {resp}");
    assert!(resp.contains("ping"), "resp: {resp}");
    kill_child(child);
}

fn iniciar_server_arbol(script: &std::path::Path) -> Child {
    Command::new(bsk_bin())
        .args(["--motor=arbol", "run", script.to_string_lossy().as_ref()])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn bsk arbol")
}

#[test]
fn ws3_http_get_200_arbol() {
    let _lock = test_lock();
    let port = 18104u16;
    let script = escribir_script(&format!(
        r#"
funcion main() {{
  sea srv = http_escuchar("127.0.0.1", {port})
  mostrar "ready"
  sea c = http_aceptar(srv, 5000)
  http_responder(c, 200, "", "ok-arbol")
  http_cerrar_servidor(srv)
}}
"#
    ));
    let child = iniciar_server_arbol(&script);
    assert!(esperar_puerto(port, 8000), "server arbol no arrancó");
    let resp = http_raw(port, "GET / HTTP/1.1\r\nHost: localhost\r\n\r\n");
    assert!(resp.contains("200"), "resp: {resp}");
    assert!(resp.contains("ok-arbol"), "resp: {resp}");
    kill_child(child);
}

#[test]
fn ws3_http_sobrevive_request_mala() {
    let _lock = test_lock();
    let port = 18105u16;
    let script = escribir_script(&format!(
        r#"
funcion main() {{
  sea srv = http_escuchar("127.0.0.1", {port})
  mostrar "ready"
  sea c = http_aceptar(srv, 8000)
  http_responder(c, 200, "", "despues-de-mala")
  http_cerrar_servidor(srv)
}}
"#
    ));
    let child = iniciar_server(&script);
    assert!(esperar_puerto(port, 8000));
    // Conexión mala: cierra sin enviar request HTTP completo
    {
        let mut s = TcpStream::connect(format!("127.0.0.1:{port}")).unwrap();
        let _ = s.write_all(b"GET /incompleto"); // sin \r\n\r\n
        // drop cierra
    }
    // El server debe recuperarse y aceptar la siguiente buena
    std::thread::sleep(Duration::from_millis(200));
    let resp = http_raw(port, "GET /ok HTTP/1.1\r\nHost: localhost\r\n\r\n");
    assert!(resp.contains("200"), "resp: {resp}");
    assert!(resp.contains("despues-de-mala"), "resp: {resp}");
    kill_child(child);
}

#[test]
fn ws3_http_400_request_line_invalida() {
    let _lock = test_lock();
    let port = 18106u16;
    let script = escribir_script(&format!(
        r#"
funcion main() {{
  sea srv = http_escuchar("127.0.0.1", {port})
  mostrar "ready"
  sea c = http_aceptar(srv, 5000)
  http_responder(c, 200, "", "no-deberia")
  http_cerrar_servidor(srv)
}}
"#
    ));
    let child = iniciar_server(&script);
    assert!(esperar_puerto(port, 8000));
    let resp = http_raw(port, "BADREQUEST\r\n\r\n");
    assert!(resp.contains("400"), "resp: {resp}");
    kill_child(child);
}

#[test]
fn ws3_http_431_demasiados_headers() {
    let _lock = test_lock();
    let port = 18107u16;
    let script = escribir_script(&format!(
        r#"
funcion main() {{
  sea srv = http_escuchar("127.0.0.1", {port})
  mostrar "ready"
  sea c = http_aceptar(srv, 8000)
  http_responder(c, 200, "", "ok-despues-431")
  http_cerrar_servidor(srv)
}}
"#
    ));
    let child = iniciar_server(&script);
    assert!(esperar_puerto(port, 8000));
    let mut req = String::from("GET / HTTP/1.1\r\nHost: localhost\r\n");
    for i in 0..120 {
        req.push_str(&format!("X-H{i}: v\r\n"));
    }
    req.push_str("\r\n");
    let resp = http_raw(port, &req);
    assert!(resp.contains("431"), "resp: {resp}");
    // server should survive and accept next good request
    std::thread::sleep(Duration::from_millis(200));
    let resp2 = http_raw(port, "GET / HTTP/1.1\r\nHost: localhost\r\n\r\n");
    assert!(resp2.contains("200"), "resp2: {resp2}");
    assert!(resp2.contains("ok-despues-431"), "resp2: {resp2}");
    kill_child(child);
}

#[test]
fn ws3_http_413_body_grande() {
    let _lock = test_lock();
    let port = 18108u16;
    let script = escribir_script(&format!(
        r#"
funcion main() {{
  sea srv = http_escuchar("127.0.0.1", {port})
  mostrar "ready"
  sea c = http_aceptar(srv, 5000)
  http_responder(c, 200, "", "no-deberia")
  http_cerrar_servidor(srv)
}}
"#
    ));
    let child = iniciar_server(&script);
    assert!(esperar_puerto(port, 8000));
    let req = format!(
        "POST / HTTP/1.1\r\nHost: localhost\r\nContent-Length: {}\r\n\r\nx",
        1024 * 1024 + 1
    );
    let resp = http_raw(port, &req);
    assert!(resp.contains("413"), "resp: {resp}");
    kill_child(child);
}

#[test]
fn ws3_http_414_uri_larga() {
    let _lock = test_lock();
    let port = 18109u16;
    let script = escribir_script(&format!(
        r#"
funcion main() {{
  sea srv = http_escuchar("127.0.0.1", {port})
  mostrar "ready"
  sea c = http_aceptar(srv, 5000)
  http_responder(c, 200, "", "no-deberia")
  http_cerrar_servidor(srv)
}}
"#
    ));
    let child = iniciar_server(&script);
    assert!(esperar_puerto(port, 8000));
    let long_path = "/".to_string() + &"a".repeat(9000);
    let req = format!("GET {} HTTP/1.1\r\nHost: localhost\r\n\r\n", long_path);
    let resp = http_raw(port, &req);
    assert!(resp.contains("414") || resp.contains("400"), "resp: {resp}");
    kill_child(child);
}

#[test]
fn ws3_http_501_chunked() {
    let _lock = test_lock();
    let port = 18110u16;
    let script = escribir_script(&format!(
        r#"
funcion main() {{
  sea srv = http_escuchar("127.0.0.1", {port})
  mostrar "ready"
  sea c = http_aceptar(srv, 5000)
  http_responder(c, 200, "", "no-deberia")
  http_cerrar_servidor(srv)
}}
"#
    ));
    let child = iniciar_server(&script);
    assert!(esperar_puerto(port, 8000));
    let req = "POST / HTTP/1.1\r\nHost: localhost\r\nTransfer-Encoding: chunked\r\n\r\n0\r\n\r\n";
    let resp = http_raw(port, req);
    assert!(resp.contains("501"), "resp: {resp}");
    kill_child(child);
}

#[test]
fn ws3_http_fuzz_resiliencia() {
    let _lock = test_lock();
    let port = 18111u16;
    let script = escribir_script(&format!(
        r#"
funcion main() {{
  sea srv = http_escuchar("127.0.0.1", {port})
  mostrar "ready"
  sea c = http_aceptar(srv, 10000)
  http_responder(c, 200, "", "ok-tras-fuzz")
  http_cerrar_servidor(srv)
}}
"#
    ));
    let child = iniciar_server(&script);
    assert!(esperar_puerto(port, 8000));
    // Enviar basura/random que no es HTTP válido
    for _ in 0..20 {
        if let Ok(mut s) = TcpStream::connect(format!("127.0.0.1:{port}")) {
            let _ = s.set_write_timeout(Some(Duration::from_millis(200)));
            let _ = s.write_all(b"\x00\x01\x02GARBAGE\r\n\r\n");
            let _ = s.flush();
            // drop
        }
    }
    std::thread::sleep(Duration::from_millis(300));
    let resp = http_raw(port, "GET / HTTP/1.1\r\nHost: localhost\r\n\r\n");
    assert!(resp.contains("200"), "resp: {resp}");
    assert!(resp.contains("ok-tras-fuzz"), "resp: {resp}");
    kill_child(child);
}

#[test]
fn ws3_http_carga_secuencial() {
    let _lock = test_lock();
    let port = 18112u16;
    let script = escribir_script(&format!(
        r#"
funcion main() {{
  sea srv = http_escuchar("127.0.0.1", {port})
  mostrar "ready"
  sea i = 0
  mientras i < 50 {{
    sea c = http_aceptar(srv, 5000)
    sea ruta = http_req_ruta(c)
    si ruta == "/ping" {{
      http_responder(c, 200, "", "pong")
    }} sino {{
      http_responder(c, 404, "", "nf")
    }}
    i = i + 1
  }}
  http_cerrar_servidor(srv)
}}
"#
    ));
    let child = iniciar_server(&script);
    assert!(esperar_puerto(port, 8000));
    for _ in 0..50 {
        let resp = http_raw(port, "GET /ping HTTP/1.1\r\nHost: localhost\r\n\r\n");
        assert!(
            resp.contains("200") && resp.contains("pong"),
            "resp: {resp}"
        );
    }
    kill_child(child);
}

#[test]
fn ws3_http_408_timeout_lectura() {
    let _lock = test_lock();
    let port = 18113u16;
    let script = escribir_script(&format!(
        r#"
funcion main() {{
  sea srv = http_escuchar("127.0.0.1", {port})
  mostrar "ready"
  sea c = http_aceptar(srv, 10000)
  http_responder(c, 200, "", "no-deberia")
  http_cerrar_servidor(srv)
}}
"#
    ));
    let child = iniciar_server(&script);
    assert!(esperar_puerto(port, 8000));
    let mut s = TcpStream::connect(format!("127.0.0.1:{port}")).unwrap();
    let _ = s.set_read_timeout(Some(Duration::from_secs(8)));
    // Enviar headers parciales y no completar \r\n\r\n
    let _ = s.write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\n");
    let _ = s.flush();
    let mut buf = Vec::new();
    let _ = s.read_to_end(&mut buf);
    let resp = String::from_utf8_lossy(&buf).to_string();
    assert!(resp.contains("408") || resp.contains("400"), "resp: {resp}");
    kill_child(child);
}

#[test]
fn ws3_http_concurrencia_tareas() {
    let _lock = test_lock();
    let port = 18114u16;
    let script = escribir_script(&format!(
        r#"
funcion manejar(conn) {{
  sea ruta = http_req_path(conn)
  si ruta == "/a" {{ http_responder(conn, 200, "", "A") }}
  sino {{ http_responder(conn, 200, "", "B") }}
  retornar nulo
}}
funcion main() {{
  sea srv = http_escuchar("127.0.0.1", {port})
  mostrar "ready"
  sea i = 0
  mientras i < 2 {{
    sea conn = http_aceptar(srv, 5000)
    iniciar_tarea("manejar", conn)
    i = i + 1
  }}
  sea j = 0
  mientras j < 200000 {{ j = j + 1 }}
  http_cerrar_servidor(srv)
}}
"#
    ));
    let child = iniciar_server(&script);
    assert!(esperar_puerto(port, 8000));
    // dos requests secuenciales (el server las despacha por tarea)
    let r1 = http_raw(port, "GET /a HTTP/1.1\r\nHost: localhost\r\n\r\n");
    let r2 = http_raw(port, "GET /b HTTP/1.1\r\nHost: localhost\r\n\r\n");
    assert!(r1.contains("200") && r1.contains("A"), "r1: {r1}");
    assert!(r2.contains("200") && r2.contains("B"), "r2: {r2}");
    kill_child(child);
}

#[test]
fn ws3_http_413_limite_configurable() {
    let _lock = test_lock();
    let port = 18115u16;
    let script = escribir_script(&format!(
        r#"
funcion main() {{
  sea srv = http_escuchar("127.0.0.1", {port})
  mostrar "ready"
  sea c = http_aceptar(srv, 5000, 10)
  http_responder(c, 200, "", "no-deberia")
  http_cerrar_servidor(srv)
}}
"#
    ));
    let child = iniciar_server(&script);
    assert!(esperar_puerto(port, 8000));
    let req =
        "POST / HTTP/1.1\r\nHost: localhost\r\nContent-Length: 20\r\n\r\n12345678901234567890";
    let resp = http_raw(port, req);
    assert!(resp.contains("413"), "resp: {resp}");
    kill_child(child);
}

#[test]
fn ws3_http_servir_pool() {
    let _lock = test_lock();
    let port = 18116u16;
    let script = escribir_script(&format!(
        r#"
funcion manejar(conn) {{
  sea ruta = http_req_path(conn)
  si ruta == "/hola" {{ http_responder(conn, 200, "", "ok") }}
  sino {{ http_responder(conn, 404, "", "nf") }}
  retornar nulo
}}
funcion main() {{
  sea srv = http_escuchar("127.0.0.1", {port})
  mostrar "ready"
  http_servir(srv, "manejar", 5000, 4)
}}
"#
    ));
    let child = iniciar_server(&script);
    assert!(esperar_puerto(port, 8000));
    let r1 = http_raw(port, "GET /hola HTTP/1.1\r\nHost: localhost\r\n\r\n");
    let r2 = http_raw(port, "GET /x HTTP/1.1\r\nHost: localhost\r\n\r\n");
    assert!(r1.contains("200") && r1.contains("ok"), "r1: {r1}");
    assert!(r2.contains("404") && r2.contains("nf"), "r2: {r2}");
    kill_child(child);
}

#[test]
fn ws3_http_connection_close() {
    let _lock = test_lock();
    let port = 18117u16;
    let script = escribir_script(&format!(
        r#"
funcion main() {{
  sea srv = http_escuchar("127.0.0.1", {port})
  mostrar "ready"
  sea c = http_aceptar(srv, 5000)
  http_responder(c, 200, "", "ok")
  http_cerrar_servidor(srv)
}}
"#
    ));
    let child = iniciar_server(&script);
    assert!(esperar_puerto(port, 8000));
    let resp = http_raw(
        port,
        "GET / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    );
    assert!(
        resp.to_lowercase().contains("connection: close"),
        "resp: {resp}"
    );
    assert!(resp.contains("200"), "resp: {resp}");
    kill_child(child);
}

#[test]
fn ws3_http_keep_alive_dos_requests() {
    let _lock = test_lock();
    let port = 18118u16;
    let script = escribir_script(&format!(
        r#"
funcion main() {{
  sea srv = http_escuchar("127.0.0.1", {port})
  mostrar "ready"
  sea c = http_aceptar(srv, 5000)
  http_responder(c, 200, "", "uno")
  sea ok = http_siguiente(c, 5000)
  si ok {{
    http_responder(c, 200, "", "dos")
  }}
  http_cerrar_servidor(srv)
}}
"#
    ));
    let child = iniciar_server(&script);
    assert!(esperar_puerto(port, 8000));
    use std::io::{Read, Write};
    let mut stream = std::net::TcpStream::connect(("127.0.0.1", port)).expect("connect");
    stream
        .set_read_timeout(Some(std::time::Duration::from_secs(5)))
        .ok();
    let req1 = b"GET /a HTTP/1.1\r\nHost: localhost\r\n\r\n";
    stream.write_all(req1).unwrap();
    stream.flush().unwrap();
    // leer primera respuesta
    let mut buf = vec![0u8; 4096];
    let mut resp = String::new();
    // leer hasta tener "uno"
    loop {
        let n = stream.read(&mut buf).unwrap_or(0);
        if n == 0 {
            break;
        }
        resp.push_str(&String::from_utf8_lossy(&buf[..n]));
        if resp.contains("uno") {
            break;
        }
    }
    assert!(
        resp.contains("200") && resp.contains("uno"),
        "resp1: {resp}"
    );
    assert!(
        resp.to_lowercase().contains("connection: keep-alive"),
        "resp1: {resp}"
    );
    // segunda request en misma conexión
    let req2 = b"GET /b HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n";
    stream.write_all(req2).unwrap();
    stream.flush().unwrap();
    let mut resp2 = String::new();
    loop {
        let n = stream.read(&mut buf).unwrap_or(0);
        if n == 0 {
            break;
        }
        resp2.push_str(&String::from_utf8_lossy(&buf[..n]));
        if resp2.contains("dos") {
            break;
        }
    }
    assert!(
        resp2.contains("200") && resp2.contains("dos"),
        "resp2: {resp2}"
    );
    kill_child(child);
}

#[test]
fn ws3_http_servir_keep_alive() {
    let _lock = test_lock();
    let port = 18119u16;
    let script = escribir_script(&format!(
        r#"
funcion manejar(conn) {{
  sea ruta = http_req_path(conn)
  http_responder(conn, 200, "", ruta)
  retornar nulo
}}
funcion main() {{
  sea srv = http_escuchar("127.0.0.1", {port})
  mostrar "ready"
  http_servir(srv, "manejar", 5000, 4)
}}
"#
    ));
    let child = iniciar_server(&script);
    assert!(esperar_puerto(port, 8000));
    use std::io::{Read, Write};
    let mut stream = std::net::TcpStream::connect(("127.0.0.1", port)).expect("connect");
    stream
        .set_read_timeout(Some(std::time::Duration::from_secs(5)))
        .ok();
    stream
        .write_all(b"GET /uno HTTP/1.1\r\nHost: localhost\r\n\r\n")
        .unwrap();
    stream.flush().unwrap();
    let mut buf = vec![0u8; 4096];
    let mut resp = String::new();
    loop {
        let n = stream.read(&mut buf).unwrap_or(0);
        if n == 0 {
            break;
        }
        resp.push_str(&String::from_utf8_lossy(&buf[..n]));
        if resp.contains("/uno") {
            break;
        }
    }
    assert!(resp.contains("/uno"), "resp1: {resp}");
    stream
        .write_all(b"GET /dos HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
        .unwrap();
    stream.flush().unwrap();
    let mut resp2 = String::new();
    loop {
        let n = stream.read(&mut buf).unwrap_or(0);
        if n == 0 {
            break;
        }
        resp2.push_str(&String::from_utf8_lossy(&buf[..n]));
        if resp2.contains("/dos") {
            break;
        }
    }
    assert!(resp2.contains("/dos"), "resp2: {resp2}");
    kill_child(child);
}

#[test]
fn ws3_http_parser_bytes_smoke() {
    let req = b"GET /hola?x=1 HTTP/1.1\r\nHost: localhost\r\nContent-Length: 2\r\n\r\nok";
    let (m, ruta, ver, headers, body) =
        basilisco::evaluador::http_parsear_request_bytes(req, 1024 * 1024).expect("parse");
    assert_eq!(m, "GET");
    assert_eq!(ruta, "/hola?x=1");
    assert_eq!(ver, "HTTP/1.1");
    assert!(
        headers
            .iter()
            .any(|(k, v)| k.eq_ignore_ascii_case("host") && v == "localhost")
    );
    assert_eq!(body, "ok");

    // basura no debe panicar
    for n in 0..128u8 {
        let buf = vec![n; 64];
        let _ = basilisco::evaluador::http_parsear_request_bytes(&buf, 1024);
    }
}

#[test]
fn ws3_http_streaming_chunked() {
    let _lock = test_lock();
    let port = 18120u16;
    let script = escribir_script(&format!(
        r#"
funcion main() {{
  sea srv = http_escuchar("127.0.0.1", {port})
  mostrar "ready"
  sea c = http_aceptar(srv, 5000)
  http_responder_inicio(c, 200, "text/plain; charset=utf-8")
  http_enviar_chunk(c, "hola ")
  http_enviar_chunk(c, "mundo")
  http_responder_fin(c)
  http_cerrar_servidor(srv)
}}
"#
    ));
    let child = iniciar_server(&script);
    assert!(esperar_puerto(port, 8000));
    let resp = http_raw(port, "GET / HTTP/1.1\r\nHost: localhost\r\n\r\n");
    assert!(resp.contains("200"), "resp: {resp}");
    assert!(
        resp.to_lowercase().contains("transfer-encoding: chunked"),
        "resp: {resp}"
    );
    assert!(
        resp.contains("hola ") && resp.contains("mundo"),
        "resp: {resp}"
    );
    kill_child(child);
}
