//! Cliente HTTP mínimo, compartido por el evaluador y la VM.
//!
//! En targets no-wasm usa `ureq`. En wasm32 devuelve error controlado
//! (sin soporte de red nativo en este backend).

use crate::valor::Valor;

/// `GET url` → cuerpo de la respuesta como texto.
#[cfg(not(target_arch = "wasm32"))]
pub fn http_get(url: &str) -> Result<Valor, String> {
    let body = ureq::get(url)
        .call()
        .map_err(|e| format!("http GET '{url}': {e}"))?
        .body_mut()
        .read_to_string()
        .map_err(|e| format!("http GET '{url}': {e}"))?;
    Ok(Valor::Texto(body))
}

/// `POST url` con `cuerpo` → cuerpo de la respuesta como texto.
#[cfg(not(target_arch = "wasm32"))]
pub fn http_post(url: &str, cuerpo: &str) -> Result<Valor, String> {
    let body = ureq::post(url)
        .send(cuerpo)
        .map_err(|e| format!("http POST '{url}': {e}"))?
        .body_mut()
        .read_to_string()
        .map_err(|e| format!("http POST '{url}': {e}"))?;
    Ok(Valor::Texto(body))
}

/// `GET url` → error controlado en wasm.
#[cfg(target_arch = "wasm32")]
pub fn http_get(url: &str) -> Result<Valor, String> {
    Err(format!(
        "http GET '{url}': no disponible en backend wasm32 (sin soporte de red nativo)"
    ))
}

/// `POST url` → error controlado en wasm.
#[cfg(target_arch = "wasm32")]
pub fn http_post(url: &str, _cuerpo: &str) -> Result<Valor, String> {
    Err(format!(
        "http POST '{url}': no disponible en backend wasm32 (sin soporte de red nativo)"
    ))
}
