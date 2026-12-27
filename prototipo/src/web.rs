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

/// Ejecuta código fuente BASILISCO y devuelve JSON:
/// `{ "ok": true, "salida": "...", "resultado": "..." }` o
/// `{ "ok": false, "salida": "...", "error": "..." }`.
#[wasm_bindgen]
pub fn ejecutar_fuente(codigo: &str) -> String {
    crate::evaluador::iniciar_captura_salida();
    let resultado = ejecutar_fuente_interno(codigo);
    let salida = crate::evaluador::tomar_salida_capturada();
    match resultado {
        Ok((salida_vm, valor)) => {
            let salida_final = if salida.is_empty() { salida_vm } else { salida };
            format!(
                "{{\"ok\":true,\"salida\":\"{}\",\"resultado\":\"{}\"}}",
                escapar_json(&salida_final),
                escapar_json(&valor)
            )
        }
        Err((salida_vm, error)) => {
            let salida_final = if salida.is_empty() { salida_vm } else { salida };
            format!(
                "{{\"ok\":false,\"salida\":\"{}\",\"error\":\"{}\"}}",
                escapar_json(&salida_final),
                escapar_json(&error)
            )
        }
    }
}

fn ejecutar_fuente_interno(codigo: &str) -> Result<(String, String), (String, String)> {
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
    let idx = maquina.indice_de("main").ok_or_else(|| {
        (
            maquina.salida().join(""),
            "no se encontró función main".to_string(),
        )
    })?;
    let valor = maquina
        .ejecutar_indice(idx, &[])
        .map_err(|e| (maquina.salida().join(""), e.to_string()))?;
    let salida_vm = maquina.salida().join("");
    Ok((
        salida_vm,
        match valor {
            Some(v) => v.to_string(),
            None => "nulo".to_string(),
        },
    ))
}

/// Versión del runtime BASILISCO (crate).
#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
