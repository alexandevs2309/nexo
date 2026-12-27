//! Puente FFI (ABI C), compartido por evaluador (Tree-Walk) y VM.
//!
//! Carga bibliotecas dinámicas, resuelve símbolos y los invoca con `libffi`.
//! Los errores se devuelven tipados (`CausaFfi`) para que cada motor los
//! integre en su sistema de diagnósticos.

use std::collections::HashMap;
use std::fmt;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::LazyLock;
use std::sync::atomic::AtomicI64;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

#[cfg(not(target_arch = "wasm32"))]
use libloading::Library;
#[cfg(not(target_arch = "wasm32"))]
use std::ffi::{CStr, CString, c_char, c_void};
#[cfg(not(target_arch = "wasm32"))]
use std::panic::{AssertUnwindSafe, catch_unwind};

#[cfg(not(target_arch = "wasm32"))]
use crate::valor::FACTOR_ESCALA;
use crate::valor::Valor;

/// Causa tipada de error FFI. Cada variante tiene código de diagnóstico estable.
#[derive(Debug, Clone, PartialEq)]
pub enum CausaFfi {
    BibliotecaNoEncontrada {
        ruta: String,
        detalle: String,
    },
    BibliotecaNoCargable {
        ruta: String,
        detalle: String,
    },
    SimboloNoEncontrado {
        simbolo: String,
        detalle: String,
    },
    IdBibliotecaInvalido {
        id: i64,
    },
    BibliotecaDescargada {
        id: i64,
    },
    FirmaInvalida {
        detalle: String,
    },
    AridadIncompatible {
        esperado: usize,
        obtenido: usize,
    },
    TipoArgumentoIncompatible {
        indice: usize,
        obtenido: String,
        detalle: String,
    },
    ConversionFueraDeRango {
        detalle: String,
    },
    ResultadoIncompatible {
        detalle: String,
    },
    ErrorInvocacion {
        detalle: String,
    },
    EstadoRecursoInvalido {
        detalle: String,
    },
    Memoria {
        detalle: String,
    },
    NoSoportadoEnBackend {
        backend: String,
        detalle: String,
    },
}

impl CausaFfi {
    pub fn codigo(&self) -> &'static str {
        match self {
            Self::BibliotecaNoEncontrada { .. } => "E1070",
            Self::BibliotecaNoCargable { .. } => "E1071",
            Self::SimboloNoEncontrado { .. } => "E1072",
            Self::IdBibliotecaInvalido { .. } => "E1073",
            Self::BibliotecaDescargada { .. } => "E1074",
            Self::FirmaInvalida { .. } => "E1075",
            Self::AridadIncompatible { .. } => "E1076",
            Self::TipoArgumentoIncompatible { .. } => "E1077",
            Self::ConversionFueraDeRango { .. } => "E1078",
            Self::ResultadoIncompatible { .. } => "E1079",
            Self::ErrorInvocacion { .. } => "E1080",
            Self::EstadoRecursoInvalido { .. } => "E1081",
            Self::Memoria { .. } => "E1082",
            Self::NoSoportadoEnBackend { .. } => "E1099",
        }
    }
}

