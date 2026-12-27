//! API mínima para ejecutar BASILISCO desde JavaScript (wasm32 + wasm-bindgen).
//!
//! Compilar con: `wasm-pack build --target web -- --features wasm-web`
//! (o equivalente con wasm-bindgen-cli).

#![cfg(all(target_arch = "wasm32", feature = "wasm-web"))]

use wasm_bindgen::prelude::*;

use crate::{ContextoSemantico, Lexer, Parser, hir, mir, vm};

fn escapar_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn json_result(resultado: Result<(String, String, String), (String, String)>) -> String {
    match resultado {
        Ok((salida_vm, valor, tipo)) => {
            let salida = crate::evaluador::tomar_salida_capturada();
            let salida_final = if salida.is_empty() { salida_vm } else { salida };
            format!(
                "{{\"ok\":true,\"salida\":\"{}\",\"resultado\":\"{}\",\"resultado_tipo\":\"{}\"}}",
                escapar_json(&salida_final),
                escapar_json(&valor),
                escapar_json(&tipo)
            )
        }
        Err((salida_vm, error)) => {
            let salida = crate::evaluador::tomar_salida_capturada();
            let salida_final = if salida.is_empty() { salida_vm } else { salida };
            format!(
                "{{\"ok\":false,\"salida\":\"{}\",\"error\":\"{}\"}}",
                escapar_json(&salida_final),
                escapar_json(&error)
            )
        }
    }
}

/// Ejecuta código fuente BASILISCO y devuelve JSON:
/// `{ "ok": true, "salida": "...", "resultado": "..." }` o
/// `{ "ok": false, "salida": "...", "error": "..." }`.
#[wasm_bindgen]
pub fn ejecutar_fuente(codigo: &str) -> String {
    crate::evaluador::iniciar_captura_salida();
    json_result(ejecutar_fuente_interno(codigo, "main", &[]))
}

/// Invoca una función sin argumentos de un programa BASILISCO.
/// Misma forma de respuesta JSON que `ejecutar_fuente`.
#[wasm_bindgen]
pub fn invocar_funcion(codigo: &str, nombre: &str) -> String {
    crate::evaluador::iniciar_captura_salida();
    json_result(ejecutar_fuente_interno(codigo, nombre, &[]))
}

/// Invoca una función con argumentos JSON simples.
/// `args_json` debe ser un arreglo JSON, ej: `[1, "hola", true]`.
#[wasm_bindgen]
pub fn invocar_funcion_con_args(codigo: &str, nombre: &str, args_json: &str) -> String {
    crate::evaluador::iniciar_captura_salida();
    let args = match parsear_args_json(args_json) {
        Ok(a) => a,
        Err(e) => return json_result(Err((String::new(), e))),
    };
    json_result(ejecutar_fuente_interno(codigo, nombre, &args))
}

fn parsear_args_json(args_json: &str) -> Result<Vec<crate::Valor>, String> {
    let v: serde_json::Value =
        serde_json::from_str(args_json).map_err(|e| format!("args_json inválido: {e}"))?;
    let arr = v
        .as_array()
        .ok_or_else(|| "args_json debe ser un arreglo JSON".to_string())?;
    arr.iter().map(json_a_valor).collect()
}

fn json_a_valor(v: &serde_json::Value) -> Result<crate::Valor, String> {
    match v {
        serde_json::Value::Null => Ok(crate::Valor::Nulo),
        serde_json::Value::Bool(b) => Ok(crate::Valor::Logico(*b)),
        serde_json::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Ok(crate::Valor::Entero(i))
            } else if let Some(f) = n.as_f64() {
                Ok(crate::Valor::Real(f))
            } else {
                Err("número JSON no soportado".to_string())
            }
        }
        serde_json::Value::String(s) => Ok(crate::Valor::Texto(s.clone())),
        serde_json::Value::Array(items) => {
            let mut out = Vec::new();
            for item in items {
                out.push(json_a_valor(item)?);
            }
            Ok(crate::Valor::Lista(out))
        }
        serde_json::Value::Object(_) => {
            Err("objeto JSON no soportado como arg directo (usa texto/json)".to_string())
        }
    }
}

fn ejecutar_fuente_interno(
    codigo: &str,
    nombre_funcion: &str,
    args: &[crate::Valor],
) -> Result<(String, String, String), (String, String)> {
    let tokens = Lexer::nuevo(codigo)
        .tokenizar()
        .map_err(|e| (String::new(), e.to_string()))?;
    let programa = Parser::nuevo(tokens)
        .parsear_programa()
        .map_err(|e| (String::new(), e.to_string()))?;
    let mut ctx = ContextoSemantico::nuevo();
    let diags = ctx.analizar_programa(&programa);
    if !diags.is_empty() {
        let msgs: Vec<String> = diags.iter().map(|d| d.to_string()).collect();
        return Err((String::new(), msgs.join("\n")));
    }
    let tir =
        hir::lower_programa(&programa, &ctx).map_err(|e| (String::new(), format!("{:?}", e)))?;
    let programa_mir = mir::lower_programa(&tir);
    let mut maquina = vm::MaquinaVirtual::nuevo(programa_mir);
    maquina.registrar_stdlib();
    let idx = maquina.indice_de(nombre_funcion).ok_or_else(|| {
        (
            maquina.salida().join(""),
            format!("no se encontró función {nombre_funcion}"),
        )
    })?;
    let valor = maquina
        .ejecutar_indice(idx, args)
        .map_err(|e| (maquina.salida().join(""), e.to_string()))?;
    let salida_vm = maquina.salida().join("");
    Ok(match valor {
        Some(v) => (salida_vm, v.to_string(), v.nombre_tipo().to_string()),
        None => (salida_vm, "nulo".to_string(), "nulo".to_string()),
    })
}

/// Versión async (Promise) para integración JS moderna.
#[wasm_bindgen]
pub async fn ejecutar_fuente_async(codigo: String) -> String {
    ejecutar_fuente(&codigo)
}

/// Versión async (Promise) para invocar función por nombre.
#[wasm_bindgen]
pub async fn invocar_funcion_async(codigo: String, nombre: String) -> String {
    invocar_funcion(&codigo, &nombre)
}

/// Versión async (Promise) para invocar función con args JSON.
#[wasm_bindgen]
pub async fn invocar_funcion_con_args_async(
    codigo: String,
    nombre: String,
    args_json: String,
) -> String {
    invocar_funcion_con_args(&codigo, &nombre, &args_json)
}

/// Versión del runtime BASILISCO (crate).
#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