impl fmt::Display for CausaFfi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BibliotecaNoEncontrada { ruta, detalle } => {
                write!(f, "biblioteca FFI no encontrada '{ruta}': {detalle}")
            }
            Self::BibliotecaNoCargable { ruta, detalle } => {
                write!(f, "biblioteca FFI no cargable '{ruta}': {detalle}")
            }
            Self::SimboloNoEncontrado { simbolo, detalle } => {
                write!(f, "símbolo FFI '{simbolo}' no encontrado: {detalle}")
            }
            Self::IdBibliotecaInvalido { id } => {
                write!(f, "id de biblioteca FFI inválido: {id}")
            }
            Self::BibliotecaDescargada { id } => {
                write!(f, "biblioteca FFI descargada: id {id}")
            }
            Self::FirmaInvalida { detalle } => write!(f, "firma FFI inválida: {detalle}"),
            Self::AridadIncompatible { esperado, obtenido } => write!(
                f,
                "aridad FFI incompatible: esperado {esperado}, obtenido {obtenido}"
            ),
            Self::TipoArgumentoIncompatible {
                indice,
                obtenido,
                detalle,
            } => write!(
                f,
                "argumento FFI {indice} de tipo '{obtenido}' incompatible: {detalle}"
            ),
            Self::ConversionFueraDeRango { detalle } => {
                write!(f, "conversión FFI fuera de rango: {detalle}")
            }
            Self::ResultadoIncompatible { detalle } => {
                write!(f, "resultado FFI incompatible: {detalle}")
            }
            Self::ErrorInvocacion { detalle } => write!(f, "error de invocación FFI: {detalle}"),
            Self::EstadoRecursoInvalido { detalle } => {
                write!(f, "estado de recurso FFI inválido: {detalle}")
            }
            Self::Memoria { detalle } => write!(f, "error de memoria FFI: {detalle}"),
            Self::NoSoportadoEnBackend { backend, detalle } => {
                write!(f, "FFI no soportado en backend {backend}: {detalle}")
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
type BibliotecaNativa = Library;
#[cfg(target_arch = "wasm32")]
type BibliotecaNativa = ();

/// Bibliotecas dinámicas cargadas, por id.
#[cfg(not(target_arch = "wasm32"))]
static LIBRERIAS_FFI: LazyLock<Mutex<HashMap<i64, Arc<BibliotecaNativa>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// Generador de ids de biblioteca.
#[cfg(not(target_arch = "wasm32"))]
static SIGUIENTE_ID_FFI: AtomicI64 = AtomicI64::new(0);

#[cfg(not(target_arch = "wasm32"))]
fn clasificar_error_carga(ruta: &str, e: impl fmt::Display) -> CausaFfi {
    let detalle = e.to_string();
    let lower = detalle.to_lowercase();
    if lower.contains("no such file")
        || lower.contains("not found")
        || lower.contains("no existe")
        || lower.contains("cannot open shared object file")
    {
        CausaFfi::BibliotecaNoEncontrada {
            ruta: ruta.to_string(),
            detalle,
        }
    } else {
        CausaFfi::BibliotecaNoCargable {
            ruta: ruta.to_string(),
            detalle,
        }
    }
}

/// Carga una biblioteca dinámica en un registro específico y devuelve su id.
#[cfg(not(target_arch = "wasm32"))]
pub fn cargar_libreria_con_registro(
    ruta: &str,
    registros: &Mutex<HashMap<i64, Arc<BibliotecaNativa>>>,
    siguiente_id: &AtomicI64,
) -> Result<i64, CausaFfi> {
    let libreria =
        unsafe { libloading::Library::new(ruta) }.map_err(|e| clasificar_error_carga(ruta, e))?;
    let id = siguiente_id.fetch_add(1, Ordering::SeqCst);
    registros
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(id, Arc::new(libreria));
    Ok(id)
}

#[cfg(target_arch = "wasm32")]
pub fn cargar_libreria_con_registro(
    _ruta: &str,
    _registros: &Mutex<HashMap<i64, Arc<BibliotecaNativa>>>,
    _siguiente_id: &AtomicI64,
) -> Result<i64, CausaFfi> {
    Err(CausaFfi::NoSoportadoEnBackend {
        backend: "wasm32".to_string(),
        detalle: "FFI C (cargar_ffi) no está disponible en backend wasm32".to_string(),
    })
}

/// Carga una biblioteca dinámica en el registro global y devuelve su id.
#[cfg(not(target_arch = "wasm32"))]
pub fn cargar_libreria(ruta: &str) -> Result<i64, CausaFfi> {
    cargar_libreria_con_registro(ruta, &LIBRERIAS_FFI, &SIGUIENTE_ID_FFI)
}

#[cfg(target_arch = "wasm32")]
pub fn cargar_libreria(_ruta: &str) -> Result<i64, CausaFfi> {
    Err(CausaFfi::NoSoportadoEnBackend {
        backend: "wasm32".to_string(),
        detalle: "FFI C (cargar_ffi) no está disponible en backend wasm32".to_string(),
    })
}

/// Descarga una biblioteca cargada por id de un registro específico.
#[cfg(not(target_arch = "wasm32"))]
pub fn descargar_libreria_con_registro(
    id: i64,
    registros: &Mutex<HashMap<i64, Arc<BibliotecaNativa>>>,
) -> Result<(), CausaFfi> {
    registros
        .lock()
        .unwrap()
        .remove(&id)
        .map(|_| ())
        .ok_or(CausaFfi::IdBibliotecaInvalido { id })
}

#[cfg(target_arch = "wasm32")]
pub fn descargar_libreria_con_registro(
    _id: i64,
    _registros: &Mutex<HashMap<i64, Arc<BibliotecaNativa>>>,
) -> Result<(), CausaFfi> {
    Err(CausaFfi::NoSoportadoEnBackend {
        backend: "wasm32".to_string(),
        detalle: "FFI C (descargar_ffi) no está disponible en backend wasm32".to_string(),
    })
}

/// Descarga una biblioteca cargada por id del registro global.
#[cfg(not(target_arch = "wasm32"))]
pub fn descargar_libreria(id: i64) -> Result<(), CausaFfi> {
    descargar_libreria_con_registro(id, &LIBRERIAS_FFI)
}

#[cfg(target_arch = "wasm32")]
pub fn descargar_libreria(_id: i64) -> Result<(), CausaFfi> {
    Err(CausaFfi::NoSoportadoEnBackend {
        backend: "wasm32".to_string(),
        detalle: "FFI C (descargar_ffi) no está disponible en backend wasm32".to_string(),
    })
}

/// Invoca un símbolo de una biblioteca cargada en un registro específico.
#[cfg(not(target_arch = "wasm32"))]
pub fn llamar_funcion_con_registro(
    id: i64,
    simbolo: &str,
    argumentos: &[Valor],
    retorno: &str,
    registros: &Mutex<HashMap<i64, Arc<BibliotecaNativa>>>,
) -> Result<Valor, CausaFfi> {
    let libreria = registros
        .lock()
        .unwrap()
        .get(&id)
        .cloned()
        .ok_or(CausaFfi::BibliotecaDescargada { id })?;

    let simbolo_bytes = CString::new(simbolo).map_err(|_| CausaFfi::SimboloNoEncontrado {
        simbolo: simbolo.to_string(),
        detalle: "el nombre del símbolo contiene byte NUL".to_string(),
    })?;
    let simbolo_ffi = unsafe { libreria.get::<*mut c_void>(simbolo_bytes.as_bytes_with_nul()) }
        .map_err(|e| CausaFfi::SimboloNoEncontrado {
            simbolo: simbolo.to_string(),
            detalle: e.to_string(),
        })?;
    let funcion_ptr = *simbolo_ffi;

    let mut tipos_args = Vec::with_capacity(argumentos.len());
    let mut valores_i64: Vec<i64> = Vec::with_capacity(argumentos.len());
    let mut valores_f64: Vec<f64> = Vec::with_capacity(argumentos.len());
    let mut valores_texto: Vec<CString> = Vec::with_capacity(argumentos.len());

    for (i, a) in argumentos.iter().enumerate() {
        match a {
            Valor::Entero(v) => {
                tipos_args.push(libffi::middle::Type::i64());
                valores_i64.push(*v);
            }
            Valor::Real(v) => {
                tipos_args.push(libffi::middle::Type::f64());
                valores_f64.push(*v);
            }
            Valor::Decimal(v) => {
                tipos_args.push(libffi::middle::Type::f64());
                valores_f64.push(*v as f64 / FACTOR_ESCALA as f64);
            }
            Valor::Texto(s) => match CString::new(s.clone()) {
                Ok(c) => {
                    tipos_args.push(libffi::middle::Type::pointer());
                    valores_texto.push(c);
                }
                Err(e) => {
                    return Err(CausaFfi::TipoArgumentoIncompatible {
                        indice: i + 1,
                        obtenido: "texto".to_string(),
                        detalle: format!("texto con byte NUL interno ({e})"),
                    });
                }
            },
            otro => {
                return Err(CausaFfi::TipoArgumentoIncompatible {
                    indice: i + 1,
                    obtenido: otro.nombre_tipo().to_string(),
                    detalle: "ABI C admite: entero, real, decimal, texto".to_string(),
                });
            }
        }
    }

    let textos_ptr: Vec<*const c_char> = valores_texto.iter().map(|c| c.as_ptr()).collect();
    let mut args_c: Vec<libffi::middle::Arg> = Vec::with_capacity(argumentos.len());
    let mut idx_i64 = 0usize;
    let mut idx_f64 = 0usize;
    let mut idx_texto = 0usize;
    for a in argumentos {
        match a {
            Valor::Entero(_) => {
                args_c.push(libffi::middle::arg(&valores_i64[idx_i64]));
                idx_i64 += 1;
            }
            Valor::Real(_) | Valor::Decimal(_) => {
                args_c.push(libffi::middle::arg(&valores_f64[idx_f64]));
                idx_f64 += 1;
            }
            Valor::Texto(_) => {
                args_c.push(libffi::middle::arg(&textos_ptr[idx_texto]));
                idx_texto += 1;
            }
            _ => unreachable!("tipos no aceptados rechazados antes"),
        }
    }

    let resultado = match retorno {
        "entero" | "logico" => {
            let cif = libffi::middle::Cif::new(tipos_args.clone(), libffi::middle::Type::i64());
            let r = catch_unwind(AssertUnwindSafe(|| unsafe {
                cif.call::<i64>(libffi::low::CodePtr::from_ptr(funcion_ptr), &args_c)
            }))
            .map_err(|_| CausaFfi::ErrorInvocacion {
                detalle: "pánico no controlado en frontera FFI".to_string(),
            })?;
            if retorno == "logico" {
                Valor::Logico(r != 0)
            } else {
                Valor::Entero(r)
            }
        }
        "real" => {
            let cif = libffi::middle::Cif::new(tipos_args.clone(), libffi::middle::Type::f64());
            {
                let r = catch_unwind(AssertUnwindSafe(|| unsafe {
                    cif.call::<f64>(libffi::low::CodePtr::from_ptr(funcion_ptr), &args_c)
                }))
                .map_err(|_| CausaFfi::ErrorInvocacion {
                    detalle: "pánico no controlado en frontera FFI".to_string(),
                })?;
                Valor::Real(r)
            }
        }
        "decimal" => {
            let cif = libffi::middle::Cif::new(tipos_args.clone(), libffi::middle::Type::f64());
            let r = catch_unwind(AssertUnwindSafe(|| unsafe {
                cif.call::<f64>(libffi::low::CodePtr::from_ptr(funcion_ptr), &args_c)
            }))
            .map_err(|_| CausaFfi::ErrorInvocacion {
                detalle: "pánico no controlado en frontera FFI".to_string(),
            })?;
            if !r.is_finite() {
                return Err(CausaFfi::ConversionFueraDeRango {
                    detalle: "el resultado no es representable en 'decimal'".to_string(),
                });
            }
            let escalado = r * FACTOR_ESCALA as f64;
            if escalado.abs() >= i128::MAX as f64 {
                return Err(CausaFfi::ConversionFueraDeRango {
                    detalle: "el resultado se desborda en 'decimal'".to_string(),
                });
            }
            Valor::Decimal(escalado as i128)
        }
        "texto" => {
            let cif = libffi::middle::Cif::new(tipos_args.clone(), libffi::middle::Type::pointer());
            let ptr = catch_unwind(AssertUnwindSafe(|| unsafe {
                cif.call::<*const c_char>(libffi::low::CodePtr::from_ptr(funcion_ptr), &args_c)
            }))
            .map_err(|_| CausaFfi::ErrorInvocacion {
                detalle: "pánico no controlado en frontera FFI".to_string(),
            })?;
            if ptr.is_null() {
                return Err(CausaFfi::ResultadoIncompatible {
                    detalle: "la función devolvió un puntero nulo con retorno 'texto'".to_string(),
                });
            }
            let texto = unsafe { CStr::from_ptr(ptr) }
                .to_string_lossy()
                .into_owned();
            Valor::Texto(texto)
        }
        "nulo" | "vacío" => {
            let cif = libffi::middle::Cif::new(tipos_args.clone(), libffi::middle::Type::void());
            catch_unwind(AssertUnwindSafe(|| unsafe {
                cif.call::<()>(libffi::low::CodePtr::from_ptr(funcion_ptr), &args_c)
            }))
            .map_err(|_| CausaFfi::ErrorInvocacion {
                detalle: "pánico no controlado en frontera FFI".to_string(),
            })?;
            Valor::Nulo
        }
        otro => {
            return Err(CausaFfi::FirmaInvalida {
                detalle: format!(
                    "tipo de retorno '{otro}' no aceptado (aceptados: entero, logico, real, decimal, texto, nulo)"
                ),
            });
        }
    };
    Ok(resultado)
}

#[cfg(target_arch = "wasm32")]
pub fn llamar_funcion_con_registro(
    _id: i64,
    _simbolo: &str,
    _argumentos: &[Valor],
    _retorno: &str,
    _registros: &Mutex<HashMap<i64, Arc<BibliotecaNativa>>>,
) -> Result<Valor, CausaFfi> {
    Err(CausaFfi::NoSoportadoEnBackend {
        backend: "wasm32".to_string(),
        detalle: "FFI C (llamar_ffi) no está disponible en backend wasm32".to_string(),
    })
}

/// Invoca un símbolo de una biblioteca cargada en el registro global.
#[cfg(not(target_arch = "wasm32"))]
pub fn llamar_funcion(
    id: i64,
    simbolo: &str,
    argumentos: &[Valor],
    retorno: &str,
) -> Result<Valor, CausaFfi> {
    llamar_funcion_con_registro(id, simbolo, argumentos, retorno, &LIBRERIAS_FFI)
}

#[cfg(target_arch = "wasm32")]
pub fn llamar_funcion(
    _id: i64,
    _simbolo: &str,
    _argumentos: &[Valor],
    _retorno: &str,
) -> Result<Valor, CausaFfi> {
    Err(CausaFfi::NoSoportadoEnBackend {
        backend: "wasm32".to_string(),
        detalle: "FFI C (llamar_ffi) no está disponible en backend wasm32".to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_no_soportado_backend_codigo_y_mensaje() {
        let e = CausaFfi::NoSoportadoEnBackend {
            backend: "wasm32".to_string(),
            detalle: "FFI C no disponible".to_string(),
        };
        assert_eq!(e.codigo(), "E1099");
        let msg = e.to_string();
        assert!(msg.contains("wasm32"));
        assert!(msg.contains("no soportado") || msg.contains("No soportado"));
    }

    #[cfg(target_arch = "wasm32")]
    #[test]
    fn cargar_ffi_rechazado_en_wasm() {
        let r = cargar_libreria("libc.so.6");
        assert!(matches!(r, Err(CausaFfi::NoSoportadoEnBackend { .. })));
    }

    #[cfg(target_arch = "wasm32")]
    #[test]
    fn llamar_ffi_rechazado_en_wasm() {
        let r = llamar_funcion(0, "x", &[], "entero");
        assert!(matches!(r, Err(CausaFfi::NoSoportadoEnBackend { .. })));
    }

    #[cfg(target_arch = "wasm32")]
    #[test]
    fn descargar_ffi_rechazado_en_wasm() {
        let r = descargar_libreria(0);
        assert!(matches!(r, Err(CausaFfi::NoSoportadoEnBackend { .. })));
    }
}
