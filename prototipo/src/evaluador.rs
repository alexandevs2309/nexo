//! Evaluador del prototipo de BASILISCO.
//!
//! Semántica numérica normativa (ADR-0005, aprobado):
//! - Tres tipos: `entero` (i64), `decimal` (DECIMAL(28,9)), `real` (f64).
//! - Desbordamiento entero = error; división por cero = error en los tres tipos.
//! - `%` de enteros = resto truncado, signo del dividendo; `i64::MIN % -1` = 0.
//! - Decimal: redondeo half-even, exceso de precisión redondea, exceso de rango = error.
//! - Conversiones: solo implícitas sin pérdida (`entero→decimal`, `entero→real`).

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::BufRead;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Arc, Condvar, LazyLock, Mutex};
#[cfg(not(target_arch = "wasm32"))]
use std::thread;
use std::time::Duration;

#[cfg(not(target_arch = "wasm32"))]
use libloading::Library;
#[cfg(target_arch = "wasm32")]
type Library = ();

use crate::cargador::{CargadorModulos, SimbodoExportado};
use crate::parser::{Expresion, Sentencia, TipoAnotacion};
use crate::valor::{FACTOR_ESCALA, MotivoAritmetico, Valor};
use crate::{Lexer, Parser};

/// Causa tipada de un error de ejecución (ADR-0005 §1.6 y ADR-0006 §1.5, ampliada ADR-0007).
#[derive(Debug, Clone, PartialEq)]
pub enum CausaError {
    /// Motivo aritmético o de tipos del sistema numérico (ADR-0005).
    Aritmetica(MotivoAritmetico),
    /// Referencia o asignación a un nombre no declarado (ADR-0006).
    VariableNoDefinida(String),
    /// `sea nombre` repetido en el mismo ámbito (ADR-0006).
    DeclaracionDuplicada(String),
    /// Asignación con un tipo distinto al declarado y sin conversión implícita.
    AsignacionIncompatible { esperado: String, obtenido: String },
    /// Reasignación de una variable inmutable (`dato`/`const`).
    ReasignacionInmutable { nombre: String },
    /// Condición de `si`/`mientras` no es `lógico` (ADR-0007).
    CondicionNoLogica { obtenido: &'static str },
    /// Operando de `no`/`y`/`o` no es `lógico` (ADR-0007).
    OperandoNoLogico {
        operador: &'static str,
        obtenido: &'static str,
    },
    /// Comparación con tipos incompatibles sin conversión implícita aprobada (ADR-0007).
    TiposIncompatibles {
        izquierdo: &'static str,
        derecho: &'static str,
    },
    /// Se superó el límite de iteraciones de un `mientras` (protección frente a bucles
    /// infinitos; ADR-0007 §1.5).
    LimiteIteraciones { limite: usize },
    /// Número incorrecto de argumentos en una llamada (ADR-0008).
    FirmaInvalida {
        funcion: String,
        esperado: usize,
        obtenido: usize,
    },
    /// Se usa el resultado de una función que no ejecuta `retornar` (ADR-0008).
    RetornoAusente { funcion: String },
    /// Tipo de retorno incompatible con el fijado en la primera llamada (ADR-0008).
    TipoDeRetornoIncompatible {
        esperado: &'static str,
        obtenido: &'static str,
    },
    /// `retornar` usado fuera de una función (nivel superior).
    RetornarFueraDeBloque,
    /// Argumento de tipo incompatible en llamada tipada (ADR-0011 §4.3).
    TipoParametroIncompatible {
        funcion: String,
        parametro: String,
        esperado: String,
        obtenido: String,
    },
    /// Retorno incompatible con el tipo anotado (ADR-0011 §4.3).
    RetornoIncompatibleConAnotacion {
        funcion: String,
        esperado: String,
        obtenido: String,
    },
    /// Señal interna: `romper` dentro de ciclo (ADR-0012). Interceptada por ciclos.
    SenalRomper,
    /// Señal interna: `continuar` dentro de ciclo (ADR-0012). Interceptada por ciclos.
    SenalContinuar,
    /// Iteración sobre valor que no es colección ni rango (ADR-0012 §4.4).
    IteracionSobreNoColeccion { obtenido: &'static str },
    /// Extremos del rango no son enteros (ADR-0012 §4.4).
    RangoTipoInvalido { obtenido: &'static str },
    /// Modificación de colección durante iteración (ADR-0012 §4.2).
    ModificacionDuranteIteracion { variable: String },
    /// Nombre reservado de función integrada (ADR-0013 §3.1).
    NombreReservado { nombre: String },
    /// Entrada inválida desde stdin (ADR-0013 §3.2).
    EntradaInvalida { esperado: String, obtenido: String },
    /// Archivo no encontrado (ADR-0013 §3.7).
    ArchivoNoEncontrado { ruta: String },
    /// Permisos denegados (ADR-0013 §3.7).
    PermisosDenegados { ruta: String },
    /// Error genérico de archivo (ADR-0013 §3.7).
    ErrorDeArchivo { ruta: String, detalle: String },
    /// Operación sobre archivo ya cerrado (ADR-0013 §3.7).
    ArchivoYaCerrado,
    /// Índice de texto fuera de rango (ADR-0013 §3.7).
    IndiceTextoFueraDeRango { indice: i64, longitud: usize },
    /// Índice fuera de rango en colección (C4.2a).
    IndiceFueraDeRango { indice: i64, tamano: usize },
    /// Error de parseo/serialización JSON (C4.2b).
    ErrorJson { detalle: String },
    /// Conversión de texto a número fallida (ADR-0013 §3.7).
    ConversionTextoInvalida { valor: String, esperado: String },
    /// Separador vacío en `dividir` (ADR-0013 §3.7).
    SeparadorVacio,
    /// Módulo no encontrado (ADR-0017 D12).
    ModuloNoEncontrado { ruta: String },
    /// Ciclo de importación detectado (ADR-0017 D12).
    CicloDeImportacion { cadena: Vec<String> },
    /// Símbodo privado (ADR-0017 D12).
    SimbodoPrivado { nombre: String, modulo: String },
    /// Símbodo no exportado (ADR-0017 D12).
    SimbodoNoExportado { nombre: String, modulo: String },
    /// Importación duplicada (ADR-0017 D12).
    ImportacionDuplicada { nombre: String, modulo: String },
    /// Ruta no permitida (fuera de la raíz del proyecto o absoluta) (ADR-0017 D12).
    RutaNoPermitida { ruta: String },
    /// Extensión no soportada en importación (ADR-0017 D12).
    ExtensionNoSoportada { extension: String },
    /// Importaciones no disponibles (sin cargador configurado) (ADR-0017 D12).
    ImportacionesNoDisponibles,
    /// Sentencia no permitida en el nivel superior de un módulo (ADR-0017 D4).
    SentenciaNoPermitidaEnModulo { sentencia: String },
    /// Error al cargar una biblioteca dinámica (FFI básico).
    FFIInvalido { causa: crate::ffi::CausaFfi },
    /// Operación no soportada en el motor/ruta actual (Fase 08, etc.).
    NoSoportado { mensaje: String },
    /// Error de red/HTTP (D2-A).
    ErrorDeRed { url: String, detalle: String },
    /// Tarea inexistente (D2-A).
    TareaInexistente { id: usize },
    /// Tarea ya esperada (D2-A).
    TareaYaEsperada { id: usize },
    /// Tarea falló por error/pánico (D2-A).
    TareaFallida { id: usize, detalle: String },
    /// Función no encontrada para iniciar tarea (D2-A).
    TareaFuncionNoEncontrada { nombre: String },
    /// Tarea cancelada mediante `cancelar_tarea` (Fase 10.1).
    TareaCancelada { id: usize },
    /// Canal inexistente (D2-A).
    CanalInexistente { id: usize },
    /// Canal cerrado (D2-A).
    CanalCerrado { id: usize },
    /// Canal cerrado y vacío (D2-A).
    CanalCerradoVacio { id: usize },
    /// Operación superó el tiempo de espera (Fase 10.1).
    TiempoAgotado { detalle: String },

    // ===== G2.2/G3: semántica de genéricos =====
    /// Llamada a función genérica sin argumentos de tipo explícitos (inferencia no disponible).
    /// (G2.2 legado; en G3 la ausencia de inferencia resoluble se reporta con diagnósticos específicos.)
    InferenciaArgumentosTipoNoDisponible { funcion: String },
    /// Argumentos de tipo aplicados a una función/callee no genérico.
    ArgumentosTipoEnFuncionNoGenerica { funcion: String },
    /// Cantidad incorrecta de argumentos de tipo en llamada genérica explícita.
    AridadArgumentosTipoInvalida {
        funcion: String,
        esperado: usize,
        obtenido: usize,
    },
    /// Argumento de tipo no resoluble o con identidad de parámetro fuera de contexto válido.
    ArgumentoTipoInvalido { funcion: String, argumento: String },
    /// Inferencia de argumentos de tipo incompleta (información insuficiente).
    InferenciaArgumentosTipoIncompleta { funcion: String },
    /// Inferencia de argumentos de tipo ambigua (múltiples soluciones).
    InferenciaArgumentosTipoAmbigua { funcion: String },
    /// Conflicto de tipos durante inferencia/unificación de argumentos de tipo.
    ConflictoTiposInferencia { funcion: String },
    /// Operación prohibida por opacidad de parámetro de tipo (V2).
    OperacionProhibidaPorOpacidad { detalle: String },
    /// Incompatibilidad concreta tras sustitución/resolución (V3).
    IncompatibilidadConcretaGenericos { detalle: String },
    /// Sustitución de tipos incompleta (parámetros libres restantes).
    SustitucionIncompleta { funcion: String },
    /// Forwarding genérico inválido.
    ForwardingGenericoInvalido { funcion: String, detalle: String },
    /// Dependencia genérica no resoluble.
    DependenciaGenericaNoResoluble { funcion: String, detalle: String },

    // ===== G4: monomorfización =====
    /// Recursión polimórfica creciente detectada en instanciación (BAS-7018).
    RecursionPolimorficaCreciente {
        funcion: String,
        instancia: String,
        tipos: Vec<String>,
        cadena: Vec<String>,
        detalle: String,
    },
    /// Profundidad de instanciación excedida (BAS-7019).
    ProfundidadInstanciacionExcedida {
        funcion: String,
        instancia: String,
        tipos: Vec<String>,
        limite: usize,
        cadena: Vec<String>,
        detalle: String,
    },
    /// Referencia genérica residual en IR (BAS-7020, gate HIR/MIR).
    ReferenciaGenericaResidualIr { detalle: String, ubicacion: String },
    /// Límite de instancias únicas excedido (BAS-7021).
    LimiteInstanciasExcedido {
        limite: usize,
        solicitada: String,
        tipos: Vec<String>,
        cadena: Vec<String>,
        detalle: String,
    },

    // ===== Fase 08 S8.1: diagnósticos nominales (BAS-71xx) =====
    /// BAS-7101: tipo nominal no resuelto.
    TipoNominalDesconocido { nombre: String },
    /// BAS-7102: duplicado o sombreado nominal no permitido en v1.
    TipoNominalDuplicadoOSombreado { nombre: String, detalle: String },
    /// BAS-7103: campo inexistente en struct.
    CampoStructDesconocido { campo: String, tipo: String },
    /// BAS-7104: campo duplicado en literal struct.
    CampoStructDuplicado { campo: String, tipo: String },
    /// BAS-7105: falta campo obligatorio en construcción.
    CampoStructFaltante { campo: String, tipo: String },
    /// BAS-7106: campo no pertenece al struct.
    CampoStructSobrante { campo: String, tipo: String },
    /// BAS-7107: tipo de campo incompatible.
    TipoCampoIncompatible {
        campo: String,
        tipo: String,
        esperado: String,
        obtenido: String,
    },
    /// BAS-7108: construcción nominal inválida.
    ConstruccionNominalInvalida { tipo: String, detalle: String },
    /// BAS-7109: variante de enum desconocida.
    VarianteEnumDesconocida { variante: String, tipo: String },
    /// BAS-7110: payload de variante incompatible.
    PayloadVarianteIncompatible {
        variante: String,
        tipo: String,
        detalle: String,
    },
    /// BAS-7111: construcción/forma de variante inválida.
    ConstruccionVarianteInvalida { tipo: String, detalle: String },
    /// Variante enum duplicada en declaración (S8.2, mapeado a BAS-7111).
    VarianteEnumDuplicada { variante: String, tipo: String },
    /// BAS-7112: patrón incompatible con scrutinee.
    PatronIncompatible { detalle: String },
    /// BAS-7113: match no exhaustivo.
    MatchNoExhaustivo { detalle: String },
    /// BAS-7114: patrón inalcanzable/redundante.
    PatronInalcanzable { detalle: String },
    /// BAS-7115: binding de patrón inválido.
    BindingPatronInvalido { detalle: String },
    /// BAS-7116: uso de patrón inválido.
    UsoPatronInvalido { detalle: String },
    /// BAS-7117: método no encontrado.
    MetodoNoEncontrado { metodo: String, tipo: String },
    /// BAS-7118: firma incompatible o colisión de método.
    FirmaMetodoIncompatibleOColision { detalle: String },
    /// BAS-7119: trait no encontrado.
    TraitNoEncontrado { nombre: String },
    /// BAS-7120: trait no implementado.
    TraitNoImplementado { rasgo: String, tipo: String },
    /// BAS-7121: implementación incompleta.
    ImplIncompleta {
        rasgo: String,
        tipo: String,
        detalle: String,
    },
    /// BAS-7122: impl duplicada o violación de coherencia.
    ImplDuplicadaOCoherencia { detalle: String },
    /// BAS-7124: capacidad nominal no soportada por backend/capa.
    CapacidadNominalNoSoportadaBackend {
        capacidad: String,
        backend: String,
        capa: String,
    },
    /// BAS-7125: genéricos nominales no soportados en v1.
    GenericoNominalNoSoportado { tipo: String },
    /// BAS-7126: igualdad nominal no soportada en v1.
    IgualdadNominalNoSoportada { tipo: String },
    /// BAS-7128: miembro no visible.
    MiembroNoVisible { miembro: String, tipo: String },
    /// BAS-7130: recursividad nominal por valor.
    RecursividadNominalPorValor { tipo: String, ciclo: String },
}

/// Límite de iteraciones por ciclo `mientras` (protección frente a bucles infinitos).
pub const LIMITE_ITERACIONES: usize = 100_000;

static IMPORTANDO: LazyLock<Mutex<HashSet<PathBuf>>> = LazyLock::new(|| Mutex::new(HashSet::new()));
static CACHE_MODULOS: LazyLock<Mutex<HashMap<PathBuf, Entorno>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

pub(crate) static KV_GLOBAL: LazyLock<Mutex<HashMap<String, String>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

#[derive(Debug)]
pub(crate) struct CanalEstado {
    pub buffer: Vec<Valor>,
    pub cerrado: bool,
}

pub(crate) type Canal = Arc<(Mutex<CanalEstado>, Condvar)>;
pub(crate) type RegistroCanales = Vec<Canal>;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type JoinHandleResultado = thread::JoinHandle<Result<Valor, String>>;
#[cfg(target_arch = "wasm32")]
pub(crate) type JoinHandleResultado = ();

pub(crate) struct RegistroTarea {
    pub handle: Option<JoinHandleResultado>,
    /// Marca de cancelación solicitada por `cancelar_tarea`. Se consulta en
    /// `esperar_tarea`; no hay puntos de cancelación en bucles de usuario en
    /// esta fase, por lo que la tarea no se detiene a mitad de ejecución.
    pub cancelada: AtomicBool,
}

pub(crate) type RegistroTareas = Vec<RegistroTarea>;

/// Registro de bibliotecas FFI aislado por contexto de ejecución.
/// Cada contexto tiene su propio espacio de ids de biblioteca, evitando
/// colisiones entre tareas/hilos que comparten el mismo registro global.
pub(crate) struct ContextoFFI {
    pub bibliotecas: Arc<Mutex<HashMap<i64, Arc<Library>>>>,
    pub siguiente_id: AtomicI64,
}

impl ContextoFFI {
    pub(crate) fn nuevo() -> Self {
        Self {
            bibliotecas: Arc::new(Mutex::new(HashMap::new())),
            siguiente_id: AtomicI64::new(0),
        }
    }
}

pub(crate) fn crear_canal_nuevo() -> Canal {
    Arc::new((
        Mutex::new(CanalEstado {
            buffer: Vec::new(),
            cerrado: false,
        }),
        Condvar::new(),
    ))
}

thread_local! {
    // El flag `managed` distingue un contexto de ejecución gestionado
    // (instalado por una entrada top-level o heredado por una tarea del mismo
    // run) de un fallback lazy. Las entradas top-level siempre reemplazan un
    // contexto lazy con uno fresco (Fase 02, cierre hallazgo BAJO); los
    // contextos gestionados se preservan para mantener la propagación a
    // hijos/nietos.
    static CTX_CANALES: RefCell<Option<(Arc<Mutex<RegistroCanales>>, bool)>> =
        const { RefCell::new(None) };
    static CTX_TAREAS: RefCell<Option<(Arc<Mutex<RegistroTareas>>, bool)>> =
        const { RefCell::new(None) };
    static CTX_FFI: RefCell<Option<(Arc<ContextoFFI>, bool)>> =
        const { RefCell::new(None) };
}

/// Instala un contexto de ejecución **fresco y gestionado** (canales y tareas
/// aislados) para el hilo actual y devuelve una guarda RAII que restaura el
/// contexto anterior (incluido su estado gestionado/lazy) al salir, también
/// ante panic. Aísla ejecuciones paralelas; las tareas del mismo run comparten
/// este contexto (Fase 02).
pub fn instalar_contexto_ejecucion() -> GuardaContextoEjecucion {
    let prev_c = CTX_CANALES.with(|c| c.replace(Some((Arc::new(Mutex::new(Vec::new())), true))));
    let prev_t = CTX_TAREAS.with(|t| t.replace(Some((Arc::new(Mutex::new(Vec::new())), true))));
    let prev_f = CTX_FFI.with(|f| f.replace(Some((Arc::new(ContextoFFI::nuevo()), true))));
    GuardaContextoEjecucion {
        prev_canales: prev_c,
        prev_tareas: prev_t,
        prev_ffi: prev_f,
    }
}

pub struct GuardaContextoEjecucion {
    prev_canales: Option<(Arc<Mutex<RegistroCanales>>, bool)>,
    prev_tareas: Option<(Arc<Mutex<RegistroTareas>>, bool)>,
    prev_ffi: Option<(Arc<ContextoFFI>, bool)>,
}

impl Drop for GuardaContextoEjecucion {
    fn drop(&mut self) {
        let pc = self.prev_canales.take();
        let pt = self.prev_tareas.take();
        let pf = self.prev_ffi.take();
        CTX_CANALES.with(|c| c.replace(pc));
        CTX_TAREAS.with(|t| t.replace(pt));
        CTX_FFI.with(|f| f.replace(pf));
    }
}

pub(crate) fn canales_actual() -> Arc<Mutex<RegistroCanales>> {
    CTX_CANALES.with(|c| {
        let mut b = c.borrow_mut();
        if b.is_none() {
            // Fallback lazy: no gestionado. Una entrada top-level lo reemplazará
            // con un contexto fresco gestionado.
            *b = Some((Arc::new(Mutex::new(Vec::new())), false));
        }
        Arc::clone(&b.as_ref().unwrap().0)
    })
}

pub(crate) fn tareas_actual() -> Arc<Mutex<RegistroTareas>> {
    CTX_TAREAS.with(|t| {
        let mut b = t.borrow_mut();
        if b.is_none() {
            *b = Some((Arc::new(Mutex::new(Vec::new())), false));
        }
        Arc::clone(&b.as_ref().unwrap().0)
    })
}

/// Devuelve el contexto FFI del hilo actual, instalando uno lazy de fallback
/// si no existe. Una entrada top-level lo reemplazará con uno fresco gestionado.
pub(crate) fn ffi_contexto_actual() -> Arc<ContextoFFI> {
    CTX_FFI.with(|f| {
        let mut b = f.borrow_mut();
        if b.is_none() {
            *b = Some((Arc::new(ContextoFFI::nuevo()), false));
        }
        Arc::clone(&b.as_ref().unwrap().0)
    })
}

/// Carga una biblioteca dinámica en el contexto FFI actual.
#[allow(clippy::result_large_err)]
pub(crate) fn cargar_libreria_en_contexto(
    ruta: &str,
    ctx: &ContextoFFI,
) -> Result<i64, CausaError> {
    crate::ffi::cargar_libreria_con_registro(ruta, &ctx.bibliotecas, &ctx.siguiente_id)
        .map_err(|causa| CausaError::FFIInvalido { causa })
}

/// Descarga una biblioteca del contexto FFI actual por id.
#[allow(clippy::result_large_err)]
pub(crate) fn descargar_libreria_en_contexto(id: i64, ctx: &ContextoFFI) -> Result<(), CausaError> {
    crate::ffi::descargar_libreria_con_registro(id, &ctx.bibliotecas)
        .map_err(|causa| CausaError::FFIInvalido { causa })
}

/// Invoca un símbolo de una biblioteca en el contexto FFI actual.
#[allow(clippy::result_large_err)]
pub(crate) fn llamar_funcion_en_contexto(
    id: i64,
    simbolo: &str,
    argumentos: &[Valor],
    retorno: &str,
    ctx: &ContextoFFI,
) -> Result<Valor, CausaError> {
    crate::ffi::llamar_funcion_con_registro(id, simbolo, argumentos, retorno, &ctx.bibliotecas)
        .map_err(|causa| CausaError::FFIInvalido { causa })
}

/// Instala registros compartidos por una tarea hija/nieta del mismo run.
/// Se marca como gestionado para que `asegurar_contexto_ejecucion` lo preserve
/// (propagación correcta) y no lo confunda con un fallback lazy.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub(crate) fn instalar_registros(
    canales: Arc<Mutex<RegistroCanales>>,
    tareas: Arc<Mutex<RegistroTareas>>,
    ffi: Arc<ContextoFFI>,
) {
    CTX_CANALES.with(|c| c.replace(Some((canales, true))));
    CTX_TAREAS.with(|t| t.replace(Some((tareas, true))));
    CTX_FFI.with(|f| f.replace(Some((ffi, true))));
}

/// Devuelve `true` si el hilo actual tiene un contexto **gestionado** de
/// ejecución (entrada top-level o herencia de tarea). Un contexto lazy de
/// fallback no cuenta.
pub(crate) fn tiene_contexto_ejecucion() -> bool {
    CTX_CANALES.with(|c| c.borrow().as_ref().is_some_and(|(_, m)| *m))
}

/// Garantiza un contexto fresco para una entrada top-level:
/// - si ya hay contexto **gestionado** (p. ej. tarea hija ejecutando dentro de
///   su run compartido), lo preserva (`None`);
/// - si no hay contexto o el existente es **lazy/fallback**, instala un contexto
///   fresco gestionado y devuelve guarda RAII que restaura el estado previo.
///
/// Así, una entrada VM/TW top-level nunca reutiliza un contexto lazy previo,
/// y las tareas hijas/nietas conservan el contexto compartido de su padre.
pub(crate) fn asegurar_contexto_ejecucion() -> Option<GuardaContextoEjecucion> {
    if tiene_contexto_ejecucion() {
        None
    } else {
        Some(instalar_contexto_ejecucion())
    }
}

#[cfg(test)]
pub(crate) fn sembrar_contexto_lazy_para_pruebas() {
    CTX_CANALES.with(|c| c.replace(Some((Arc::new(Mutex::new(Vec::new())), false))));
    CTX_TAREAS.with(|t| t.replace(Some((Arc::new(Mutex::new(Vec::new())), false))));
    CTX_FFI.with(|f| f.replace(Some((Arc::new(ContextoFFI::nuevo()), false))));
}

#[cfg(test)]
mod fase02_contexto_tests {
    use super::*;
    use crate::{Lexer, Parser};

    fn ejecutar_tw(src: &str) -> Result<Option<Valor>, String> {
        let tokens = Lexer::nuevo(src).tokenizar().map_err(|e| e.to_string())?;
        let ss = Parser::nuevo(tokens)
            .parsear_programa()
            .map_err(|e| e.to_string())?;
        let mut env = Entorno::nueva();
        env.ejecutar_programa(&ss).map_err(|e| e.to_string())
    }

    fn ejecutar_vm(src: &str) -> Result<String, String> {
        let tokens = Lexer::nuevo(src).tokenizar().map_err(|e| e.to_string())?;
        let ss = Parser::nuevo(tokens)
            .parsear_programa()
            .map_err(|e| e.to_string())?;
        let mut ctx = crate::semantico::ContextoSemantico::nuevo();
        let _ = ctx.analizar_programa(&ss);
        let hir = crate::hir::lower_programa(&ss, &ctx).map_err(|e| format!("{e:?}"))?;
        let mir = crate::mir::lower_programa(&hir);
        let mut maquina = crate::vm::MaquinaVirtual::nuevo(mir);
        maquina.registrar_stdlib();
        let idx = maquina
            .indice_de("main")
            .ok_or_else(|| "sin main".to_string())?;
        maquina
            .ejecutar_indice(idx, &[])
            .map(|v| format!("{:?}", v))
            .map_err(|e| e.to_string())
    }

    #[test]
    fn fase02_lazy_seguido_de_vm_top_level_obtiene_contexto_fresco() {
        // Simula un contexto lazy previo en el mismo hilo (hallazgo BAJO):
        // la entrada VM top-level debe reemplazarlo con uno fresco gestionado,
        // no reutilizar IDs/canales del lazy.
        let _rest = instalar_contexto_ejecucion(); // limpia estado controlado
        drop(_rest);
        // dejar hilo limpio
        CTX_CANALES.with(|c| c.replace(None));
        CTX_TAREAS.with(|t| t.replace(None));
        sembrar_contexto_lazy_para_pruebas();
        // crear un canal dentro del contexto lazy (id 0 en ese registro)
        {
            let reg = canales_actual();
            let mut c = reg.lock().unwrap_or_else(|e| e.into_inner());
            c.push(crear_canal_nuevo());
        }
        // VM top-level debe ignorar el lazy y obtener contexto fresco: crear_canal
        // devuelve 0 y recibir/enviar operan sobre el canal nuevo (aislado).
        let src = "funcion p() { enviar(0, 7)\n retornar 0 }\nfuncion main() -> entero { sea c = crear_canal()\n sea t = iniciar_tarea(\"p\")\n sea v = recibir(0)\n esperar_tarea(t)\n retornar v }";
        let res = ejecutar_vm(src).expect("vm");
        assert_eq!(res, "Some(Entero(7))");
    }

    #[test]
    fn fase02_dos_ejecuciones_top_level_consecutivas_mismo_hilo() {
        CTX_CANALES.with(|c| c.replace(None));
        CTX_TAREAS.with(|t| t.replace(None));
        let src = "funcion p() { enviar(0, 42)\n retornar 0 }\nfuncion main() -> entero { sea c = crear_canal()\n sea t = iniciar_tarea(\"p\")\n sea v = recibir(0)\n esperar_tarea(t)\n retornar v }";
        let r1 = ejecutar_vm(src).expect("vm1");
        let r2 = ejecutar_vm(src).expect("vm2");
        assert_eq!(r1, "Some(Entero(42))");
        assert_eq!(r2, "Some(Entero(42))");
    }

    #[test]
    fn fase02_contextos_anidados_y_restauracion_raii() {
        CTX_CANALES.with(|c| c.replace(None));
        CTX_TAREAS.with(|t| t.replace(None));
        assert!(!tiene_contexto_ejecucion());
        {
            let _g1 = instalar_contexto_ejecucion();
            assert!(tiene_contexto_ejecucion());
            let id1 = {
                let reg = canales_actual();
                let mut c = reg.lock().unwrap_or_else(|e| e.into_inner());
                let id = c.len();
                c.push(crear_canal_nuevo());
                id
            };
            assert_eq!(id1, 0);
            {
                let _g2 = instalar_contexto_ejecucion(); // anidado, reemplaza
                let reg = canales_actual();
                let c = reg.lock().unwrap_or_else(|e| e.into_inner());
                assert_eq!(c.len(), 0, "contexto anidado debe ser fresco");
            }
            // restaurado g1
            let reg = canales_actual();
            let c = reg.lock().unwrap_or_else(|e| e.into_inner());
            assert_eq!(c.len(), 1, "debe restaurar contexto externo");
        }
        assert!(!tiene_contexto_ejecucion());
    }

    #[test]
    fn fase02_restauracion_tras_panic() {
        CTX_CANALES.with(|c| c.replace(None));
        CTX_TAREAS.with(|t| t.replace(None));
        {
            let _g1 = instalar_contexto_ejecucion();
            {
                let reg = canales_actual();
                let mut c = reg.lock().unwrap_or_else(|e| e.into_inner());
                c.push(crear_canal_nuevo());
            }
            let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let _g2 = instalar_contexto_ejecucion();
                {
                    let reg = canales_actual();
                    let mut c = reg.lock().unwrap_or_else(|e| e.into_inner());
                    c.push(crear_canal_nuevo());
                    c.push(crear_canal_nuevo());
                }
                panic!("boom");
            }));
            assert!(res.is_err());
            // g2 dropeado por unwind: restaura g1
            let reg = canales_actual();
            let c = reg.lock().unwrap_or_else(|e| e.into_inner());
            assert_eq!(c.len(), 1, "RAII debe restaurar tras panic");
        }
        assert!(!tiene_contexto_ejecucion());
    }

    #[test]
    fn fase02_hija_conserva_contexto_gestionado_asegurar_preserva() {
        // Simula lo que hace una tarea hija: instalar_registros (gestionado)
        // y luego ejecutar (asegurar no debe reemplazar con fresco).
        CTX_CANALES.with(|c| c.replace(None));
        CTX_TAREAS.with(|t| t.replace(None));
        let _g = instalar_contexto_ejecucion();
        {
            let reg = canales_actual();
            let mut c = reg.lock().unwrap_or_else(|e| e.into_inner());
            c.push(crear_canal_nuevo());
        }
        let canales = canales_actual();
        let tareas = tareas_actual();
        let ffi = ffi_contexto_actual();
        // en "hilo hijo" simulado (mismo hilo aquí, pero semántica de registros)
        CTX_CANALES.with(|c| c.replace(None));
        CTX_TAREAS.with(|t| t.replace(None));
        CTX_FFI.with(|f| f.replace(None));
        instalar_registros(canales, tareas, ffi);
        let guard = asegurar_contexto_ejecucion();
        assert!(
            guard.is_none(),
            "debe preservar contexto gestionado heredado"
        );
        let reg = canales_actual();
        let c = reg.lock().unwrap_or_else(|e| e.into_inner());
        assert_eq!(c.len(), 1, "canal del padre visible en contexto heredado");
    }

    #[test]
    fn fase02_tareas_hijas_y_nietas_comparten_contexto_vm() {
        CTX_CANALES.with(|c| c.replace(None));
        CTX_TAREAS.with(|t| t.replace(None));
        // p2 (nieta, lanzada por p1) envía 11; p1 espera a p2 y envía 31; main recibe 31.
        let src = "funcion p2() { enviar(1, 11)\n retornar 0 }\nfuncion p1() { crear_canal()\n sea tn = iniciar_tarea(\"p2\")\n sea v = recibir(1)\n esperar_tarea(tn)\n enviar(0, v + 20)\n retornar 0 }\nfuncion main() -> entero { crear_canal()\n sea t = iniciar_tarea(\"p1\")\n sea r = recibir(0)\n esperar_tarea(t)\n retornar r }";
        let res = ejecutar_vm(src).expect("vm nietas");
        assert_eq!(res, "Some(Entero(31))");
    }

    #[test]
    fn fase02_paridad_tw_vm_tras_fix_contexto() {
        let src = "funcion p() { enviar(0, 42)\n retornar 0 }\nfuncion main() -> entero { sea c = crear_canal()\n sea t = iniciar_tarea(\"p\")\n sea v = recibir(0)\n esperar_tarea(t)\n retornar v }";
        let tw = ejecutar_tw(&format!("{src}\nmain()")).expect("tw");
        let vm = ejecutar_vm(src).expect("vm");
        assert_eq!(format!("{:?}", tw), vm);
    }
}

#[cfg(test)]
mod fase11_ffi_contexto_tests {
    use super::*;

    #[test]
    fn ffi_contexto_inicial_esta_vacio() {
        let ctx = ContextoFFI::nuevo();
        let reg = ctx.bibliotecas.lock().unwrap_or_else(|e| e.into_inner());
        assert_eq!(reg.len(), 0);
    }

    #[test]
    fn ffi_contexto_ruta_inexistente_es_error() {
        let ctx = ContextoFFI::nuevo();
        let err = cargar_libreria_en_contexto("/ruta/inexistente/nomatada.so", &ctx).unwrap_err();
        match err {
            CausaError::FFIInvalido { causa } => {
                assert!(
                    matches!(
                        causa,
                        crate::ffi::CausaFfi::BibliotecaNoEncontrada { .. }
                            | crate::ffi::CausaFfi::BibliotecaNoCargable { .. }
                    ),
                    "esperaba error de carga de biblioteca, got {:?}",
                    causa
                );
            }
            other => panic!("esperaba FFIInvalido, got {:?}", other),
        }
    }

    #[test]
    fn ffi_dos_contextos_son_independientes() {
        let ctx1 = Arc::new(ContextoFFI::nuevo());
        let ctx2 = Arc::new(ContextoFFI::nuevo());
        assert!(!Arc::ptr_eq(&ctx1, &ctx2));
        assert_eq!(
            ctx1.bibliotecas
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .len(),
            0
        );
        assert_eq!(
            ctx2.bibliotecas
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .len(),
            0
        );
    }

    #[test]
    fn ffi_contexto_actual_devuelve_mismo_contexto_dentro_de_ejecucion() {
        let _g = instalar_contexto_ejecucion();
        let ctx1 = ffi_contexto_actual();
        let ctx2 = ffi_contexto_actual();
        assert!(Arc::ptr_eq(&ctx1, &ctx2));
    }

    #[test]
    fn ffi_contexto_actual_fallback_lazy_when_none() {
        CTX_FFI.with(|f| f.replace(None));
        let ctx = ffi_contexto_actual();
        assert_eq!(
            ctx.bibliotecas
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .len(),
            0
        );
    }

    #[test]
    fn ffi_instalar_registros_propaga_ffi_a_tarea_hija() {
        let _g = instalar_contexto_ejecucion();
        {
            let reg = ffi_contexto_actual();
            reg.siguiente_id.fetch_add(5, Ordering::SeqCst);
        }
        let ffi_padre = ffi_contexto_actual();
        let ffi_padre_clone = ffi_padre.clone();
        CTX_CANALES.with(|c| c.replace(None));
        CTX_TAREAS.with(|t| t.replace(None));
        CTX_FFI.with(|f| f.replace(None));
        instalar_registros(canales_actual(), tareas_actual(), ffi_padre);
        let guard = asegurar_contexto_ejecucion();
        assert!(guard.is_none(), "debe preservar contexto gestionado");
        let ctx_hijo = ffi_contexto_actual();
        assert!(Arc::ptr_eq(&ctx_hijo, &ffi_padre_clone));
    }
}

#[cfg(target_arch = "wasm32")]
thread_local! {
    static SALIDA_CAPTURA: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// Inicia captura de salida estándar (mostrar/imprimir) para el hilo actual.
pub fn iniciar_captura_salida() {
    #[cfg(target_arch = "wasm32")]
    SALIDA_CAPTURA.with(|s| *s.borrow_mut() = Some(String::new()));
    #[cfg(not(target_arch = "wasm32"))]
    {
        // no-op en host: la salida va a stdout
    }
}

/// Toma y limpia la salida capturada.
pub fn tomar_salida_capturada() -> String {
    #[cfg(target_arch = "wasm32")]
    {
        return SALIDA_CAPTURA.with(|s| s.borrow_mut().take().unwrap_or_default());
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        String::new()
    }
}

fn emitir_salida(texto: &str, salto: bool) {
    #[cfg(target_arch = "wasm32")]
    {
        let mut capturado = false;
        SALIDA_CAPTURA.with(|s| {
            if let Some(buf) = s.borrow_mut().as_mut() {
                buf.push_str(texto);
                if salto {
                    buf.push('\n');
                }
                capturado = true;
            }
        });
        if capturado {
            return;
        }
    }
    if salto {
        println!("{texto}");
    } else {
        print!("{texto}");
        use std::io::Write;
        let _ = std::io::stdout().flush();
    }
}

/// Nombres reservados que no pueden reutilizarse como funciones de usuario.
pub const NOMBRES_RESERVADOS: &[&str] = &[
    "si",
    "sino",
    "mientras",
    "mostrar",
    "mostrar_sin_salto",
    "retornar",
    "funcion",
    "sea",
    "var",
    "dato",
    "const",
    "para",
    "cada",
    "en",
    "romper",
    "continuar",
    "intentar",
    "rescatar",
    "leer",
    "leer_entero",
    "leer_decimal",
    "leer_real",
    "longitud",
    "contiene",
    "empieza_con",
    "termina_con",
    "es_vacio",
    "mayusculas",
    "minusculas",
    "recortar",
    "reemplazar",
    "subcadena",
    "dividir",
    "unir",
    "a_entero",
    "a_decimal",
    "a_real",
    "texto",
    "abrir",
    "leer_linea",
    "leer_todo",
    "escribir",
    "escribir_linea",
    "cerrar",
    "fin_de_archivo",
    "abs",
    "max",
    "min",
    "raiz",
    "potencia",
    "redondear",
    "map",
    "filtrar",
    "reducir",
    "piso",
    "techo",
    "posicion",
    "repetir",
    "agregar",
    "eliminar",
    "invertir",
    "ordenar",
    "existe_archivo",
    "leer_archivo",
    "escribir_archivo",
    "iniciar_tarea",
    "crear_canal",
    "enviar",
    "recibir",
    "cerrar_canal",
    "esperar_tarea",
    "cargar_ffi",
    "llamar_ffi",
    "descargar_ffi",
    "json_parsear",
    "json_intentar_parsear",
    "json_serializar",
    "json_obtener",
    "ahora",
    "fecha_actual",
    "formatear_fecha",
    "web_consola_log",
    "web_ahora_ms",
    "web_storage_leer",
    "web_storage_guardar",
    "web_dom_obtener_texto",
    "web_dom_poner_texto",
    "web_dom_obtener_valor",
    "web_dom_poner_valor",
    "web_fetch_texto",
    "http_get",
    "http_post",
    "http_escuchar",
    "http_aceptar",
    "http_responder",
    "http_cerrar_servidor",
    "http_req_metodo",
    "http_req_ruta",
    "http_req_cuerpo",
    "http_req_header",
    "http_req_query",
    "http_req_path",
    "http_servir",
    "http_siguiente",
    "http_responder_archivo",
    "http_metricas",
    "kv_leer",
    "kv_guardar",
    "kv_borrar",
    "kv_claves",
    "kv_existe",
    "kv_sumar",
    "kv_guardar_si_no_existe",
    "kv_lista_agregar",
    "kv_lista_leer",
    "jwt_firmar_hs256",
    "jwt_verificar_hs256",
    "db_ejecutar",
    "db_consultar",
    "http_responder_chunked",
    "https_escuchar",
    "http_responder_inicio",
    "http_enviar_chunk",
    "http_responder_fin",
];

impl CausaError {
    /// Código estable para catálogo de errores (GAP-004).
    pub fn codigo(&self) -> &'static str {
        match self {
            CausaError::Aritmetica(_) => "E1001",
            CausaError::VariableNoDefinida(_) => "E1002",
            CausaError::DeclaracionDuplicada(_) => "E1003",
            CausaError::AsignacionIncompatible { .. } => "E1004",
            CausaError::ReasignacionInmutable { .. } => "E1029",
            CausaError::CondicionNoLogica { .. } => "E1005",
            CausaError::OperandoNoLogico { .. } => "E1006",
            CausaError::TiposIncompatibles { .. } => "E1007",
            CausaError::LimiteIteraciones { .. } => "E1008",
            CausaError::FirmaInvalida { .. } => "E1009",
            CausaError::RetornoAusente { .. } => "E1010",
            CausaError::TipoDeRetornoIncompatible { .. } => "E1011",
            CausaError::RetornarFueraDeBloque => "E1012",
            CausaError::TipoParametroIncompatible { .. } => "E1013",
            CausaError::RetornoIncompatibleConAnotacion { .. } => "E1014",
            CausaError::SenalRomper => "E1015",
            CausaError::SenalContinuar => "E1016",
            CausaError::IteracionSobreNoColeccion { .. } => "E1017",
            CausaError::RangoTipoInvalido { .. } => "E1018",
            CausaError::ModificacionDuranteIteracion { .. } => "E1019",
            CausaError::NombreReservado { .. } => "E1020",
            CausaError::EntradaInvalida { .. } => "E1021",
            CausaError::ArchivoNoEncontrado { .. } => "E1022",
            CausaError::PermisosDenegados { .. } => "E1023",
            CausaError::ErrorDeArchivo { .. } => "E1024",
            CausaError::ArchivoYaCerrado => "E1025",
            CausaError::IndiceTextoFueraDeRango { .. } => "E1026",
            CausaError::IndiceFueraDeRango { .. } => "E1057",
            CausaError::ErrorJson { .. } => "E1058",
            CausaError::ConversionTextoInvalida { .. } => "E1027",
            CausaError::SeparadorVacio => "E1028",
            CausaError::ModuloNoEncontrado { .. } => "E1030",
            CausaError::CicloDeImportacion { .. } => "E1031",
            CausaError::SimbodoPrivado { .. } => "E1032",
            CausaError::SimbodoNoExportado { .. } => "E1033",
            CausaError::ImportacionDuplicada { .. } => "E1034",
            CausaError::ExtensionNoSoportada { .. } => "E1035",
            CausaError::RutaNoPermitida { .. } => "E1036",
            CausaError::SentenciaNoPermitidaEnModulo { .. } => "E1037",
            CausaError::ImportacionesNoDisponibles => "E1038",
            CausaError::FFIInvalido { causa } => causa.codigo(),
            CausaError::NoSoportado { .. } => "E1099",
            CausaError::ErrorDeRed { .. } => "E1039",
            CausaError::TareaInexistente { .. } => "E1090",
            CausaError::TareaYaEsperada { .. } => "E1091",
            CausaError::TareaFallida { .. } => "E1092",
            CausaError::TareaFuncionNoEncontrada { .. } => "E1093",
            CausaError::CanalInexistente { .. } => "E1094",
            CausaError::CanalCerrado { .. } => "E1095",
            CausaError::CanalCerradoVacio { .. } => "E1096",
            CausaError::TareaCancelada { .. } => "E1097",
            CausaError::TiempoAgotado { .. } => "E1098",
            CausaError::InferenciaArgumentosTipoNoDisponible { .. } => "E1041",
            CausaError::ArgumentosTipoEnFuncionNoGenerica { .. } => "E1042",
            CausaError::AridadArgumentosTipoInvalida { .. } => "E1043",
            CausaError::ArgumentoTipoInvalido { .. } => "E1044",
            CausaError::InferenciaArgumentosTipoIncompleta { .. } => "E1045",
            CausaError::InferenciaArgumentosTipoAmbigua { .. } => "E1046",
            CausaError::ConflictoTiposInferencia { .. } => "E1047",
            CausaError::OperacionProhibidaPorOpacidad { .. } => "E1048",
            CausaError::IncompatibilidadConcretaGenericos { .. } => "E1049",
            CausaError::SustitucionIncompleta { .. } => "E1050",
            CausaError::ForwardingGenericoInvalido { .. } => "E1051",
            CausaError::DependenciaGenericaNoResoluble { .. } => "E1052",
            CausaError::RecursionPolimorficaCreciente { .. } => "E1053",
            CausaError::ProfundidadInstanciacionExcedida { .. } => "E1054",
            CausaError::ReferenciaGenericaResidualIr { .. } => "E1055",
            CausaError::LimiteInstanciasExcedido { .. } => "E1056",
            CausaError::TipoNominalDesconocido { .. } => "BAS-7101",
            CausaError::TipoNominalDuplicadoOSombreado { .. } => "BAS-7102",
            CausaError::CampoStructDesconocido { .. } => "BAS-7103",
            CausaError::CampoStructDuplicado { .. } => "BAS-7104",
            CausaError::CampoStructFaltante { .. } => "BAS-7105",
            CausaError::CampoStructSobrante { .. } => "BAS-7106",
            CausaError::TipoCampoIncompatible { .. } => "BAS-7107",
            CausaError::ConstruccionNominalInvalida { .. } => "BAS-7108",
            CausaError::VarianteEnumDesconocida { .. } => "BAS-7109",
            CausaError::PayloadVarianteIncompatible { .. } => "BAS-7110",
            CausaError::ConstruccionVarianteInvalida { .. } => "BAS-7111",
            CausaError::VarianteEnumDuplicada { .. } => "BAS-7111",
            CausaError::PatronIncompatible { .. } => "BAS-7112",
            CausaError::MatchNoExhaustivo { .. } => "BAS-7113",
            CausaError::PatronInalcanzable { .. } => "BAS-7114",
            CausaError::BindingPatronInvalido { .. } => "BAS-7115",
            CausaError::UsoPatronInvalido { .. } => "BAS-7116",
            CausaError::MetodoNoEncontrado { .. } => "BAS-7117",
            CausaError::FirmaMetodoIncompatibleOColision { .. } => "BAS-7118",
            CausaError::TraitNoEncontrado { .. } => "BAS-7119",
            CausaError::TraitNoImplementado { .. } => "BAS-7120",
            CausaError::ImplIncompleta { .. } => "BAS-7121",
            CausaError::ImplDuplicadaOCoherencia { .. } => "BAS-7122",
            CausaError::CapacidadNominalNoSoportadaBackend { .. } => "BAS-7124",
            CausaError::GenericoNominalNoSoportado { .. } => "BAS-7125",
            CausaError::IgualdadNominalNoSoportada { .. } => "BAS-7126",
            CausaError::MiembroNoVisible { .. } => "BAS-7128",
            CausaError::RecursividadNominalPorValor { .. } => "BAS-7130",
        }
    }
}

impl std::fmt::Display for CausaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CausaError::Aritmetica(m) => write!(f, "{m}"),
            CausaError::VariableNoDefinida(n) => write!(f, "variable no definida: {n}"),
            CausaError::DeclaracionDuplicada(n) => write!(f, "declaración duplicada: {n}"),
            CausaError::AsignacionIncompatible { esperado, obtenido } => write!(
                f,
                "asignación incompatible: se esperaba {esperado} y se obtuvo {obtenido}"
            ),
            CausaError::ReasignacionInmutable { nombre } => {
                write!(f, "no se puede reasignar la variable inmutable '{nombre}'")
            }
            CausaError::CondicionNoLogica { obtenido } => {
                write!(f, "la condición debe ser lógica, se obtuvo {obtenido}")
            }
            CausaError::OperandoNoLogico { operador, obtenido } => write!(
                f,
                "el operando de '{operador}' debe ser lógico, se obtuvo {obtenido}"
            ),
            CausaError::TiposIncompatibles { izquierdo, derecho } => {
                write!(f, "comparación incompatible entre {izquierdo} y {derecho}")
            }
            CausaError::LimiteIteraciones { limite } => write!(
                f,
                "se superó el límite de {limite} iteraciones: posible bucle infinito"
            ),
            CausaError::FirmaInvalida {
                funcion,
                esperado,
                obtenido,
            } => write!(
                f,
                "la función '{funcion}' espera {esperado} argumentos y se le pasaron {obtenido}"
            ),
            CausaError::RetornoAusente { funcion } => {
                write!(f, "la función '{funcion}' no ejecuta 'retornar'")
            }
            CausaError::TipoDeRetornoIncompatible { esperado, obtenido } => write!(
                f,
                "el tipo de retorno es incompatible: se esperaba {esperado} y se obtuvo {obtenido}"
            ),
            CausaError::RetornarFueraDeBloque => {
                write!(f, "'retornar' solo puede usarse dentro de una función")
            }
            CausaError::TipoParametroIncompatible {
                funcion,
                parametro,
                esperado,
                obtenido,
            } => write!(
                f,
                "parámetro '{parametro}' de '{funcion}': se esperaba {esperado} y se obtuvo {obtenido}"
            ),
            CausaError::RetornoIncompatibleConAnotacion {
                funcion,
                esperado,
                obtenido,
            } => write!(
                f,
                "retorno de '{funcion}': se esperaba {esperado} y se obtuvo {obtenido}"
            ),
            CausaError::SenalRomper => write!(f, "romper fuera de ciclo (señal interna)"),
            CausaError::SenalContinuar => write!(f, "continuar fuera de ciclo (señal interna)"),
            CausaError::IteracionSobreNoColeccion { obtenido } => {
                write!(f, "no se puede iterar sobre un valor de tipo {obtenido}")
            }
            CausaError::RangoTipoInvalido { obtenido } => write!(
                f,
                "los extremos del rango deben ser enteros, se obtuvo {obtenido}"
            ),
            CausaError::ModificacionDuranteIteracion { variable } => {
                write!(f, "no se puede modificar '{variable}' durante la iteración")
            }
            CausaError::NombreReservado { nombre } => write!(
                f,
                "'{nombre}' es el nombre de una función integrada y no puede redefinirse"
            ),
            CausaError::EntradaInvalida { esperado, obtenido } => write!(
                f,
                "entrada inválida: se esperaba {esperado}, se leyó {obtenido:?}"
            ),
            CausaError::ArchivoNoEncontrado { ruta } => write!(f, "archivo no encontrado: {ruta}"),
            CausaError::PermisosDenegados { ruta } => {
                write!(f, "permisos denegados al acceder a: {ruta}")
            }
            CausaError::ErrorDeArchivo { ruta, detalle } => {
                write!(f, "error de archivo '{ruta}': {detalle}")
            }
            CausaError::ArchivoYaCerrado => write!(f, "el archivo ya fue cerrado"),
            CausaError::IndiceTextoFueraDeRango { indice, longitud } => write!(
                f,
                "índice de texto {indice} fuera de rango (longitud {longitud})"
            ),
            CausaError::IndiceFueraDeRango { indice, tamano } => {
                write!(f, "índice {indice} fuera de rango (tamaño {tamano})")
            }
            CausaError::ErrorJson { detalle } => write!(f, "error de JSON: {detalle}"),
            CausaError::ConversionTextoInvalida { valor, esperado } => {
                write!(f, "no se puede convertir \"{valor}\" a {esperado}")
            }
            CausaError::SeparadorVacio => write!(f, "el separador no puede ser vacío"),
            CausaError::ModuloNoEncontrado { ruta } => write!(f, "módulo no encontrado: {ruta}"),
            CausaError::CicloDeImportacion { cadena } => {
                write!(f, "ciclo de importación: {}", cadena.join(" -> "))
            }
            CausaError::SimbodoPrivado { nombre, modulo } => {
                write!(
                    f,
                    "el símbodo '{nombre}' no es público en el módulo '{modulo}'"
                )
            }
            CausaError::SimbodoNoExportado { nombre, modulo } => {
                write!(f, "el símbodo '{nombre}' no existe en el módulo '{modulo}'")
            }
            CausaError::ImportacionDuplicada { nombre, modulo } => {
                write!(
                    f,
                    "importación duplicada: '{nombre}' ya existe (módulo '{modulo}')"
                )
            }
            CausaError::RutaNoPermitida { ruta } => write!(f, "ruta no permitida: {ruta}"),
            CausaError::ExtensionNoSoportada { extension } => {
                write!(f, "extensión no soportada: {extension}")
            }
            CausaError::ImportacionesNoDisponibles => {
                write!(f, "importaciones no disponibles en este contexto")
            }
            CausaError::SentenciaNoPermitidaEnModulo { sentencia } => {
                write!(
                    f,
                    "sentencia no permitida en el nivel superior de un módulo: {sentencia}"
                )
            }
            CausaError::FFIInvalido { causa } => write!(f, "{causa}"),
            CausaError::NoSoportado { mensaje } => write!(f, "{mensaje}"),
            CausaError::ErrorDeRed { url, detalle } => {
                write!(f, "error de red en '{url}': {detalle}")
            }
            CausaError::TareaInexistente { id } => write!(f, "tarea inexistente: {id}"),
            CausaError::TareaYaEsperada { id } => write!(f, "tarea ya esperada: {id}"),
            CausaError::TareaFallida { id, detalle } => write!(f, "tarea falló: {id}: {detalle}"),
            CausaError::TareaFuncionNoEncontrada { nombre } => {
                write!(f, "tarea: función no encontrada: {nombre}")
            }
            CausaError::CanalInexistente { id } => write!(f, "canal inexistente: {id}"),
            CausaError::CanalCerrado { id } => write!(f, "canal cerrado: {id}"),
            CausaError::CanalCerradoVacio { id } => write!(f, "canal cerrado y vacío: {id}"),
            CausaError::TareaCancelada { id } => write!(f, "tarea cancelada: {id}"),
            CausaError::TiempoAgotado { detalle } => write!(f, "tiempo agotado: {detalle}"),
            CausaError::InferenciaArgumentosTipoNoDisponible { funcion } => write!(
                f,
                "la inferencia de argumentos de tipo para la función '{funcion}' no está disponible en esta etapa; especifique los argumentos de tipo explícitamente"
            ),
            CausaError::ArgumentosTipoEnFuncionNoGenerica { funcion } => write!(
                f,
                "la función '{funcion}' no es genérica; no acepta argumentos de tipo"
            ),
            CausaError::AridadArgumentosTipoInvalida {
                funcion,
                esperado,
                obtenido,
            } => write!(
                f,
                "la función '{funcion}' espera {esperado} argumentos de tipo y se proporcionaron {obtenido}"
            ),
            CausaError::ArgumentoTipoInvalido { funcion, argumento } => write!(
                f,
                "argumento de tipo '{argumento}' no resoluble o inválido en el contexto de la función '{funcion}'"
            ),
            CausaError::InferenciaArgumentosTipoIncompleta { funcion } => write!(
                f,
                "no se pueden inferir completamente los argumentos de tipo para la función '{funcion}'"
            ),
            CausaError::InferenciaArgumentosTipoAmbigua { funcion } => write!(
                f,
                "la inferencia de argumentos de tipo para la función '{funcion}' es ambigua"
            ),
            CausaError::ConflictoTiposInferencia { funcion } => write!(
                f,
                "conflicto de tipos al inferir los argumentos de tipo para la función '{funcion}'"
            ),
            CausaError::OperacionProhibidaPorOpacidad { detalle } => {
                write!(
                    f,
                    "operación no permitida por opacidad de tipo genérico: {detalle}"
                )
            }
            CausaError::IncompatibilidadConcretaGenericos { detalle } => {
                write!(
                    f,
                    "incompatibilidad concreta en aplicación genérica: {detalle}"
                )
            }
            CausaError::SustitucionIncompleta { funcion } => write!(
                f,
                "sustitución de tipos incompleta en la aplicación de la función genérica '{funcion}'"
            ),
            CausaError::ForwardingGenericoInvalido { funcion, detalle } => write!(
                f,
                "forwarding genérico inválido en la función '{funcion}': {detalle}"
            ),
            CausaError::DependenciaGenericaNoResoluble { funcion, detalle } => write!(
                f,
                "dependencia genérica no resoluble en la función '{funcion}': {detalle}"
            ),
            CausaError::RecursionPolimorficaCreciente {
                funcion,
                instancia,
                tipos,
                cadena,
                detalle,
            } => {
                write!(
                    f,
                    "recursión polimórfica creciente en la instanciación de '{funcion}' (instancia '{instancia}', tipos [{}]): {detalle}",
                    tipos.join(", ")
                )?;
                if !cadena.is_empty() {
                    write!(f, " [cadena: {}]", cadena.join(" -> "))?;
                }
                Ok(())
            }
            CausaError::ProfundidadInstanciacionExcedida {
                funcion,
                instancia,
                tipos,
                limite,
                cadena,
                detalle,
            } => {
                write!(
                    f,
                    "profundidad de instanciación excedida para '{funcion}' (instancia '{instancia}', tipos [{}], límite {limite}): {detalle}",
                    tipos.join(", ")
                )?;
                if !cadena.is_empty() {
                    write!(f, " [cadena: {}]", cadena.join(" -> "))?;
                }
                Ok(())
            }
            CausaError::ReferenciaGenericaResidualIr { detalle, ubicacion } => write!(
                f,
                "referencia genérica residual en IR concreta ({ubicacion}): {detalle}"
            ),
            CausaError::LimiteInstanciasExcedido {
                limite,
                solicitada,
                tipos,
                cadena,
                detalle,
            } => {
                write!(
                    f,
                    "límite de instancias únicas excedido (límite {limite}) al solicitar '{solicitada}' con tipos [{}]: {detalle}",
                    tipos.join(", ")
                )?;
                if !cadena.is_empty() {
                    write!(f, " [cadena: {}]", cadena.join(" -> "))?;
                }
                Ok(())
            }
            CausaError::TipoNominalDesconocido { nombre } => {
                write!(
                    f,
                    "tipo nominal '{nombre}' no encontrado en el ámbito actual"
                )
            }
            CausaError::TipoNominalDuplicadoOSombreado { nombre, detalle } => {
                if detalle.is_empty() {
                    write!(
                        f,
                        "el tipo nominal '{nombre}' ya está declarado o su sombreado no está permitido en v1"
                    )
                } else {
                    write!(
                        f,
                        "el tipo nominal '{nombre}' ya está declarado o su sombreado no está permitido en v1: {detalle}"
                    )
                }
            }
            CausaError::CampoStructDesconocido { campo, tipo } => {
                write!(f, "el campo '{campo}' no existe en la estructura '{tipo}'")
            }
            CausaError::CampoStructDuplicado { campo, tipo } => {
                write!(
                    f,
                    "el campo '{campo}' está duplicado en la construcción de '{tipo}'"
                )
            }
            CausaError::CampoStructFaltante { campo, tipo } => {
                write!(f, "falta el campo '{campo}' en la construcción de '{tipo}'")
            }
            CausaError::CampoStructSobrante { campo, tipo } => {
                write!(
                    f,
                    "el campo '{campo}' no pertenece a la estructura '{tipo}'"
                )
            }
            CausaError::TipoCampoIncompatible {
                campo,
                tipo,
                esperado,
                obtenido,
            } => {
                write!(
                    f,
                    "el campo '{campo}' de '{tipo}' espera {esperado} y recibió {obtenido}"
                )
            }
            CausaError::ConstruccionNominalInvalida { tipo, detalle } => {
                write!(
                    f,
                    "construcción inválida del tipo nominal '{tipo}': {detalle}"
                )
            }
            CausaError::VarianteEnumDesconocida { variante, tipo } => {
                write!(
                    f,
                    "la variante '{variante}' no existe en la enumeración '{tipo}'"
                )
            }
            CausaError::PayloadVarianteIncompatible {
                variante,
                tipo,
                detalle,
            } => {
                write!(
                    f,
                    "payload incompatible para la variante '{variante}' de '{tipo}': {detalle}"
                )
            }
            CausaError::ConstruccionVarianteInvalida { tipo, detalle } => {
                write!(
                    f,
                    "construcción inválida de variante para '{tipo}': {detalle}"
                )
            }
            CausaError::VarianteEnumDuplicada { variante, tipo } => {
                write!(
                    f,
                    "la variante '{variante}' está duplicada en la enumeración '{tipo}'"
                )
            }
            CausaError::PatronIncompatible { detalle } => {
                write!(f, "patrón incompatible: {detalle}")
            }
            CausaError::MatchNoExhaustivo { detalle } => {
                write!(f, "coincidir no exhaustivo: {detalle}")
            }
            CausaError::PatronInalcanzable { detalle } => {
                write!(f, "patrón inalcanzable: {detalle}")
            }
            CausaError::BindingPatronInvalido { detalle } => {
                write!(f, "binding de patrón inválido: {detalle}")
            }
            CausaError::UsoPatronInvalido { detalle } => {
                write!(f, "uso de patrón inválido: {detalle}")
            }
            CausaError::MetodoNoEncontrado { metodo, tipo } => {
                write!(f, "método '{metodo}' no encontrado en '{tipo}'")
            }
            CausaError::FirmaMetodoIncompatibleOColision { detalle } => {
                write!(f, "firma/colisión de método incompatible: {detalle}")
            }
            CausaError::TraitNoEncontrado { nombre } => write!(f, "rasgo '{nombre}' no encontrado"),
            CausaError::TraitNoImplementado { rasgo, tipo } => {
                write!(f, "el tipo '{tipo}' no implementa el rasgo '{rasgo}'")
            }
            CausaError::ImplIncompleta {
                rasgo,
                tipo,
                detalle,
            } => write!(
                f,
                "implementación incompleta de '{rasgo}' para '{tipo}': {detalle}"
            ),
            CausaError::ImplDuplicadaOCoherencia { detalle } => write!(
                f,
                "implementación duplicada o violación de coherencia: {detalle}"
            ),
            CausaError::CapacidadNominalNoSoportadaBackend {
                capacidad,
                backend,
                capa,
            } => {
                write!(
                    f,
                    "capacidad nominal '{capacidad}' no soportada por el backend '{backend}' en capa '{capa}'"
                )
            }
            CausaError::GenericoNominalNoSoportado { tipo } => {
                write!(
                    f,
                    "tipos nominales genéricos no soportados en Fase 08 v1: '{tipo}'"
                )
            }
            CausaError::IgualdadNominalNoSoportada { tipo } => {
                write!(
                    f,
                    "igualdad nominal no soportada en Fase 08 v1 para '{tipo}'"
                )
            }
            CausaError::MiembroNoVisible { miembro, tipo } => {
                write!(
                    f,
                    "miembro '{miembro}' de '{tipo}' no es visible en este contexto"
                )
            }
            CausaError::RecursividadNominalPorValor { tipo, ciclo } => {
                write!(
                    f,
                    "recursividad por valor no permitida en tipo nominal '{tipo}': {ciclo}"
                )
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ErrorEjecucion {
    pub mensaje: String,
    pub causa: Box<CausaError>,
    pub linea: usize,
    pub columna: usize,
    /// Archivo de origen, si está disponible (ADR-0017 D5).
    pub archivo: Option<String>,
}

impl std::fmt::Display for ErrorEjecucion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.archivo {
            Some(archivo) => write!(
                f,
                "error de ejecución [{}] [{}:{}:{}]: {}",
                self.causa.codigo(),
                archivo,
                self.linea,
                self.columna,
                self.mensaje
            ),
            None => write!(
                f,
                "error de ejecución [{}] [{}:{}]: {}",
                self.causa.codigo(),
                self.linea,
                self.columna,
                self.mensaje
            ),
        }
    }
}

fn error(causa: CausaError, linea: usize, columna: usize) -> ErrorEjecucion {
    ErrorEjecucion {
        mensaje: causa.to_string(),
        causa: Box::new(causa),
        linea,
        columna,
        archivo: None,
    }
}

/// Información almacenada para cada variable (valor + metadatos de declaración).
#[derive(Debug, Clone)]
pub struct VariableInfo {
    pub valor: Valor,
    /// Tipo declarado (None = inferido en declaración, como `sea` legacy).
    pub tipo_declarado: Option<TipoAnotacion>,
    /// Si la variable es mutable (`var`/`sea` = true, `dato`/`const` = false).
    pub mutable: bool,
    /// Si es constante de compilación (`const` = true).
    pub es_const: bool,
}

/// Definición de función almacenada en el entorno (ADR-0008, ampliada ADR-0011).
#[derive(Debug, Clone)]
pub struct FuncionDef {
    pub nombre: String,
    /// Parámetros con tipo anotado opcional (ADR-0011 §3.2).
    pub parametros: Vec<(String, Option<TipoAnotacion>)>,
    pub cuerpo: Vec<Sentencia>,
    pub linea: usize,
    pub columna: usize,
    /// Tipo de retorno anotado por el programador (ADR-0011 §3.4).
    pub tipo_retorno_anotado: Option<TipoAnotacion>,
    /// Tipo de retorno inferido en la primera llamada exitosa (ADR-0008).
    /// `None` = aún no se ha llamado o no retornó valor.
    pub tipo_retorno: Option<&'static str>,
    /// Tipos inferidos para parámetros sin anotación, fijados en la primera llamada.
    pub tipos_parametros_inferidos: Option<Vec<Valor>>,
}

/// S8.4: método nominal (inherente o de rasgo).
#[derive(Debug, Clone)]
pub struct MetodoNominalDef {
    pub nombre: String,
    pub receptor: crate::parser::ReceptorMetodo,
    pub parametros: Vec<(String, Option<TipoAnotacion>)>,
    pub tipo_retorno: Option<TipoAnotacion>,
    pub cuerpo: Vec<Sentencia>,
    pub linea: usize,
    pub columna: usize,
    pub publico: bool,
}

/// Entorno de ejecución: pila de ámbitos con las variables (ADR-0006 §1.6),
/// más un mapa global de funciones (ADR-0008).
#[derive(Debug, Default, Clone)]
pub struct Entorno {
    ambitos: Vec<HashMap<String, VariableInfo>>,
    funciones: HashMap<String, FuncionDef>,
    /// Funciones de nivel superior ya izadas al inicio de la ejecución
    /// (`ejecutar_programa`). Evita duplicar registros en el pase principal.
    funciones_izadas: HashSet<String>,
    /// Nombres exportados por el módulo en ejecución.
    exportaciones: HashSet<String>,
    /// Cargador de módulos compartido (ADR-0017, Fase 3).
    pub cargador: Option<Arc<Mutex<CargadorModulos>>>,
    /// Archivo de origen asociado a este entorno (para diagnósticos).
    pub archivo: Option<String>,
    /// Indica si se está ejecutando dentro de una función.
    pub en_funcion: bool,
    /// S8.1: layouts nominales (nombre -> (tipo_id, campos en orden de declaración)).
    nominales: HashMap<String, (u32, Vec<String>)>,
    /// S8.2: layouts de enums (nombre -> (tipo_id, variantes: nombre -> (indice, aridad_payload))).
    #[allow(clippy::type_complexity)]
    nominales_enum: HashMap<String, (u32, HashMap<String, (u32, usize)>)>,
    siguiente_nominal_id: u32,
    /// S8.4: métodos inherentes por tipo_id.
    metodos_inherentes: HashMap<u32, HashMap<String, MetodoNominalDef>>,
    /// S8.4: métodos de rasgo por tipo_id (nombre -> def). Resolución ya validada por semántica.
    metodos_rasgo: HashMap<u32, HashMap<String, MetodoNominalDef>>,
}

impl Entorno {
    pub fn nueva() -> Self {
        Entorno {
            ambitos: vec![HashMap::new()],
            funciones: HashMap::new(),
            funciones_izadas: HashSet::new(),
            exportaciones: HashSet::new(),
            cargador: None,
            archivo: None,
            en_funcion: false,
            nominales: HashMap::new(),
            nominales_enum: HashMap::new(),
            siguiente_nominal_id: 0,
            metodos_inherentes: HashMap::new(),
            metodos_rasgo: HashMap::new(),
        }
    }

    /// Crea un entorno con un cargador de módulos compartido.
    pub fn con_cargador(cargador: Arc<Mutex<CargadorModulos>>, archivo: Option<String>) -> Self {
        Entorno {
            ambitos: vec![HashMap::new()],
            funciones: HashMap::new(),
            funciones_izadas: HashSet::new(),
            exportaciones: HashSet::new(),
            cargador: Some(cargador),
            archivo,
            en_funcion: false,
            nominales: HashMap::new(),
            nominales_enum: HashMap::new(),
            siguiente_nominal_id: 0,
            metodos_inherentes: HashMap::new(),
            metodos_rasgo: HashMap::new(),
        }
    }

    /// Inserta una variable en el ámbito actual con su metadato completo.
    fn insertar_variable(&mut self, nombre: String, info: VariableInfo) {
        self.ambitos.last_mut().unwrap().insert(nombre, info);
    }

    /// Envuelve variables mutables en celdas para compartirlas con clausuras.
    /// Idempotente: no reenvuelve celdas existentes.
    fn celda_wrap_mutables(&mut self) {
        for ambito in &mut self.ambitos {
            for info in ambito.values_mut() {
                if info.mutable && !info.es_const && !matches!(info.valor, Valor::Celda(_)) {
                    let val = info.valor.clone();
                    info.valor = Valor::Celda(Arc::new(Mutex::new(val)));
                }
            }
        }
    }

    /// Verifica si una variable existe en el ámbito actual (para declaración duplicada).
    fn existe_en_ambito_actual(&self, nombre: &str) -> bool {
        self.ambitos.last().is_some_and(|a| a.contains_key(nombre))
    }

    /// Evalúa una expresión contra este entorno.
    pub fn evaluar_expresion(&mut self, e: &Expresion) -> Result<Valor, ErrorEjecucion> {
        evaluar_con(e, self)
    }

    /// Llama a una función por nombre con los argumentos dados, reutilizando
    /// la ejecución normal de su cuerpo. Útil para funciones de orden superior.
    pub fn llamar_funcion_por_nombre(
        &mut self,
        nombre: &str,
        args: &[Valor],
        linea: usize,
        columna: usize,
    ) -> Result<Valor, ErrorEjecucion> {
        self.llamar_funcion_por_nombre_resultado(nombre, args, linea, columna)?
            .ok_or_else(|| {
                error(
                    CausaError::RetornoAusente {
                        funcion: nombre.to_string(),
                    },
                    linea,
                    columna,
                )
            })
    }

    pub fn llamar_funcion_por_nombre_resultado(
        &mut self,
        nombre: &str,
        args: &[Valor],
        linea: usize,
        columna: usize,
    ) -> Result<Option<Valor>, ErrorEjecucion> {
        let fdef = self.funciones.get(nombre).cloned().ok_or_else(|| {
            error(
                CausaError::VariableNoDefinida(nombre.to_string()),
                linea,
                columna,
            )
        })?;
        if args.len() != fdef.parametros.len() {
            return Err(error(
                CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: fdef.parametros.len(),
                    obtenido: args.len(),
                },
                linea,
                columna,
            ));
        }
        self.ambitos.push(HashMap::new());
        for ((pname, _), val) in fdef.parametros.iter().zip(args.iter()) {
            self.insertar_variable(
                pname.clone(),
                VariableInfo {
                    valor: val.clone(),
                    tipo_declarado: None,
                    mutable: true,
                    es_const: false,
                },
            );
        }
        let r = self.ejecutar_funcion_sentencias(&fdef.cuerpo, nombre);
        self.ambitos.pop();
        match r? {
            None if matches!(fdef.tipo_retorno_anotado, Some(TipoAnotacion::Nulo)) => {
                Ok(Some(Valor::Nulo))
            }
            None if fdef.tipo_retorno_anotado.is_some() => Err(error(
                CausaError::RetornoAusente {
                    funcion: nombre.to_string(),
                },
                linea,
                columna,
            )),
            resultado => Ok(resultado),
        }
    }

    /// Llama a un valor función (global o clausura).
    pub fn llamar_valor(
        &mut self,
        func_val: Valor,
        args: &[Valor],
        linea: usize,
        columna: usize,
    ) -> Result<Valor, ErrorEjecucion> {
        let nombre = match &func_val {
            Valor::Funcion(nombre) => nombre.clone(),
            Valor::FuncionClausura { .. } => "clausura".to_string(),
            otro => otro.nombre_tipo().to_string(),
        };
        self.llamar_valor_resultado(func_val, args, linea, columna)?
            .ok_or_else(|| {
                error(
                    CausaError::RetornoAusente { funcion: nombre },
                    linea,
                    columna,
                )
            })
    }

    fn llamar_valor_resultado(
        &mut self,
        func_val: Valor,
        args: &[Valor],
        linea: usize,
        columna: usize,
    ) -> Result<Option<Valor>, ErrorEjecucion> {
        match func_val {
            Valor::Funcion(nombre) => {
                self.llamar_funcion_por_nombre_resultado(&nombre, args, linea, columna)
            }
            Valor::FuncionClausura {
                parametros,
                cuerpo,
                entorno,
            } => {
                if args.len() != parametros.len() {
                    return Err(error(
                        CausaError::FirmaInvalida {
                            funcion: "clausura".to_string(),
                            esperado: parametros.len(),
                            obtenido: args.len(),
                        },
                        linea,
                        columna,
                    ));
                }
                let mut captured = entorno.lock().unwrap_or_else(|e| e.into_inner());
                captured.ambitos.push(HashMap::new());
                for ((pname, _), val) in parametros.iter().zip(args.iter()) {
                    captured.insertar_variable(
                        pname.clone(),
                        VariableInfo {
                            valor: val.clone(),
                            tipo_declarado: None,
                            mutable: true,
                            es_const: false,
                        },
                    );
                }
                let result = captured.ejecutar_funcion_sentencias(&cuerpo, "clausura");
                captured.ambitos.pop();
                result
            }
            otro => Err(error(
                CausaError::AsignacionIncompatible {
                    esperado: "función".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                },
                linea,
                columna,
            )),
        }
    }

    /// Llama a un valor función (global o clausura).
    pub fn llamar_por_valor(
        &mut self,
        func_val: Valor,
        args: &[Valor],
        linea: usize,
        columna: usize,
    ) -> Result<Valor, ErrorEjecucion> {
        self.llamar_valor(func_val, args, linea, columna)
    }

    /// Ejecuta un programa sentencia a sentencia.
    /// Devuelve el valor de la última sentencia de expresión **del nivel superior**, si la hay.
    /// Las sentencias internas de bloques, ramas o ciclos no producen valor hacia fuera
    /// (ADR-0007 §1.6).
    ///
    /// Instala un contexto de ejecución aislado (canales/tareas) para evitar
    /// interferencia entre ejecuciones paralelas (Fase 02).
    pub fn ejecutar_programa(
        &mut self,
        sentencias: &[Sentencia],
    ) -> Result<Option<Valor>, ErrorEjecucion> {
        let _ctx = instalar_contexto_ejecucion();
        self.registrar_nominales(sentencias);
        // Primer pase: izar las funciones de nivel superior. Así el evaluador
        // coincide con el analizador semántico (llamadas anticipadas y
        // recursión entre funciones declaradas después).
        self.izar_funciones(sentencias)?;
        self.ejecutar_sentencias(sentencias)
    }

    fn registrar_nominales(&mut self, sentencias: &[Sentencia]) {
        for s in sentencias {
            self.registrar_nominal_sentencia(s);
        }
    }

    fn registrar_nominal_sentencia(&mut self, s: &Sentencia) {
        match s {
            Sentencia::Estructura { nombre, campos, .. } => {
                if self.nominales.contains_key(nombre) || self.nominales_enum.contains_key(nombre) {
                    return;
                }
                let id = self.siguiente_nominal_id;
                self.siguiente_nominal_id = self.siguiente_nominal_id.saturating_add(1);
                let nombres: Vec<String> = campos.iter().map(|c| c.nombre.clone()).collect();
                self.nominales.insert(nombre.clone(), (id, nombres));
            }
            Sentencia::Enumeracion {
                nombre, variantes, ..
            } => {
                if self.nominales.contains_key(nombre) || self.nominales_enum.contains_key(nombre) {
                    return;
                }
                let id = self.siguiente_nominal_id;
                self.siguiente_nominal_id = self.siguiente_nominal_id.saturating_add(1);
                let mut vars = HashMap::new();
                for (i, v) in variantes.iter().enumerate() {
                    vars.insert(v.nombre.clone(), (i as u32, v.payload.len()));
                }
                self.nominales_enum.insert(nombre.clone(), (id, vars));
            }
            Sentencia::Exportar { sentencia, .. } => self.registrar_nominal_sentencia(sentencia),
            Sentencia::Bloque(ss) => {
                for st in ss {
                    self.registrar_nominal_sentencia(st);
                }
            }
            _ => {}
        }
    }

    /// Registra las funciones declaradas en el nivel superior de un programa o
    /// módulo. Ignora duplicados: el segundo registro detecta el error igual
    /// que el primero (se marca en `funciones_izadas` en orden de declaración).
    fn izar_funciones(&mut self, sentencias: &[Sentencia]) -> Result<(), ErrorEjecucion> {
        for s in sentencias {
            match s {
                Sentencia::Funcion {
                    nombre,
                    parametros,
                    tipo_retorno,
                    cuerpo,
                    linea,
                    columna,
                    ..
                } => {
                    if NOMBRES_RESERVADOS.contains(&nombre.as_str()) {
                        return Err(error(
                            CausaError::NombreReservado {
                                nombre: nombre.clone(),
                            },
                            *linea,
                            *columna,
                        ));
                    }
                    if self.funciones.contains_key(nombre) {
                        return Err(error(
                            CausaError::DeclaracionDuplicada(nombre.clone()),
                            *linea,
                            *columna,
                        ));
                    }
                    self.funciones_izadas.insert(nombre.clone());
                    self.funciones.insert(
                        nombre.clone(),
                        FuncionDef {
                            nombre: nombre.clone(),
                            parametros: parametros.clone(),
                            tipo_retorno_anotado: tipo_retorno.clone(),
                            cuerpo: cuerpo.clone(),
                            linea: *linea,
                            columna: *columna,
                            tipo_retorno: None,
                            tipos_parametros_inferidos: None,
                        },
                    );
                }
                Sentencia::Exportar { sentencia, .. } => {
                    let (nombre, parametros, tipo_retorno, cuerpo, linea, columna) =
                        match sentencia.as_ref() {
                            Sentencia::Funcion {
                                nombre,
                                parametros,
                                tipo_retorno,
                                cuerpo,
                                linea,
                                columna,
                                ..
                            } => (nombre, parametros, tipo_retorno, cuerpo, *linea, *columna),
                            _ => continue,
                        };
                    if NOMBRES_RESERVADOS.contains(&nombre.as_str()) {
                        return Err(error(
                            CausaError::NombreReservado {
                                nombre: nombre.clone(),
                            },
                            linea,
                            columna,
                        ));
                    }
                    if self.funciones.contains_key(nombre) {
                        return Err(error(
                            CausaError::DeclaracionDuplicada(nombre.clone()),
                            linea,
                            columna,
                        ));
                    }
                    self.funciones_izadas.insert(nombre.clone());
                    self.funciones.insert(
                        nombre.clone(),
                        FuncionDef {
                            nombre: nombre.clone(),
                            parametros: parametros.clone(),
                            tipo_retorno_anotado: tipo_retorno.clone(),
                            cuerpo: cuerpo.clone(),
                            linea,
                            columna,
                            tipo_retorno: None,
                            tipos_parametros_inferidos: None,
                        },
                    );
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Ejecuta el cuerpo de un bloque en un ámbito propio (ADR-0007 §1.6).
    /// El valor de las expresiones internas no se propaga al exterior.
    fn ejecutar_bloque(&mut self, sentencias: &[Sentencia]) -> Result<(), ErrorEjecucion> {
        self.ambitos.push(HashMap::new());
        let r = self.ejecutar_sentencias(sentencias);
        self.ambitos.pop();
        r.map(|_| ())
    }

    fn ejecutar_funcion(
        &mut self,
        sentencias: &[Sentencia],
        nombre_funcion: &str,
    ) -> Result<Option<Valor>, ErrorEjecucion> {
        self.ambitos.push(HashMap::new());
        let prev = self.en_funcion;
        self.en_funcion = true;
        let r = self.ejecutar_funcion_sentencias(sentencias, nombre_funcion);
        self.en_funcion = prev;
        self.ambitos.pop();
        r
    }

    fn ejecutar_asignacion_campo(
        &mut self,
        objeto: &Expresion,
        campo: &str,
        valor: Expresion,
        linea: usize,
        columna: usize,
    ) -> Result<(), ErrorEjecucion> {
        let Expresion::Variable {
            nombre: base_nombre,
            ..
        } = objeto
        else {
            return Err(error(
                CausaError::NoSoportado {
                    mensaje: "forma de lvalue no soportada en Fase 08 v1: se admite solo `id.campo = expr`".to_string(),
                },
                linea,
                columna,
            ));
        };
        let Some((idx_ambito, info)) = self.localizar_info(base_nombre) else {
            return Err(error(
                CausaError::VariableNoDefinida(base_nombre.clone()),
                linea,
                columna,
            ));
        };
        if !info.mutable {
            return Err(error(
                CausaError::ReasignacionInmutable {
                    nombre: base_nombre.clone(),
                },
                linea,
                columna,
            ));
        }
        // C2: resolver proyección, luego evaluar RHS, luego mutar.
        let valor_base = deref_celda_ref(&info.valor);
        let tipo_id = match &valor_base {
            Valor::EstructuraNominal { tipo_id, .. } => *tipo_id,
            _ => {
                return Err(error(
                    CausaError::ConstruccionNominalInvalida {
                        tipo: "<no-nominal>".to_string(),
                        detalle: "asignación de campo sobre valor no nominal".to_string(),
                    },
                    linea,
                    columna,
                ));
            }
        };
        let layout_nombres = self
            .nominales
            .values()
            .find(|(id, _)| *id == tipo_id)
            .map(|(_, cs)| cs.clone());
        let Some(nombres) = layout_nombres else {
            return Err(error(
                CausaError::ConstruccionNominalInvalida {
                    tipo: "<nominal>".to_string(),
                    detalle: "layout nominal no encontrado".to_string(),
                },
                linea,
                columna,
            ));
        };
        let Some(campo_idx) = nombres.iter().position(|n| n == campo) else {
            return Err(error(
                CausaError::CampoStructDesconocido {
                    campo: campo.to_string(),
                    tipo: "<nominal>".to_string(),
                },
                linea,
                columna,
            ));
        };
        let _ = nombres;
        let nuevo_val = evaluar_con(&valor, self)?;
        // Mutar in-place
        let ambito = &mut self.ambitos[idx_ambito];
        if let Some(var_info) = ambito.get_mut(base_nombre) {
            match &mut var_info.valor {
                Valor::Celda(c) => {
                    let mut guard = c.lock().unwrap_or_else(|e| e.into_inner());
                    if let Valor::EstructuraNominal { campos, .. } = &mut *guard
                        && campo_idx < campos.len()
                    {
                        campos[campo_idx] = nuevo_val;
                        return Ok(());
                    }
                }
                Valor::EstructuraNominal { campos, .. } if campo_idx < campos.len() => {
                    campos[campo_idx] = nuevo_val;
                    return Ok(());
                }
                _ => {}
            }
        }
        Err(error(
            CausaError::ConstruccionNominalInvalida {
                tipo: "<nominal>".to_string(),
                detalle: "no se pudo asignar campo nominal".to_string(),
            },
            linea,
            columna,
        ))
    }

    fn registrar_impl_s8(&mut self, s: &Sentencia) {
        match s {
            Sentencia::ImplementacionInherente { tipo, metodos, .. } => {
                let Some(tipo_id) = self.buscar_tipo_id_nominal(tipo) else {
                    return;
                };
                let mapa = self.metodos_inherentes.entry(tipo_id).or_default();
                for m in metodos {
                    mapa.insert(
                        m.nombre.clone(),
                        MetodoNominalDef {
                            nombre: m.nombre.clone(),
                            receptor: m.receptor.clone(),
                            parametros: m.parametros.clone(),
                            tipo_retorno: m.tipo_retorno.clone(),
                            cuerpo: m.cuerpo.clone(),
                            linea: m.linea,
                            columna: m.columna,
                            publico: m.publico,
                        },
                    );
                }
            }
            Sentencia::ImplementacionRasgo { tipo, metodos, .. } => {
                let Some(tipo_id) = self.buscar_tipo_id_nominal(tipo) else {
                    return;
                };
                let mapa = self.metodos_rasgo.entry(tipo_id).or_default();
                for m in metodos {
                    mapa.insert(
                        m.nombre.clone(),
                        MetodoNominalDef {
                            nombre: m.nombre.clone(),
                            receptor: m.receptor.clone(),
                            parametros: m.parametros.clone(),
                            tipo_retorno: m.tipo_retorno.clone(),
                            cuerpo: m.cuerpo.clone(),
                            linea: m.linea,
                            columna: m.columna,
                            publico: m.publico,
                        },
                    );
                }
            }
            Sentencia::Exportar { sentencia, .. } => self.registrar_impl_s8(sentencia),
            Sentencia::Bloque(ss) => {
                for st in ss {
                    self.registrar_impl_s8(st);
                }
            }
            _ => {}
        }
    }

    fn buscar_tipo_id_nominal(&self, nombre: &str) -> Option<u32> {
        if let Some((id, _)) = self.nominales.get(nombre) {
            return Some(*id);
        }
        if let Some((id, _)) = self.nominales_enum.get(nombre) {
            return Some(*id);
        }
        None
    }

    fn nombre_tipo_nominal_por_id(&self, tipo_id: u32) -> Option<String> {
        for (n, (id, _)) in &self.nominales {
            if *id == tipo_id {
                return Some(n.clone());
            }
        }
        for (n, (id, _)) in &self.nominales_enum {
            if *id == tipo_id {
                return Some(n.clone());
            }
        }
        None
    }

    fn ejecutar_funcion_sentencias(
        &mut self,
        sentencias: &[Sentencia],
        nombre_funcion: &str,
    ) -> Result<Option<Valor>, ErrorEjecucion> {
        for s in sentencias {
            let s = s.clone();
            match s {
                Sentencia::Rasgo { .. } => {}
                s @ Sentencia::ImplementacionInherente { .. }
                | s @ Sentencia::ImplementacionRasgo { .. } => {
                    self.registrar_impl_s8(&s);
                }
                Sentencia::AsignacionCampo {
                    objeto,
                    campo,
                    valor,
                    linea,
                    columna,
                } => {
                    self.ejecutar_asignacion_campo(&objeto, &campo, valor, linea, columna)?;
                }
                Sentencia::Estructura { .. } => {}
                Sentencia::Enumeracion { .. } => {}
                Sentencia::Declaracion {
                    nombre,
                    linea,
                    columna,
                    valor,
                    ref tipo_anotacion,
                    mutable,
                    es_const,
                    publico: _,
                } => {
                    if NOMBRES_RESERVADOS.contains(&nombre.as_str()) {
                        return Err(error(
                            CausaError::NombreReservado {
                                nombre: nombre.clone(),
                            },
                            linea,
                            columna,
                        ));
                    }
                    if self.existe_en_ambito_actual(&nombre) {
                        return Err(error(
                            CausaError::DeclaracionDuplicada(nombre.clone()),
                            linea,
                            columna,
                        ));
                    }
                    let v = evaluar_con(&valor, self)?;
                    // Convertir y validar contra el tipo anotado si existe.
                    let v = if let Some(tipo_anotado) = tipo_anotacion {
                        let tipo_obtenido = v.nombre_tipo();
                        match convertir_a_tipo_anotado(
                            v,
                            tipo_anotado,
                            &self.nominales,
                            &self.nominales_enum,
                        ) {
                            Some(convertido) => convertido,
                            None => {
                                return Err(error(
                                    CausaError::AsignacionIncompatible {
                                        esperado: tipo_anotado.nombre(),
                                        obtenido: tipo_obtenido.to_string(),
                                    },
                                    linea,
                                    columna,
                                ));
                            }
                        }
                    } else {
                        v
                    };
                    self.insertar_variable(
                        nombre.clone(),
                        VariableInfo {
                            valor: v,
                            tipo_declarado: tipo_anotacion.clone(),
                            mutable,
                            es_const,
                        },
                    );
                }
                Sentencia::Asignacion {
                    nombre,
                    linea,
                    columna,
                    valor,
                } => {
                    let nuevo = evaluar_con(&valor, self)?;
                    let nuevo_tipo = nuevo.nombre_tipo();
                    let nominales = self.nominales.clone();
                    let nominales_enum = self.nominales_enum.clone();
                    // Buscar la variable y verificar mutabilidad
                    let Some((idx, info)) = self.localizar_info(&nombre) else {
                        return Err(error(
                            CausaError::VariableNoDefinida(nombre.clone()),
                            linea,
                            columna,
                        ));
                    };
                    // Verificar mutabilidad
                    if !info.mutable {
                        return Err(error(
                            CausaError::ReasignacionInmutable {
                                nombre: nombre.clone(),
                            },
                            linea,
                            columna,
                        ));
                    }
                    // Verificar compatibilidad de tipo (según el tipo declarado si lo hay).
                    let info_clone = info.clone();
                    let Some(ajustado) =
                        convertir_para_variable(&info_clone, nuevo, &nominales, &nominales_enum)
                    else {
                        return Err(error(
                            CausaError::AsignacionIncompatible {
                                esperado: deref_celda_ref(&info_clone.valor).nombre_tipo().into(),
                                obtenido: nuevo_tipo.to_string(),
                            },
                            linea,
                            columna,
                        ));
                    };
                    let slot = &mut self.ambitos[idx].get_mut(&nombre).unwrap().valor;
                    match slot {
                        Valor::Celda(c) => {
                            *c.lock().unwrap_or_else(|e| e.into_inner()) = ajustado;
                        }
                        _ => {
                            *slot = ajustado;
                        }
                    }
                }
                Sentencia::AsignacionIndice {
                    objeto,
                    indice,
                    valor,
                    linea,
                    columna,
                } => {
                    let (var_nombre, base_linea, base_columna) = match objeto.as_ref() {
                        Expresion::Variable {
                            nombre,
                            linea,
                            columna,
                        } => (nombre.clone(), *linea, *columna),
                        _ => {
                            return Err(error(
                                CausaError::AsignacionIncompatible {
                                    esperado: "variable".into(),
                                    obtenido: "expresión no asignable".to_string(),
                                },
                                linea,
                                columna,
                            ));
                        }
                    };
                    let Some((idx_amb, info)) = localizar_info_entorno(self, &var_nombre) else {
                        return Err(error(
                            CausaError::VariableNoDefinida(var_nombre.clone()),
                            base_linea,
                            base_columna,
                        ));
                    };
                    if !info.mutable {
                        return Err(error(
                            CausaError::AsignacionIncompatible {
                                esperado: "variable inmutable (dato/const)".into(),
                                obtenido: "intento de reasignación".to_string(),
                            },
                            base_linea,
                            base_columna,
                        ));
                    }
                    let idxv = evaluar_con(&indice, self)?;
                    let i = match idxv {
                        Valor::Entero(n) => n,
                        _ => {
                            return Err(error(
                                CausaError::AsignacionIncompatible {
                                    esperado: "índice entero".into(),
                                    obtenido: idxv.nombre_tipo().to_string(),
                                },
                                linea,
                                columna,
                            ));
                        }
                    };
                    if i < 0 {
                        return Err(error(
                            CausaError::AsignacionIncompatible {
                                esperado: "índice válido".into(),
                                obtenido: "índice negativo".to_string(),
                            },
                            linea,
                            columna,
                        ));
                    }
                    let idx_usize = i as usize;
                    let nuevo = evaluar_con(&valor, self)?;
                    let valor_actual = deref_celda_ref(&info.valor);
                    let actual = match &valor_actual {
                        Valor::Arreglo(v) | Valor::Lista(v) => {
                            if idx_usize >= v.len() {
                                return Err(error(
                                    CausaError::AsignacionIncompatible {
                                        esperado: "índice válido".into(),
                                        obtenido: "fuera de rango".to_string(),
                                    },
                                    linea,
                                    columna,
                                ));
                            }
                            v[idx_usize].clone()
                        }
                        _ => {
                            return Err(error(
                                CausaError::AsignacionIncompatible {
                                    esperado: "arreglo o lista".into(),
                                    obtenido: valor_actual.nombre_tipo().to_string(),
                                },
                                linea,
                                columna,
                            ));
                        }
                    };
                    let Some(ajustado) = convertir_para_tipo(&actual, nuevo) else {
                        return Err(error(
                            CausaError::AsignacionIncompatible {
                                esperado: actual.nombre_tipo().into(),
                                obtenido: "tipo incompatible".to_string(),
                            },
                            linea,
                            columna,
                        ));
                    };
                    if let Some(info_mut) = self.ambitos[idx_amb].get_mut(&var_nombre) {
                        match &mut info_mut.valor {
                            Valor::Celda(c) => {
                                let mut guard = c.lock().unwrap_or_else(|e| e.into_inner());
                                if let Valor::Arreglo(v) | Valor::Lista(v) = &mut *guard
                                    && idx_usize < v.len()
                                {
                                    v[idx_usize] = ajustado;
                                }
                            }
                            Valor::Arreglo(v) | Valor::Lista(v) if idx_usize < v.len() => {
                                v[idx_usize] = ajustado;
                            }
                            _ => {}
                        }
                    }
                }
                Sentencia::Si {
                    condicion,
                    rama_si,
                    rama_sino,
                    ..
                } => {
                    let c = evaluar_con(&condicion, self)?;
                    let es_verdadero = match c {
                        Valor::Logico(b) => b,
                        _ => {
                            let (linea, columna) = ubicacion(&condicion);
                            return Err(error(
                                CausaError::CondicionNoLogica {
                                    obtenido: c.nombre_tipo(),
                                },
                                linea,
                                columna,
                            ));
                        }
                    };
                    if es_verdadero {
                        match self.ejecutar_bloque_funcion(&rama_si, nombre_funcion) {
                            Ok(Some(v)) => return Ok(Some(v)),
                            Ok(None) => {}
                            Err(e) => return Err(e),
                        }
                    } else if let Some(rama) = rama_sino {
                        match self.ejecutar_bloque_funcion(&rama, nombre_funcion) {
                            Ok(Some(v)) => return Ok(Some(v)),
                            Ok(None) => {}
                            Err(e) => return Err(e),
                        }
                    }
                }
                Sentencia::Mientras {
                    condicion, cuerpo, ..
                } => {
                    let mut iteraciones = 0usize;
                    loop {
                        let c = evaluar_con(&condicion, self)?;
                        let es_verdadero = match c {
                            Valor::Logico(b) => b,
                            _ => {
                                let (linea, columna) = ubicacion(&condicion);
                                return Err(error(
                                    CausaError::CondicionNoLogica {
                                        obtenido: c.nombre_tipo(),
                                    },
                                    linea,
                                    columna,
                                ));
                            }
                        };
                        if !es_verdadero {
                            break;
                        }
                        iteraciones += 1;
                        if iteraciones > LIMITE_ITERACIONES {
                            let (linea, columna) = ubicacion(&condicion);
                            return Err(error(
                                CausaError::LimiteIteraciones {
                                    limite: LIMITE_ITERACIONES,
                                },
                                linea,
                                columna,
                            ));
                        }
                        match self.ejecutar_bloque_funcion(&cuerpo, nombre_funcion) {
                            Ok(Some(v)) => return Ok(Some(v)),
                            Ok(None) => {}
                            Err(e) => match e.causa.as_ref() {
                                CausaError::SenalRomper => break,
                                CausaError::SenalContinuar => {}
                                _ => return Err(e),
                            },
                        }
                    }
                }
                Sentencia::Bloque(sentencias) => {
                    match self.ejecutar_bloque_funcion(&sentencias, nombre_funcion) {
                        Ok(Some(v)) => return Ok(Some(v)),
                        Ok(None) => {}
                        Err(e) => return Err(e),
                    };
                }
                Sentencia::Importar {
                    ruta,
                    alias,
                    linea,
                    columna,
                } => {
                    let base_proyecto = self
                        .cargador
                        .as_ref()
                        .and_then(|c| c.lock().ok().map(|g| g.root().to_path_buf()));
                    let ruta_path = resolver_modulo(&ruta, base_proyecto.as_deref());
                    let modulo = {
                        let cache = CACHE_MODULOS.lock().unwrap_or_else(|e| e.into_inner());
                        if let Some(m) = cache.get(&ruta_path) {
                            m.clone()
                        } else {
                            drop(cache);
                            {
                                let mut guard =
                                    IMPORTANDO.lock().unwrap_or_else(|e| e.into_inner());
                                if !guard.insert(ruta_path.clone()) {
                                    return Err(error(
                                        CausaError::ErrorDeArchivo {
                                            ruta: ruta.clone(),
                                            detalle: "ciclo de importación".to_string(),
                                        },
                                        linea,
                                        columna,
                                    ));
                                }
                            }
                            let fuente = match fs::read_to_string(&ruta_path) {
                                Ok(f) => f,
                                Err(e) => {
                                    IMPORTANDO
                                        .lock()
                                        .unwrap_or_else(|e| e.into_inner())
                                        .remove(&ruta_path);
                                    return Err(error(
                                        CausaError::ErrorDeArchivo {
                                            ruta: ruta.clone(),
                                            detalle: e.to_string(),
                                        },
                                        linea,
                                        columna,
                                    ));
                                }
                            };
                            let tokens = match Lexer::nuevo(&fuente).tokenizar() {
                                Ok(t) => t,
                                Err(e) => {
                                    IMPORTANDO
                                        .lock()
                                        .unwrap_or_else(|e| e.into_inner())
                                        .remove(&ruta_path);
                                    return Err(error(
                                        CausaError::ErrorDeArchivo {
                                            ruta: ruta.clone(),
                                            detalle: e.to_string(),
                                        },
                                        linea,
                                        columna,
                                    ));
                                }
                            };
                            let sentencias = match Parser::nuevo(tokens).parsear_programa() {
                                Ok(s) => s,
                                Err(e) => {
                                    IMPORTANDO
                                        .lock()
                                        .unwrap_or_else(|e| e.into_inner())
                                        .remove(&ruta_path);
                                    return Err(error(
                                        CausaError::ErrorDeArchivo {
                                            ruta: ruta.clone(),
                                            detalle: e.to_string(),
                                        },
                                        linea,
                                        columna,
                                    ));
                                }
                            };
                            let mut env_mod = Entorno::nueva();
                            let resultado = env_mod.ejecutar_programa(&sentencias);
                            IMPORTANDO
                                .lock()
                                .unwrap_or_else(|e| e.into_inner())
                                .remove(&ruta_path);
                            resultado?;
                            let mut cache = CACHE_MODULOS.lock().unwrap_or_else(|e| e.into_inner());
                            cache.insert(ruta_path.clone(), env_mod.clone());
                            env_mod
                        }
                    };
                    let exportar_todo = modulo.exportaciones.is_empty();
                    for (nombre, func) in &modulo.funciones {
                        if exportar_todo || modulo.exportaciones.contains(nombre) {
                            let destino = if let Some(alias) = &alias {
                                format!("{}_{}", alias, nombre)
                            } else {
                                nombre.clone()
                            };
                            self.funciones.insert(destino, func.clone());
                        }
                    }
                    if let Some(ambito) = modulo.ambitos.first() {
                        for (nombre, info) in ambito {
                            if exportar_todo || modulo.exportaciones.contains(nombre) {
                                let destino = if let Some(alias) = &alias {
                                    format!("{}_{}", alias, nombre)
                                } else {
                                    nombre.clone()
                                };
                                self.ambitos[0].insert(destino, info.clone());
                            }
                        }
                    }
                }

                Sentencia::Exportar { sentencia, .. } => {
                    let nombre_exportado = match &*sentencia {
                        Sentencia::Declaracion { nombre, .. } => Some(nombre.clone()),
                        Sentencia::Funcion { nombre, .. } => Some(nombre.clone()),
                        _ => None,
                    };
                    let resultado =
                        self.ejecutar_funcion_sentencias(&[*sentencia.clone()], nombre_funcion);
                    if let Some(nombre) = nombre_exportado {
                        self.exportaciones.insert(nombre);
                    }
                    if let Some(v) = resultado? {
                        return Ok(Some(v));
                    }
                }
                Sentencia::Mostrar { valor, .. } => {
                    let v = evaluar_con(&valor, self)?;
                    emitir_salida(&v.to_string(), true);
                }
                Sentencia::MostrarSinSalto { valor, .. } => {
                    let v = evaluar_con(&valor, self)?;
                    emitir_salida(&v.to_string(), false);
                }
                Sentencia::Funcion {
                    nombre,
                    parametros,
                    tipo_retorno: _,
                    cuerpo,
                    linea,
                    columna,
                    ..
                } => {
                    if self.existe_en_ambito_actual(&nombre) {
                        return Err(error(
                            CausaError::DeclaracionDuplicada(nombre.clone()),
                            linea,
                            columna,
                        ));
                    }
                    self.celda_wrap_mutables();
                    let capturado = Arc::new(Mutex::new(self.clone()));
                    self.insertar_variable(
                        nombre.clone(),
                        VariableInfo {
                            valor: Valor::FuncionClausura {
                                parametros: parametros.clone(),
                                cuerpo: cuerpo.clone(),
                                entorno: capturado,
                            },
                            tipo_declarado: None,
                            mutable: true,
                            es_const: false,
                        },
                    );
                }
                Sentencia::Retorno {
                    valor,
                    linea,
                    columna,
                    ..
                } => {
                    if let Some(v) = valor {
                        let mut resultado = evaluar_con(&v, self)?;
                        if let Some(tipo_esperado) = self
                            .funciones
                            .get(nombre_funcion)
                            .and_then(|f| f.tipo_retorno_anotado.as_ref())
                        {
                            let obtenido = resultado.nombre_tipo().to_string();
                            resultado = convertir_a_tipo_anotado(
                                resultado,
                                tipo_esperado,
                                &self.nominales,
                                &self.nominales_enum,
                            )
                            .ok_or_else(|| {
                                error(
                                    CausaError::RetornoIncompatibleConAnotacion {
                                        funcion: nombre_funcion.into(),
                                        esperado: tipo_esperado.nombre(),
                                        obtenido,
                                    },
                                    linea,
                                    columna,
                                )
                            })?;
                        }
                        return Ok(Some(resultado));
                    } else {
                        return Err(error(
                            CausaError::RetornoAusente {
                                funcion: nombre_funcion.into(),
                            },
                            linea,
                            columna,
                        ));
                    }
                }
                Sentencia::ParaCada {
                    variable,
                    iterable,
                    cuerpo,
                    linea,
                    columna,
                } => {
                    let variable_iterable = match iterable {
                        Expresion::Variable { ref nombre, .. } => Some(nombre.clone()),
                        _ => None,
                    };
                    let snapshot_iterable = if let Some(nombre) = &variable_iterable {
                        evaluar_con(
                            &Expresion::Variable {
                                nombre: nombre.clone(),
                                linea,
                                columna,
                            },
                            self,
                        )
                        .ok()
                    } else {
                        None
                    };

                    let valores = match evaluar_con(&iterable, self)? {
                        Valor::Arreglo(v) | Valor::Lista(v) => v,
                        Valor::Texto(s) => s.chars().map(|c| Valor::Texto(c.to_string())).collect(),
                        otro => {
                            return Err(error(
                                CausaError::IteracionSobreNoColeccion {
                                    obtenido: otro.nombre_tipo(),
                                },
                                linea,
                                columna,
                            ));
                        }
                    };

                    for item in valores {
                        self.ambitos.push(HashMap::new());
                        self.insertar_variable(
                            variable.clone(),
                            VariableInfo {
                                valor: item,
                                tipo_declarado: None,
                                mutable: false,
                                es_const: false,
                            },
                        );
                        let resultado = self.ejecutar_bloque_funcion(&cuerpo, nombre_funcion);

                        if let (Some(nombre), Some(snapshot)) =
                            (&variable_iterable, &snapshot_iterable)
                            && let Ok(actual) = evaluar_con(
                                &Expresion::Variable {
                                    nombre: nombre.clone(),
                                    linea,
                                    columna,
                                },
                                self,
                            )
                            && actual != *snapshot
                        {
                            self.ambitos.pop();
                            return Err(error(
                                CausaError::ModificacionDuranteIteracion {
                                    variable: nombre.clone(),
                                },
                                linea,
                                columna,
                            ));
                        }

                        self.ambitos.pop();
                        match resultado {
                            Ok(Some(v)) => return Ok(Some(v)),
                            Ok(None) => {}
                            Err(e) => match e.causa.as_ref() {
                                CausaError::SenalRomper => break,
                                CausaError::SenalContinuar => continue,
                                _ => {
                                    return Err(e);
                                }
                            },
                        }
                    }
                }
                Sentencia::Romper { linea, columna } => {
                    return Err(error(CausaError::SenalRomper, linea, columna));
                }
                Sentencia::Continuar { linea, columna } => {
                    return Err(error(CausaError::SenalContinuar, linea, columna));
                }
                Sentencia::IntentarRescatar {
                    cuerpo_intentar,
                    variable_error,
                    cuerpo_rescatar,
                    linea: _,
                    columna: _,
                } => {
                    let resultado = self.ejecutar_bloque_funcion(&cuerpo_intentar, nombre_funcion);
                    match resultado {
                        Ok(Some(v)) => return Ok(Some(v)),
                        Ok(None) => {}
                        Err(err) => {
                            if matches!(
                                err.causa.as_ref(),
                                CausaError::SenalRomper | CausaError::SenalContinuar
                            ) {
                                return Err(err);
                            }
                            if let Some(nombre) = variable_error {
                                self.ambitos.push(HashMap::new());
                                self.insertar_variable(
                                    nombre.clone(),
                                    VariableInfo {
                                        valor: Valor::Texto(err.mensaje.clone()),
                                        tipo_declarado: None,
                                        mutable: true,
                                        es_const: false,
                                    },
                                );
                                let r =
                                    self.ejecutar_bloque_funcion(&cuerpo_rescatar, nombre_funcion);
                                self.ambitos.pop();
                                if let Some(valor) = r? {
                                    return Ok(Some(valor));
                                }
                            } else {
                                // Sin variable de captura, se ejecuta el bloque de rescate sin contexto.
                                let r =
                                    self.ejecutar_bloque_funcion(&cuerpo_rescatar, nombre_funcion);
                                if let Some(valor) = r? {
                                    return Ok(Some(valor));
                                }
                            }
                        }
                    }
                }
                Sentencia::Usar { linea, columna, .. } => {
                    return Err(error(
                        CausaError::ImportacionesNoDisponibles,
                        linea,
                        columna,
                    ));
                }
                Sentencia::Expresion(e) => {
                    let _ = evaluar_expresion_sentencia(&e, self)?;
                }
            }
        }
        Ok(None)
    }

    fn ejecutar_bloque_funcion(
        &mut self,
        sentencias: &[Sentencia],
        nombre_funcion: &str,
    ) -> Result<Option<Valor>, ErrorEjecucion> {
        self.ambitos.push(HashMap::new());
        let r = self.ejecutar_funcion_sentencias(sentencias, nombre_funcion);
        self.ambitos.pop();
        r
    }

    fn ejecutar_sentencias(
        &mut self,
        sentencias: &[Sentencia],
    ) -> Result<Option<Valor>, ErrorEjecucion> {
        let mut ultimo = None;
        for s in sentencias {
            let s = s.clone();
            match s {
                Sentencia::AsignacionCampo {
                    objeto,
                    campo,
                    valor,
                    linea,
                    columna,
                } => {
                    self.ejecutar_asignacion_campo(&objeto, &campo, valor, linea, columna)?;
                }
                Sentencia::Estructura { .. } => {}
                Sentencia::Enumeracion { .. } => {}
                Sentencia::Rasgo { .. } => {}
                s @ Sentencia::ImplementacionInherente { .. }
                | s @ Sentencia::ImplementacionRasgo { .. } => {
                    self.registrar_impl_s8(&s);
                }
                Sentencia::Declaracion {
                    nombre,
                    linea,
                    columna,
                    valor,
                    ref tipo_anotacion,
                    mutable,
                    es_const,
                    publico: _,
                } => {
                    if NOMBRES_RESERVADOS.contains(&nombre.as_str()) {
                        return Err(error(
                            CausaError::NombreReservado {
                                nombre: nombre.clone(),
                            },
                            linea,
                            columna,
                        ));
                    }
                    if self.existe_en_ambito_actual(&nombre) {
                        return Err(error(
                            CausaError::DeclaracionDuplicada(nombre.clone()),
                            linea,
                            columna,
                        ));
                    }
                    let v = evaluar_con(&valor, self)?;
                    // Convertir y validar contra el tipo anotado si existe.
                    let v = if let Some(tipo_anotado) = tipo_anotacion {
                        let tipo_obtenido = v.nombre_tipo();
                        match convertir_a_tipo_anotado(
                            v,
                            tipo_anotado,
                            &self.nominales,
                            &self.nominales_enum,
                        ) {
                            Some(convertido) => convertido,
                            None => {
                                return Err(error(
                                    CausaError::AsignacionIncompatible {
                                        esperado: tipo_anotado.nombre(),
                                        obtenido: tipo_obtenido.to_string(),
                                    },
                                    linea,
                                    columna,
                                ));
                            }
                        }
                    } else {
                        v
                    };
                    self.insertar_variable(
                        nombre.clone(),
                        VariableInfo {
                            valor: v,
                            tipo_declarado: tipo_anotacion.clone(),
                            mutable,
                            es_const,
                        },
                    );
                }
                Sentencia::Asignacion {
                    nombre,
                    linea,
                    columna,
                    valor,
                } => {
                    let nuevo = evaluar_con(&valor, self)?;
                    let nuevo_tipo = nuevo.nombre_tipo();
                    let nominales = self.nominales.clone();
                    let nominales_enum = self.nominales_enum.clone();
                    // Buscar la variable y verificar mutabilidad
                    let Some((idx, info)) = self.localizar_info(&nombre) else {
                        return Err(error(
                            CausaError::VariableNoDefinida(nombre.clone()),
                            linea,
                            columna,
                        ));
                    };
                    // Verificar mutabilidad
                    if !info.mutable {
                        return Err(error(
                            CausaError::ReasignacionInmutable {
                                nombre: nombre.clone(),
                            },
                            linea,
                            columna,
                        ));
                    }
                    // Verificar compatibilidad de tipo (según el tipo declarado si lo hay).
                    let info_clone = info.clone();
                    let Some(ajustado) =
                        convertir_para_variable(&info_clone, nuevo, &nominales, &nominales_enum)
                    else {
                        return Err(error(
                            CausaError::AsignacionIncompatible {
                                esperado: deref_celda_ref(&info_clone.valor).nombre_tipo().into(),
                                obtenido: nuevo_tipo.to_string(),
                            },
                            linea,
                            columna,
                        ));
                    };
                    let slot = &mut self.ambitos[idx].get_mut(&nombre).unwrap().valor;
                    match slot {
                        Valor::Celda(c) => {
                            *c.lock().unwrap_or_else(|e| e.into_inner()) = ajustado;
                        }
                        _ => {
                            *slot = ajustado;
                        }
                    }
                }
                Sentencia::Funcion {
                    nombre,
                    parametros,
                    tipo_retorno,
                    cuerpo,
                    linea,
                    columna,
                    ..
                } => {
                    // Verificar nombre reservado de builtin (ADR-0013 §3.1)
                    if NOMBRES_RESERVADOS.contains(&nombre.as_str()) {
                        return Err(error(
                            CausaError::NombreReservado {
                                nombre: nombre.clone(),
                            },
                            linea,
                            columna,
                        ));
                    }
                    if self.en_funcion {
                        // Función anidada: crear clausura capturando el entorno actual.
                        if self.existe_en_ambito_actual(&nombre) {
                            return Err(error(
                                CausaError::DeclaracionDuplicada(nombre.clone()),
                                linea,
                                columna,
                            ));
                        }
                        self.celda_wrap_mutables();
                        let capturado = Arc::new(Mutex::new(self.clone()));
                        self.insertar_variable(
                            nombre.clone(),
                            VariableInfo {
                                valor: Valor::FuncionClausura {
                                    parametros: parametros.clone(),
                                    cuerpo: cuerpo.clone(),
                                    entorno: capturado,
                                },
                                tipo_declarado: None,
                                mutable: true,
                                es_const: false,
                            },
                        );
                    } else {
                        if self.funciones_izadas.remove(&nombre) {
                            // Función ya izada al inicio del programa; el
                            // registro en este pase es idempotente.
                        } else if self.funciones.contains_key(&nombre) {
                            return Err(error(
                                CausaError::DeclaracionDuplicada(nombre.clone()),
                                linea,
                                columna,
                            ));
                        }
                        self.funciones.insert(
                            nombre.clone(),
                            FuncionDef {
                                nombre: nombre.clone(),
                                parametros: parametros.clone(),
                                tipo_retorno_anotado: tipo_retorno.clone(),
                                cuerpo: cuerpo.clone(),
                                linea,
                                columna,
                                tipo_retorno: None,
                                tipos_parametros_inferidos: None,
                            },
                        );
                    }
                }
                Sentencia::Importar {
                    ruta,
                    alias,
                    linea,
                    columna,
                } => {
                    let base_proyecto = self
                        .cargador
                        .as_ref()
                        .and_then(|c| c.lock().ok().map(|g| g.root().to_path_buf()));
                    let ruta_path = resolver_modulo(&ruta, base_proyecto.as_deref());
                    let modulo = {
                        let cache = CACHE_MODULOS.lock().unwrap_or_else(|e| e.into_inner());
                        if let Some(m) = cache.get(&ruta_path) {
                            m.clone()
                        } else {
                            drop(cache);
                            {
                                let mut guard =
                                    IMPORTANDO.lock().unwrap_or_else(|e| e.into_inner());
                                if !guard.insert(ruta_path.clone()) {
                                    return Err(error(
                                        CausaError::ErrorDeArchivo {
                                            ruta: ruta.clone(),
                                            detalle: "ciclo de importación".to_string(),
                                        },
                                        linea,
                                        columna,
                                    ));
                                }
                            }
                            let fuente = match fs::read_to_string(&ruta_path) {
                                Ok(f) => f,
                                Err(e) => {
                                    IMPORTANDO
                                        .lock()
                                        .unwrap_or_else(|e| e.into_inner())
                                        .remove(&ruta_path);
                                    return Err(error(
                                        CausaError::ErrorDeArchivo {
                                            ruta: ruta.clone(),
                                            detalle: e.to_string(),
                                        },
                                        linea,
                                        columna,
                                    ));
                                }
                            };
                            let tokens = match Lexer::nuevo(&fuente).tokenizar() {
                                Ok(t) => t,
                                Err(e) => {
                                    IMPORTANDO
                                        .lock()
                                        .unwrap_or_else(|e| e.into_inner())
                                        .remove(&ruta_path);
                                    return Err(error(
                                        CausaError::ErrorDeArchivo {
                                            ruta: ruta.clone(),
                                            detalle: e.to_string(),
                                        },
                                        linea,
                                        columna,
                                    ));
                                }
                            };
                            let sentencias = match Parser::nuevo(tokens).parsear_programa() {
                                Ok(s) => s,
                                Err(e) => {
                                    IMPORTANDO
                                        .lock()
                                        .unwrap_or_else(|e| e.into_inner())
                                        .remove(&ruta_path);
                                    return Err(error(
                                        CausaError::ErrorDeArchivo {
                                            ruta: ruta.clone(),
                                            detalle: e.to_string(),
                                        },
                                        linea,
                                        columna,
                                    ));
                                }
                            };
                            let mut env_mod = Entorno::nueva();
                            let resultado = env_mod.ejecutar_programa(&sentencias);
                            IMPORTANDO
                                .lock()
                                .unwrap_or_else(|e| e.into_inner())
                                .remove(&ruta_path);
                            resultado?;
                            let mut cache = CACHE_MODULOS.lock().unwrap_or_else(|e| e.into_inner());
                            cache.insert(ruta_path.clone(), env_mod.clone());
                            env_mod
                        }
                    };
                    let exportar_todo = modulo.exportaciones.is_empty();
                    for (nombre, func) in &modulo.funciones {
                        if exportar_todo || modulo.exportaciones.contains(nombre) {
                            let destino = if let Some(alias) = &alias {
                                format!("{}_{}", alias, nombre)
                            } else {
                                nombre.clone()
                            };
                            self.funciones.insert(destino, func.clone());
                        }
                    }
                    if let Some(ambito) = modulo.ambitos.first() {
                        for (nombre, info) in ambito {
                            if exportar_todo || modulo.exportaciones.contains(nombre) {
                                let destino = if let Some(alias) = &alias {
                                    format!("{}_{}", alias, nombre)
                                } else {
                                    nombre.clone()
                                };
                                self.ambitos[0].insert(destino, info.clone());
                            }
                        }
                    }
                }

                Sentencia::Exportar { sentencia, .. } => {
                    let nombre_exportado = match &*sentencia {
                        Sentencia::Declaracion { nombre, .. } => Some(nombre.clone()),
                        Sentencia::Funcion { nombre, .. } => Some(nombre.clone()),
                        _ => None,
                    };
                    let resultado = self.ejecutar_sentencias(&[*sentencia.clone()]);
                    if let Some(nombre) = nombre_exportado {
                        self.exportaciones.insert(nombre);
                    }
                    resultado?;
                }
                Sentencia::Mostrar { valor, .. } => {
                    let v = evaluar_con(&valor, self)?;
                    emitir_salida(&v.to_string(), true);
                }
                Sentencia::MostrarSinSalto { valor, .. } => {
                    let v = evaluar_con(&valor, self)?;
                    emitir_salida(&v.to_string(), false);
                }
                Sentencia::Retorno { linea, columna, .. } => {
                    return Err(error(CausaError::RetornarFueraDeBloque, linea, columna));
                }
                Sentencia::ParaCada {
                    variable,
                    iterable,
                    cuerpo,
                    linea,
                    columna,
                } => {
                    let variable_iterable = match iterable {
                        Expresion::Variable { ref nombre, .. } => Some(nombre.clone()),
                        _ => None,
                    };
                    let snapshot_iterable = if let Some(nombre) = &variable_iterable {
                        evaluar_con(
                            &Expresion::Variable {
                                nombre: nombre.clone(),
                                linea,
                                columna,
                            },
                            self,
                        )
                        .ok()
                    } else {
                        None
                    };

                    let valores = match evaluar_con(&iterable, self)? {
                        Valor::Arreglo(v) | Valor::Lista(v) => v,
                        Valor::Texto(s) => s.chars().map(|c| Valor::Texto(c.to_string())).collect(),
                        otro => {
                            return Err(error(
                                CausaError::IteracionSobreNoColeccion {
                                    obtenido: otro.nombre_tipo(),
                                },
                                linea,
                                columna,
                            ));
                        }
                    };

                    for item in valores {
                        self.ambitos.push(HashMap::new());
                        self.insertar_variable(
                            variable.clone(),
                            VariableInfo {
                                valor: item,
                                tipo_declarado: None,
                                mutable: false,
                                es_const: false,
                            },
                        );
                        let result = self.ejecutar_bloque(&cuerpo);

                        if let (Some(nombre), Some(snapshot)) =
                            (&variable_iterable, &snapshot_iterable)
                            && let Ok(actual) = evaluar_con(
                                &Expresion::Variable {
                                    nombre: nombre.clone(),
                                    linea,
                                    columna,
                                },
                                self,
                            )
                            && actual != *snapshot
                        {
                            self.ambitos.pop();
                            return Err(error(
                                CausaError::ModificacionDuranteIteracion {
                                    variable: nombre.clone(),
                                },
                                linea,
                                columna,
                            ));
                        }

                        self.ambitos.pop();
                        match result {
                            Ok(_) => {}
                            Err(e) => match *e.causa {
                                CausaError::SenalRomper => break,
                                CausaError::SenalContinuar => continue,
                                _ => return Err(e),
                            },
                        }
                    }
                }
                Sentencia::Romper { linea, columna } => {
                    return Err(error(CausaError::SenalRomper, linea, columna));
                }
                Sentencia::Continuar { linea, columna } => {
                    return Err(error(CausaError::SenalContinuar, linea, columna));
                }
                Sentencia::IntentarRescatar {
                    cuerpo_intentar,
                    variable_error,
                    cuerpo_rescatar,
                    linea: _,
                    columna: _,
                } => {
                    let result = self.ejecutar_bloque(&cuerpo_intentar);
                    match result {
                        Ok(_) => {}
                        Err(err) => {
                            if matches!(
                                err.causa.as_ref(),
                                CausaError::SenalRomper | CausaError::SenalContinuar
                            ) {
                                return Err(err);
                            }
                            if let Some(nombre) = variable_error {
                                self.ambitos.push(HashMap::new());
                                self.insertar_variable(
                                    nombre.clone(),
                                    VariableInfo {
                                        valor: Valor::Texto(err.mensaje.clone()),
                                        tipo_declarado: None,
                                        mutable: true,
                                        es_const: false,
                                    },
                                );
                                let r = self.ejecutar_bloque(&cuerpo_rescatar);
                                self.ambitos.pop();
                                r?;
                            } else {
                                self.ejecutar_bloque(&cuerpo_rescatar)?;
                            }
                        }
                    }
                }
                Sentencia::Si {
                    condicion,
                    rama_si,
                    rama_sino,
                    ..
                } => {
                    let c = evaluar_con(&condicion, self)?;
                    let es_verdadero = match c {
                        Valor::Logico(b) => b,
                        _ => {
                            let (linea, columna) = ubicacion(&condicion);
                            return Err(error(
                                CausaError::CondicionNoLogica {
                                    obtenido: c.nombre_tipo(),
                                },
                                linea,
                                columna,
                            ));
                        }
                    };
                    if es_verdadero {
                        self.ejecutar_bloque(&rama_si)?;
                    } else if let Some(rama) = rama_sino {
                        self.ejecutar_bloque(&rama)?;
                    }
                }
                Sentencia::Mientras {
                    condicion, cuerpo, ..
                } => {
                    let mut iteraciones = 0usize;
                    loop {
                        let c = evaluar_con(&condicion, self)?;
                        let es_verdadero = match c {
                            Valor::Logico(b) => b,
                            _ => {
                                let (linea, columna) = ubicacion(&condicion);
                                return Err(error(
                                    CausaError::CondicionNoLogica {
                                        obtenido: c.nombre_tipo(),
                                    },
                                    linea,
                                    columna,
                                ));
                            }
                        };
                        if !es_verdadero {
                            break;
                        }
                        iteraciones += 1;
                        if iteraciones > LIMITE_ITERACIONES {
                            let (linea, columna) = ubicacion(&condicion);
                            return Err(error(
                                CausaError::LimiteIteraciones {
                                    limite: LIMITE_ITERACIONES,
                                },
                                linea,
                                columna,
                            ));
                        }
                        match self.ejecutar_bloque(&cuerpo) {
                            Ok(()) => {}
                            Err(e) => match e.causa.as_ref() {
                                CausaError::SenalRomper => break,
                                CausaError::SenalContinuar => continue,
                                _ => return Err(e),
                            },
                        }
                    }
                }
                Sentencia::Bloque(sentencias) => {
                    self.ejecutar_bloque(&sentencias)?;
                }
                Sentencia::AsignacionIndice {
                    objeto,
                    indice,
                    valor,
                    linea,
                    columna,
                } => {
                    let (var_nombre, base_linea, base_columna) = match objeto.as_ref() {
                        Expresion::Variable {
                            nombre,
                            linea,
                            columna,
                        } => (nombre.clone(), *linea, *columna),
                        _ => {
                            return Err(error(
                                CausaError::AsignacionIncompatible {
                                    esperado: "variable".into(),
                                    obtenido: "expresión no asignable".to_string(),
                                },
                                linea,
                                columna,
                            ));
                        }
                    };
                    let Some((idx_amb, info)) = localizar_info_entorno(self, &var_nombre) else {
                        return Err(error(
                            CausaError::VariableNoDefinida(var_nombre.clone()),
                            base_linea,
                            base_columna,
                        ));
                    };
                    if !info.mutable {
                        return Err(error(
                            CausaError::AsignacionIncompatible {
                                esperado: "variable inmutable (dato/const)".into(),
                                obtenido: "intento de reasignación".to_string(),
                            },
                            base_linea,
                            base_columna,
                        ));
                    }
                    let idxv = evaluar_con(indice.as_ref(), self)?;
                    let i = match idxv {
                        Valor::Entero(n) => n,
                        _ => {
                            return Err(error(
                                CausaError::AsignacionIncompatible {
                                    esperado: "índice entero".into(),
                                    obtenido: idxv.nombre_tipo().to_string(),
                                },
                                linea,
                                columna,
                            ));
                        }
                    };
                    if i < 0 {
                        return Err(error(
                            CausaError::AsignacionIncompatible {
                                esperado: "índice válido".into(),
                                obtenido: "índice negativo".to_string(),
                            },
                            linea,
                            columna,
                        ));
                    }
                    let idx_usize = i as usize;
                    let nuevo = evaluar_con(&valor, self)?;
                    let valor_actual = deref_celda_ref(&info.valor);
                    let actual = match &valor_actual {
                        Valor::Arreglo(v) | Valor::Lista(v) => {
                            if idx_usize >= v.len() {
                                return Err(error(
                                    CausaError::AsignacionIncompatible {
                                        esperado: "índice válido".into(),
                                        obtenido: "fuera de rango".to_string(),
                                    },
                                    linea,
                                    columna,
                                ));
                            }
                            v[idx_usize].clone()
                        }
                        _ => {
                            return Err(error(
                                CausaError::AsignacionIncompatible {
                                    esperado: "arreglo o lista".into(),
                                    obtenido: valor_actual.nombre_tipo().to_string(),
                                },
                                linea,
                                columna,
                            ));
                        }
                    };
                    let Some(ajustado) = convertir_para_tipo(&actual, nuevo) else {
                        return Err(error(
                            CausaError::AsignacionIncompatible {
                                esperado: actual.nombre_tipo().into(),
                                obtenido: "tipo incompatible".to_string(),
                            },
                            linea,
                            columna,
                        ));
                    };
                    if let Some(info_mut) = self.ambitos[idx_amb].get_mut(&var_nombre) {
                        match &mut info_mut.valor {
                            Valor::Celda(c) => {
                                let mut guard = c.lock().unwrap_or_else(|e| e.into_inner());
                                if let Valor::Arreglo(v) | Valor::Lista(v) = &mut *guard
                                    && idx_usize < v.len()
                                {
                                    v[idx_usize] = ajustado;
                                }
                            }
                            Valor::Arreglo(v) | Valor::Lista(v) if idx_usize < v.len() => {
                                v[idx_usize] = ajustado;
                            }
                            _ => {}
                        }
                    }
                }
                Sentencia::Usar {
                    ruta,
                    alias,
                    nombres,
                    linea,
                    columna,
                } => {
                    let cargador = self.cargador.clone().ok_or_else(|| {
                        error(CausaError::ImportacionesNoDisponibles, linea, columna)
                    })?;
                    let importador = self.archivo.as_ref().map(PathBuf::from);
                    let modulo = CargadorModulos::cargar(&cargador, &ruta, importador.as_deref())?;

                    if let Some(alias) = alias {
                        if self.existe_en_ambito_actual(&alias)
                            || self.funciones.contains_key(&alias)
                        {
                            return Err(error(
                                CausaError::ImportacionDuplicada {
                                    nombre: alias.clone(),
                                    modulo: modulo.ruta.display().to_string(),
                                },
                                linea,
                                columna,
                            ));
                        }
                        self.insertar_variable(
                            alias.clone(),
                            VariableInfo {
                                valor: Valor::Modulo(modulo.clone()),
                                tipo_declarado: None,
                                mutable: false,
                                es_const: false,
                            },
                        );
                    }

                    if let Some(nombres) = nombres {
                        for nombre in nombres {
                            if self.existe_en_ambito_actual(&nombre)
                                || self.funciones.contains_key(&nombre)
                            {
                                return Err(error(
                                    CausaError::ImportacionDuplicada {
                                        nombre: nombre.clone(),
                                        modulo: modulo.ruta.display().to_string(),
                                    },
                                    linea,
                                    columna,
                                ));
                            }
                            if let Some(exportado) = modulo.exportaciones.get(&nombre) {
                                match exportado {
                                    SimbodoExportado::Variable(v) => {
                                        self.insertar_variable(
                                            nombre.clone(),
                                            VariableInfo {
                                                valor: v.clone(),
                                                tipo_declarado: None,
                                                mutable: false,
                                                es_const: false,
                                            },
                                        );
                                    }
                                    SimbodoExportado::Funcion(f) => {
                                        self.funciones.insert(nombre.clone(), f.clone());
                                    }
                                }
                            } else if modulo
                                .entorno
                                .lock()
                                .unwrap_or_else(|e| e.into_inner())
                                .variable(&nombre)
                                .is_some()
                                || modulo
                                    .entorno
                                    .lock()
                                    .unwrap_or_else(|e| e.into_inner())
                                    .funcion(&nombre)
                                    .is_some()
                            {
                                return Err(error(
                                    CausaError::SimbodoPrivado {
                                        nombre: nombre.clone(),
                                        modulo: modulo.ruta.display().to_string(),
                                    },
                                    linea,
                                    columna,
                                ));
                            } else {
                                return Err(error(
                                    CausaError::SimbodoNoExportado {
                                        nombre: nombre.clone(),
                                        modulo: modulo.ruta.display().to_string(),
                                    },
                                    linea,
                                    columna,
                                ));
                            }
                        }
                    }
                }
                Sentencia::Expresion(e) => {
                    ultimo = evaluar_expresion_sentencia(&e, self)?;
                }
            }
        }
        Ok(ultimo)
    }

    /// Valor de una variable visible (para pruebas e introspección).
    pub fn variable(&self, nombre: &str) -> Option<Valor> {
        self.buscar(nombre)
    }

    /// Definición de una función registrada (para el cargador de módulos, ADR-0017).
    pub fn funcion(&self, nombre: &str) -> Option<FuncionDef> {
        self.funciones.get(nombre).cloned()
    }

    fn localizar(&self, nombre: &str) -> Option<(usize, VariableInfo)> {
        self.ambitos
            .iter()
            .enumerate()
            .rev()
            .find_map(|(i, a)| a.get(nombre).cloned().map(|v| (i, v)))
    }

    fn localizar_info(&mut self, nombre: &str) -> Option<(usize, &mut VariableInfo)> {
        for (i, ambito) in self.ambitos.iter_mut().enumerate().rev() {
            if let Some(info) = ambito.get_mut(nombre) {
                return Some((i, info));
            }
        }
        None
    }

    fn buscar(&self, nombre: &str) -> Option<Valor> {
        self.localizar(nombre).map(|(_, v)| deref_celda(v.valor))
    }
}

fn deref_celda(v: Valor) -> Valor {
    match v {
        Valor::Celda(c) => c.lock().unwrap_or_else(|e| e.into_inner()).clone(),
        other => other,
    }
}

fn deref_celda_ref(v: &Valor) -> Valor {
    match v {
        Valor::Celda(c) => c.lock().unwrap_or_else(|e| e.into_inner()).clone(),
        other => other.clone(),
    }
}

/// Convierte y valida un valor contra una anotación de tipo, aplicando las conversiones
/// implícitas permitidas (entero→decimal, entero→real) y validando el tamaño y los
/// elementos de arreglos y listas. `None` = incompatible.
#[allow(clippy::type_complexity)]
fn convertir_a_tipo_anotado(
    valor: Valor,
    tipo: &TipoAnotacion,
    nominales: &HashMap<String, (u32, Vec<String>)>,
    nominales_enum: &HashMap<String, (u32, HashMap<String, (u32, usize)>)>,
) -> Option<Valor> {
    match tipo {
        TipoAnotacion::Entero => match valor {
            Valor::Entero(_) => Some(valor),
            _ => None,
        },
        TipoAnotacion::Decimal => match valor {
            Valor::Decimal(_) => Some(valor),
            Valor::Entero(n) => Some(Valor::decimal_desde_entero(n)),
            _ => None,
        },
        TipoAnotacion::Real => match valor {
            Valor::Real(_) => Some(valor),
            Valor::Entero(n) => Some(Valor::Real(n as f64)),
            _ => None,
        },
        TipoAnotacion::Logico => match valor {
            Valor::Logico(_) => Some(valor),
            _ => None,
        },
        TipoAnotacion::Texto => match valor {
            Valor::Texto(_) => Some(valor),
            _ => None,
        },
        TipoAnotacion::Arreglo(tipo_elem, tamano) => {
            let elementos = match valor {
                Valor::Arreglo(v) | Valor::Lista(v) => v,
                _ => return None,
            };
            if elementos.len() != *tamano {
                return None;
            }
            let convertidos = elementos
                .into_iter()
                .map(|e| convertir_a_tipo_anotado(e, tipo_elem, nominales, nominales_enum))
                .collect::<Option<Vec<_>>>()?;
            Some(Valor::Arreglo(convertidos))
        }
        TipoAnotacion::Lista(tipo_elem) => {
            let elementos = match valor {
                Valor::Lista(v) | Valor::Arreglo(v) => v,
                _ => return None,
            };
            let convertidos = elementos
                .into_iter()
                .map(|e| convertir_a_tipo_anotado(e, tipo_elem, nominales, nominales_enum))
                .collect::<Option<Vec<_>>>()?;
            Some(Valor::Lista(convertidos))
        }
        TipoAnotacion::Nulo => match valor {
            Valor::Nulo => Some(valor),
            _ => None,
        },
        // G2: referencia sintáctica a parámetro de tipo (sin semántica de genéricos).
        TipoAnotacion::Parametro(_) => Some(valor),
        TipoAnotacion::Nominal(nombre) => match &valor {
            Valor::EstructuraNominal { tipo_id, .. } => {
                if let Some((id_esperado, _)) = nominales.get(nombre) {
                    if *tipo_id == *id_esperado {
                        Some(valor)
                    } else {
                        None
                    }
                } else if let Some((id_esperado, _)) = nominales_enum.get(nombre) {
                    if *tipo_id == *id_esperado {
                        Some(valor)
                    } else {
                        None
                    }
                } else {
                    Some(valor)
                }
            }
            Valor::EnumNominal { tipo_id, .. } => {
                if let Some((id_esperado, _)) = nominales_enum.get(nombre) {
                    if *tipo_id == *id_esperado {
                        Some(valor)
                    } else {
                        None
                    }
                } else if let Some((id_esperado, _)) = nominales.get(nombre) {
                    if *tipo_id == *id_esperado {
                        Some(valor)
                    } else {
                        None
                    }
                } else {
                    Some(valor)
                }
            }
            _ => None,
        },
    }
}

/// Convierte `nuevo` al tipo de la variable: usa la anotación declarada si existe y,
/// si no, las conversiones implícitas basadas en el valor actual (ADR-0005 §1.4).
#[allow(clippy::type_complexity)]
fn convertir_para_variable(
    info: &VariableInfo,
    nuevo: Valor,
    nominales: &HashMap<String, (u32, Vec<String>)>,
    nominales_enum: &HashMap<String, (u32, HashMap<String, (u32, usize)>)>,
) -> Option<Valor> {
    match info.tipo_declarado.as_ref() {
        Some(tipo) => convertir_a_tipo_anotado(nuevo, tipo, nominales, nominales_enum),
        None => {
            let viejo = deref_celda_ref(&info.valor);
            convertir_para_tipo(&viejo, nuevo)
        }
    }
}

/// Aplica a `nuevo` las conversiones implícitas permitidas hacia el tipo de la variable
/// (ADR-0005 §1.4 usadas por asignación, ADR-0006 §1.4). `None` = incompatible.
fn convertir_para_tipo(viejo: &Valor, nuevo: Valor) -> Option<Valor> {
    match (viejo, &nuevo) {
        (Valor::Decimal(_), Valor::Entero(n)) => Some(Valor::decimal_desde_entero(*n)),
        (Valor::Real(_), Valor::Entero(n)) => Some(Valor::Real(*n as f64)),
        _ if std::mem::discriminant(viejo) == std::mem::discriminant(&nuevo) => Some(nuevo),
        _ => None,
    }
}

/// Localiza la info y el índice del ámbito para una variable.
fn localizar_info_entorno(env: &Entorno, nombre: &str) -> Option<(usize, VariableInfo)> {
    for (i, ambito) in env.ambitos.iter().enumerate().rev() {
        if let Some(info) = ambito.get(nombre) {
            return Some((i, info.clone()));
        }
    }
    None
}

fn patron_enlaza(
    pat: &crate::parser::Patron,
    val: &Valor,
    env: &Entorno,
    bindings: &mut Vec<(String, Valor)>,
) -> bool {
    use crate::parser::Patron;
    match pat {
        Patron::Wildcard { .. } => true,
        Patron::Binding { nombre, .. } => {
            bindings.push((nombre.clone(), val.clone()));
            true
        }
        Patron::Literal { valor, .. } => val == valor,
        Patron::Variante {
            tipo,
            variante,
            campos,
            ..
        } => {
            let Valor::EnumNominal {
                tipo_id,
                variante: vidx,
                payload,
            } = val
            else {
                return false;
            };
            let Some((tid, vars)) = env.nominales_enum.get(tipo) else {
                return false;
            };
            if *tipo_id != *tid {
                return false;
            }
            let Some((v_idx, _)) = vars.get(variante) else {
                return false;
            };
            if *vidx != *v_idx {
                return false;
            }
            if campos.len() != payload.len() {
                return false;
            }
            for (p, v) in campos.iter().zip(payload.iter()) {
                if !patron_enlaza(p, v, env, bindings) {
                    return false;
                }
            }
            true
        }
        Patron::Estructura { tipo, campos, .. } => {
            let Valor::EstructuraNominal {
                tipo_id,
                campos: vals,
            } = val
            else {
                return false;
            };
            let Some((tid, layout)) = env.nominales.get(tipo) else {
                return false;
            };
            if *tipo_id != *tid {
                return false;
            }
            for (nombre, p) in campos {
                let Some(idx) = layout.iter().position(|n| n == nombre) else {
                    return false;
                };
                let Some(v) = vals.get(idx) else {
                    return false;
                };
                if !patron_enlaza(p, v, env, bindings) {
                    return false;
                }
            }
            true
        }
    }
}

fn evaluar_coincidir(
    scrutinee: &Expresion,
    brazos: &[crate::parser::BrazoCoincidir],
    linea: usize,
    columna: usize,
    env: &mut Entorno,
) -> Result<Valor, ErrorEjecucion> {
    let val = evaluar_con(scrutinee, env)?;
    for b in brazos {
        let mut bindings = Vec::new();
        if patron_enlaza(&b.patron, &val, env, &mut bindings) {
            env.ambitos.push(std::collections::HashMap::new());
            for (n, v) in bindings {
                env.insertar_variable(
                    n,
                    VariableInfo {
                        valor: v,
                        tipo_declarado: None,
                        mutable: false,
                        es_const: false,
                    },
                );
            }
            let res = env.ejecutar_sentencias(&b.cuerpo);
            env.ambitos.pop();
            let opt = res?;
            return Ok(opt.unwrap_or(Valor::Nulo));
        }
    }
    Err(error(
        CausaError::MatchNoExhaustivo {
            detalle: "ningún brazo coincidió en runtime".to_string(),
        },
        linea,
        columna,
    ))
}
fn evaluar_con(e: &Expresion, env: &mut Entorno) -> Result<Valor, ErrorEjecucion> {
    match e {
        Expresion::ConstruccionEstructura {
            nombre,
            campos,
            linea,
            columna,
        } => {
            let Some((tipo_id, orden)) = env.nominales.get(nombre).cloned() else {
                return Err(error(
                    CausaError::TipoNominalDesconocido {
                        nombre: nombre.clone(),
                    },
                    *linea,
                    *columna,
                ));
            };
            // Evaluar en orden de declaración (R3)
            let mut provistos: HashMap<String, &Expresion> = HashMap::new();
            for (n, v) in campos {
                provistos.insert(n.clone(), v);
            }
            let mut valores = Vec::with_capacity(orden.len());
            for nombre_campo in &orden {
                if let Some(expr) = provistos.get(nombre_campo) {
                    valores.push(evaluar_con(expr, env)?);
                } else {
                    return Err(error(
                        CausaError::CampoStructFaltante {
                            campo: nombre_campo.clone(),
                            tipo: nombre.clone(),
                        },
                        *linea,
                        *columna,
                    ));
                }
            }
            Ok(Valor::EstructuraNominal {
                tipo_id,
                campos: valores,
            })
        }
        Expresion::Coincidir {
            scrutinee,
            brazos,
            linea,
            columna,
        } => evaluar_coincidir(scrutinee, brazos, *linea, *columna, env),
        Expresion::ConstruccionVariante {
            tipo,
            variante,
            argumentos,
            linea,
            columna,
        } => {
            let Some((tipo_id, variantes)) = env.nominales_enum.get(tipo).cloned() else {
                return Err(error(
                    CausaError::TipoNominalDesconocido {
                        nombre: tipo.clone(),
                    },
                    *linea,
                    *columna,
                ));
            };
            let Some((variante_idx, aridad)) = variantes.get(variante).cloned() else {
                return Err(error(
                    CausaError::VarianteEnumDesconocida {
                        variante: variante.clone(),
                        tipo: tipo.clone(),
                    },
                    *linea,
                    *columna,
                ));
            };
            if aridad != argumentos.len() {
                return Err(error(
                    CausaError::PayloadVarianteIncompatible {
                        variante: variante.clone(),
                        tipo: tipo.clone(),
                        detalle: format!(
                            "se esperaban {aridad} argumento(s), se recibieron {}",
                            argumentos.len()
                        ),
                    },
                    *linea,
                    *columna,
                ));
            }
            let mut payload = Vec::with_capacity(argumentos.len());
            for a in argumentos {
                payload.push(evaluar_con(a, env)?);
            }
            Ok(Valor::EnumNominal {
                tipo_id,
                variante: variante_idx,
                payload,
            })
        }
        Expresion::Literal { valor, .. } => Ok(valor.clone()),
        Expresion::Lambda {
            parametros,
            tipo_retorno: _,
            cuerpo,
            ..
        } => {
            env.celda_wrap_mutables();
            let capturado = Arc::new(Mutex::new(env.clone()));
            Ok(Valor::FuncionClausura {
                parametros: parametros.clone(),
                cuerpo: cuerpo.clone(),
                entorno: capturado,
            })
        }
        Expresion::Variable {
            nombre,
            linea,
            columna,
        } => {
            if let Some(v) = env.buscar(nombre) {
                Ok(v)
            } else if env.funciones.contains_key(nombre) {
                Ok(Valor::Funcion(nombre.clone()))
            } else {
                Err(error(
                    CausaError::VariableNoDefinida(nombre.clone()),
                    *linea,
                    *columna,
                ))
            }
        }
        Expresion::Suma(a, b) => binaria(a, b, env, |x, y| x.suma(y)),
        Expresion::Resta(a, b) => binaria(a, b, env, |x, y| x.resta(y)),
        Expresion::Multiplicacion(a, b) => binaria(a, b, env, |x, y| x.multiplicacion(y)),
        Expresion::Division(a, b) => binaria(a, b, env, |x, y| x.division(y)),
        Expresion::Modulo(a, b) => binaria(a, b, env, |x, y| x.modulo(y)),
        Expresion::IgualIgual(a, b) => comparar(a, b, env, true, false, |ord| {
            ord == std::cmp::Ordering::Equal
        }),
        Expresion::Distinto(a, b) => comparar(a, b, env, true, true, |ord| {
            ord != std::cmp::Ordering::Equal
        }),
        Expresion::Menor(a, b) => comparar(a, b, env, false, false, |ord| {
            ord == std::cmp::Ordering::Less
        }),
        Expresion::MenorIgual(a, b) => comparar(a, b, env, false, false, |ord| {
            ord != std::cmp::Ordering::Greater
        }),
        Expresion::Mayor(a, b) => comparar(a, b, env, false, false, |ord| {
            ord == std::cmp::Ordering::Greater
        }),
        Expresion::MayorIgual(a, b) => comparar(a, b, env, false, false, |ord| {
            ord != std::cmp::Ordering::Less
        }),
        Expresion::No(a) => {
            let v = evaluar_con(a, env)?;
            match v {
                Valor::Logico(b) => Ok(Valor::Logico(!b)),
                _ => {
                    let (linea, columna) = ubicacion(e);
                    Err(error(
                        CausaError::OperandoNoLogico {
                            operador: "no",
                            obtenido: v.nombre_tipo(),
                        },
                        linea,
                        columna,
                    ))
                }
            }
        }
        Expresion::Y(a, b) => {
            let va = evaluar_con(a, env)?;
            match va {
                Valor::Logico(false) => Ok(Valor::Logico(false)),
                Valor::Logico(true) => {
                    let vb = evaluar_con(b, env)?;
                    let vb_tipo = vb.nombre_tipo();
                    match vb {
                        Valor::Logico(x) => Ok(Valor::Logico(x)),
                        _ => {
                            let (linea, columna) = ubicacion(b);
                            Err(error(
                                CausaError::OperandoNoLogico {
                                    operador: "y",
                                    obtenido: vb_tipo,
                                },
                                linea,
                                columna,
                            ))
                        }
                    }
                }
                _ => {
                    let (linea, columna) = ubicacion(a);
                    Err(error(
                        CausaError::OperandoNoLogico {
                            operador: "y",
                            obtenido: va.nombre_tipo(),
                        },
                        linea,
                        columna,
                    ))
                }
            }
        }
        Expresion::O(a, b) => {
            let va = evaluar_con(a, env)?;
            match va {
                Valor::Logico(true) => Ok(Valor::Logico(true)),
                Valor::Logico(false) => {
                    let vb = evaluar_con(b, env)?;
                    let vb_tipo = vb.nombre_tipo();
                    match vb {
                        Valor::Logico(x) => Ok(Valor::Logico(x)),
                        _ => {
                            let (linea, columna) = ubicacion(b);
                            Err(error(
                                CausaError::OperandoNoLogico {
                                    operador: "o",
                                    obtenido: vb_tipo,
                                },
                                linea,
                                columna,
                            ))
                        }
                    }
                }
                _ => {
                    let (linea, columna) = ubicacion(a);
                    Err(error(
                        CausaError::OperandoNoLogico {
                            operador: "o",
                            obtenido: va.nombre_tipo(),
                        },
                        linea,
                        columna,
                    ))
                }
            }
        }
        Expresion::Llamada {
            nombre,
            argumentos,
            argumentos_tipo: _,
            linea,
            columna,
        } => evaluar_llamada_directa(nombre, argumentos, *linea, *columna, env)?.ok_or_else(|| {
            error(
                CausaError::RetornoAusente {
                    funcion: nombre.clone(),
                },
                *linea,
                *columna,
            )
        }),
        Expresion::ArregloLiteral { elementos, .. } => {
            let mut valores = Vec::new();
            for elem in elementos {
                valores.push(evaluar_con(elem, env)?);
            }
            // Por defecto, los literales `[...]` crean una Lista (dinámica).
            // Si se usa en contexto de arreglo con tamaño fijo, el evaluador de declaraciones lo convertirá.
            Ok(Valor::Lista(valores))
        }
        Expresion::Rango {
            inicio,
            fin,
            inclusivo,
            linea,
            columna,
        } => {
            let inicio_val = evaluar_con(inicio, env)?;
            let fin_val = evaluar_con(fin, env)?;
            let inicio_int = match inicio_val {
                Valor::Entero(v) => v,
                _ => {
                    return Err(error(
                        CausaError::RangoTipoInvalido {
                            obtenido: inicio_val.nombre_tipo(),
                        },
                        *linea,
                        *columna,
                    ));
                }
            };
            let fin_int = match fin_val {
                Valor::Entero(v) => v,
                _ => {
                    return Err(error(
                        CausaError::RangoTipoInvalido {
                            obtenido: fin_val.nombre_tipo(),
                        },
                        *linea,
                        *columna,
                    ));
                }
            };

            let cardinalidad = if inicio_int > fin_int {
                0usize
            } else {
                let diferencia = (fin_int - inicio_int) as usize;
                diferencia.saturating_add(usize::from(*inclusivo))
            };
            if cardinalidad > LIMITE_ITERACIONES {
                return Err(error(
                    CausaError::LimiteIteraciones {
                        limite: LIMITE_ITERACIONES,
                    },
                    *linea,
                    *columna,
                ));
            }

            let mut valores = Vec::with_capacity(cardinalidad);
            let mut actual = inicio_int;
            while if *inclusivo {
                actual <= fin_int
            } else {
                actual < fin_int
            } {
                valores.push(Valor::Entero(actual));
                if actual == fin_int {
                    break;
                }
                actual += 1;
            }
            Ok(Valor::Lista(valores))
        }
        Expresion::Indice {
            objeto,
            indice,
            linea,
            columna,
        } => {
            let obj = evaluar_con(objeto, env)?;
            let idx = evaluar_con(indice.as_ref(), env)?;
            let idx_val = match idx {
                Valor::Entero(i) => i,
                _ => {
                    return Err(error(
                        CausaError::AsignacionIncompatible {
                            esperado: "entero".into(),
                            obtenido: idx.nombre_tipo().to_string(),
                        },
                        *linea,
                        *columna,
                    ));
                }
            };
            match obj {
                Valor::Arreglo(arr) => {
                    let idx_usize = idx_val as usize;
                    if idx_usize >= arr.len() {
                        return Err(error(
                            CausaError::AsignacionIncompatible {
                                esperado: "índice válido".into(),
                                obtenido: format!(
                                    "índice {} fuera de rango (tamaño {})",
                                    idx_usize,
                                    arr.len()
                                ),
                            },
                            *linea,
                            *columna,
                        ));
                    }
                    Ok(arr[idx_usize].clone())
                }
                Valor::Lista(lst) => {
                    let idx_usize = idx_val as usize;
                    if idx_usize >= lst.len() {
                        return Err(error(
                            CausaError::AsignacionIncompatible {
                                esperado: "índice válido".into(),
                                obtenido: format!(
                                    "índice {} fuera de rango (tamaño {})",
                                    idx_usize,
                                    lst.len()
                                ),
                            },
                            *linea,
                            *columna,
                        ));
                    }
                    Ok(lst[idx_usize].clone())
                }
                _ => Err(error(
                    CausaError::AsignacionIncompatible {
                        esperado: "arreglo o lista".into(),
                        obtenido: obj.nombre_tipo().to_string(),
                    },
                    *linea,
                    *columna,
                )),
            }
        }
        Expresion::Acceso {
            objeto,
            miembro,
            linea,
            columna,
        } => {
            // S8.2: construcción de variante unitaria Tipo.Variante
            if let Expresion::Variable { nombre, .. } = objeto.as_ref()
                && let Some((tipo_id, variantes)) = env.nominales_enum.get(nombre).cloned()
            {
                if let Some((variante_idx, aridad)) = variantes.get(miembro).cloned() {
                    if aridad != 0 {
                        return Err(error(
                            CausaError::ConstruccionVarianteInvalida {
                                tipo: nombre.clone(),
                                detalle: format!(
                                    "la variante '{miembro}' requiere {aridad} argumento(s) de payload"
                                ),
                            },
                            *linea,
                            *columna,
                        ));
                    }
                    return Ok(Valor::EnumNominal {
                        tipo_id,
                        variante: variante_idx,
                        payload: Vec::new(),
                    });
                }
                return Err(error(
                    CausaError::VarianteEnumDesconocida {
                        variante: miembro.clone(),
                        tipo: nombre.clone(),
                    },
                    *linea,
                    *columna,
                ));
            }
            let obj = evaluar_con(objeto, env)?;
            match obj {
                Valor::Modulo(m) => {
                    if let Some(exportado) = m.exportaciones.get(miembro) {
                        match exportado {
                            SimbodoExportado::Variable(v) => Ok(v.clone()),
                            SimbodoExportado::Funcion(_f) => {
                                // Return a callable function reference.
                                // For now, we store it as a function in the env? No, we can't.
                                // Instead, we need a way to call it. Let me think...
                                // Actually, functions are called by name lookup in env.funciones.
                                // A module function accessed via alias.func() needs to be callable.
                                // The simplest: register it as a variable? No, functions aren't variables.
                                //
                                // For Fase 3, let me handle this: if the member is a function,
                                // we need to return something callable. But Valor doesn't have
                                // a "Funcion" variant.
                                //
                                // Hmm, this is a problem. Let me think about how functions are called.
                                // In evaluar_con, Llamada looks up env.funciones by name.
                                // For alias.func(), the expression is Acceso(Acceso(alias, func), Llamada).
                                // Wait, no: alias.func() is Llamada { nombre: "func", ... }? No.
                                // Actually, `alias.func()` parses as Llamada { nombre: ??? }.
                                // Let me check: how does the parser handle `alias.func()`?
                                // primaria() parses `alias` as Variable, then sees `.`, parses `func` as Acceso.
                                // Then the caller `()` makes it... a Llamada? No, Llamada is `identificador(...)`.
                                // `alias.func()` is `(alias.func)()` which is not a Llamada — it's an application of an expression.
                                //
                                // Wait, let me check the parser. primaria() returns an expression. Then the
                                // caller checks if it's followed by `(`. Let me look at how calls are parsed.
                                Err(error(
                                    CausaError::ImportacionesNoDisponibles,
                                    *linea,
                                    *columna,
                                ))
                            }
                        }
                    } else if m
                        .entorno
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .variable(miembro)
                        .is_some()
                        || m.entorno
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .funcion(miembro)
                            .is_some()
                    {
                        Err(error(
                            CausaError::SimbodoPrivado {
                                nombre: miembro.clone(),
                                modulo: m.ruta.display().to_string(),
                            },
                            *linea,
                            *columna,
                        ))
                    } else {
                        Err(error(
                            CausaError::SimbodoNoExportado {
                                nombre: miembro.clone(),
                                modulo: m.ruta.display().to_string(),
                            },
                            *linea,
                            *columna,
                        ))
                    }
                }
                Valor::EstructuraNominal { tipo_id, campos } => {
                    let layout = env
                        .nominales
                        .values()
                        .find(|(id, _)| *id == tipo_id)
                        .map(|(_, cs)| cs.clone());
                    if let Some(nombres) = layout {
                        if let Some(idx) = nombres.iter().position(|n| n == miembro)
                            && let Some(v) = campos.get(idx)
                        {
                            return Ok(v.clone());
                        }
                        return Err(error(
                            CausaError::CampoStructDesconocido {
                                campo: miembro.clone(),
                                tipo: "<nominal>".to_string(),
                            },
                            *linea,
                            *columna,
                        ));
                    }
                    Err(error(
                        CausaError::ConstruccionNominalInvalida {
                            tipo: "<nominal>".to_string(),
                            detalle: format!(
                                "layout nominal no encontrado para acceso '{miembro}'"
                            ),
                        },
                        *linea,
                        *columna,
                    ))
                }
                _ => Err(error(
                    CausaError::AsignacionIncompatible {
                        esperado: "modulo".into(),
                        obtenido: obj.nombre_tipo().to_string(),
                    },
                    *linea,
                    *columna,
                )),
            }
        }
        Expresion::LlamadaIndirecta {
            callee,
            argumentos,
            linea,
            columna,
        } => {
            let resultado = evaluar_llamada_indirecta(callee, argumentos, *linea, *columna, env)?;
            resultado.ok_or_else(|| {
                error(
                    CausaError::RetornoAusente {
                        funcion: nombre_llamada_indirecta(callee, env),
                    },
                    *linea,
                    *columna,
                )
            })
        }
    }
}

fn evaluar_llamada_directa(
    nombre: &str,
    argumentos: &[Expresion],
    linea: usize,
    columna: usize,
    env: &mut Entorno,
) -> Result<Option<Valor>, ErrorEjecucion> {
    if es_builtin(nombre) {
        let mut vals = Vec::new();
        for argumento in argumentos {
            vals.push(evaluar_con(argumento, env)?);
        }
        return evaluar_builtin(nombre, &vals, linea, columna, env).map(Some);
    }

    if let Some(valor @ Valor::FuncionClausura { .. }) = env.buscar(nombre) {
        let mut vals = Vec::new();
        for argumento in argumentos {
            vals.push(evaluar_con(argumento, env)?);
        }
        return env.llamar_valor_resultado(valor, &vals, linea, columna);
    }

    let fdef = if let Some(f) = env.funciones.get(nombre).cloned() {
        f
    } else if let Some(Valor::Funcion(fn_name)) = env.buscar(nombre) {
        env.funciones.get(&fn_name).cloned().ok_or_else(|| {
            error(
                CausaError::VariableNoDefinida(nombre.to_string()),
                linea,
                columna,
            )
        })?
    } else {
        return Err(error(
            CausaError::VariableNoDefinida(nombre.to_string()),
            linea,
            columna,
        ));
    };
    let mut vals = Vec::new();
    for argumento in argumentos {
        vals.push(evaluar_con(argumento, env)?);
    }
    if vals.len() != fdef.parametros.len() {
        return Err(error(
            CausaError::FirmaInvalida {
                funcion: nombre.to_string(),
                esperado: fdef.parametros.len(),
                obtenido: vals.len(),
            },
            linea,
            columna,
        ));
    }
    if fdef.parametros.iter().all(|(_, tipo)| tipo.is_none()) {
        if let Some(tipos_esperados) = &fdef.tipos_parametros_inferidos {
            for ((parametro, _), (esperado, obtenido)) in fdef
                .parametros
                .iter()
                .zip(tipos_esperados.iter().zip(vals.iter_mut()))
            {
                let tipo_obtenido = obtenido.nombre_tipo().to_string();
                let Some(convertido) = convertir_para_tipo(esperado, obtenido.clone()) else {
                    return Err(error(
                        CausaError::TipoParametroIncompatible {
                            funcion: nombre.to_string(),
                            parametro: parametro.clone(),
                            esperado: esperado.nombre_tipo().to_string(),
                            obtenido: tipo_obtenido,
                        },
                        linea,
                        columna,
                    ));
                };
                *obtenido = convertido;
            }
        } else if let Some(definicion) = env.funciones.get_mut(nombre) {
            definicion.tipos_parametros_inferidos = Some(vals.clone());
        }
    }
    let mut nuevo_env = Entorno {
        ambitos: vec![HashMap::new()],
        funciones: env.funciones.clone(),
        funciones_izadas: HashSet::new(),
        exportaciones: HashSet::new(),
        cargador: env.cargador.clone(),
        archivo: env.archivo.clone(),
        en_funcion: false,
        nominales: env.nominales.clone(),
        nominales_enum: env.nominales_enum.clone(),
        siguiente_nominal_id: env.siguiente_nominal_id,
        metodos_inherentes: env.metodos_inherentes.clone(),
        metodos_rasgo: env.metodos_rasgo.clone(),
    };
    for ((nombre_param, tipo_param), valor) in fdef.parametros.iter().zip(vals.iter()) {
        let valor_parametro = if let Some(tipo) = tipo_param {
            let obtenido = valor.nombre_tipo().to_string();
            convertir_a_tipo_anotado(valor.clone(), tipo, &env.nominales, &env.nominales_enum)
                .ok_or_else(|| {
                    error(
                        CausaError::TipoParametroIncompatible {
                            funcion: nombre.to_string(),
                            parametro: nombre_param.clone(),
                            esperado: tipo.nombre(),
                            obtenido,
                        },
                        linea,
                        columna,
                    )
                })?
        } else {
            valor.clone()
        };
        nuevo_env.insertar_variable(
            nombre_param.clone(),
            VariableInfo {
                valor: valor_parametro,
                tipo_declarado: tipo_param.clone(),
                mutable: true,
                es_const: false,
            },
        );
    }
    nuevo_env.en_funcion = true;
    let Some(mut resultado) = nuevo_env.ejecutar_funcion(&fdef.cuerpo, &fdef.nombre)? else {
        if matches!(fdef.tipo_retorno_anotado, Some(TipoAnotacion::Nulo)) {
            return Ok(Some(Valor::Nulo));
        }
        if fdef.tipo_retorno_anotado.is_some() {
            return Err(error(
                CausaError::RetornoAusente {
                    funcion: fdef.nombre,
                },
                linea,
                columna,
            ));
        }
        return Ok(None);
    };

    if let Some(tipo_esperado) = fdef.tipo_retorno_anotado.as_ref() {
        let obtenido = resultado.nombre_tipo().to_string();
        resultado = convertir_a_tipo_anotado(
            resultado,
            tipo_esperado,
            &nuevo_env.nominales,
            &nuevo_env.nominales_enum,
        )
        .ok_or_else(|| {
            error(
                CausaError::RetornoIncompatibleConAnotacion {
                    funcion: nombre.to_string(),
                    esperado: tipo_esperado.nombre(),
                    obtenido,
                },
                linea,
                columna,
            )
        })?;
    } else {
        let tipo_obtenido = resultado.nombre_tipo();
        if let Some(tipo_esperado) = fdef.tipo_retorno {
            if tipo_obtenido != tipo_esperado {
                return Err(error(
                    CausaError::TipoDeRetornoIncompatible {
                        esperado: tipo_esperado,
                        obtenido: tipo_obtenido,
                    },
                    linea,
                    columna,
                ));
            }
        } else if let Some(definicion) = env.funciones.get_mut(nombre) {
            definicion.tipo_retorno = Some(tipo_obtenido);
        }
    }
    Ok(Some(resultado))
}

#[allow(clippy::too_many_arguments)]
fn llamar_metodo_nominal(
    env: &mut Entorno,
    tipo_id: u32,
    tipo_nombre: &str,
    miembro: &str,
    receptor_val: Option<Valor>,
    argumentos: &[Expresion],
    linea: usize,
    columna: usize,
) -> Result<Option<Option<Valor>>, ErrorEjecucion> {
    let es_instancia = receptor_val.is_some();
    let mut metodo: Option<MetodoNominalDef> = None;
    if let Some(mapa) = env.metodos_inherentes.get(&tipo_id)
        && let Some(m) = mapa.get(miembro)
    {
        let ok = match m.receptor {
            crate::parser::ReceptorMetodo::Ninguno => !es_instancia,
            crate::parser::ReceptorMetodo::Yo { .. } => es_instancia,
        };
        if ok {
            metodo = Some(m.clone());
        }
    }
    if metodo.is_none()
        && let Some(mapa) = env.metodos_rasgo.get(&tipo_id)
        && let Some(m) = mapa.get(miembro)
    {
        let ok = match m.receptor {
            crate::parser::ReceptorMetodo::Ninguno => !es_instancia,
            crate::parser::ReceptorMetodo::Yo { .. } => es_instancia,
        };
        if ok {
            metodo = Some(m.clone());
        }
    }
    let Some(m) = metodo else {
        return Ok(None);
    };

    let mut vals = Vec::new();
    for a in argumentos {
        vals.push(evaluar_con(a, env)?);
    }
    if vals.len() != m.parametros.len() {
        return Err(error(
            CausaError::FirmaInvalida {
                funcion: format!("{}.{}", tipo_nombre, miembro),
                esperado: m.parametros.len(),
                obtenido: vals.len(),
            },
            linea,
            columna,
        ));
    }

    let prev_en_funcion = env.en_funcion;
    env.ambitos.push(HashMap::new());
    env.en_funcion = true;
    if let Some(recv) = receptor_val {
        let mutable = matches!(
            m.receptor,
            crate::parser::ReceptorMetodo::Yo { mutable: true }
        );
        env.insertar_variable(
            "yo".to_string(),
            VariableInfo {
                valor: recv,
                tipo_declarado: None,
                mutable,
                es_const: false,
            },
        );
    }
    for ((pn, _pt), val) in m.parametros.iter().zip(vals) {
        env.insertar_variable(
            pn.clone(),
            VariableInfo {
                valor: val,
                tipo_declarado: None,
                mutable: true,
                es_const: false,
            },
        );
    }
    let resultado =
        env.ejecutar_funcion_sentencias(&m.cuerpo, &format!("{}.{}", tipo_nombre, miembro));
    env.ambitos.pop();
    env.en_funcion = prev_en_funcion;
    let r = resultado?;
    Ok(Some(r))
}

fn evaluar_llamada_indirecta(
    callee: &Expresion,
    argumentos: &[Expresion],
    linea: usize,
    columna: usize,
    env: &mut Entorno,
) -> Result<Option<Valor>, ErrorEjecucion> {
    // S8.2: construcción de variante con payload Tipo.Variante(args)
    if let Expresion::Acceso {
        objeto, miembro, ..
    } = callee
        && let Expresion::Variable { nombre, .. } = objeto.as_ref()
        && let Some((tipo_id, variantes)) = env.nominales_enum.get(nombre).cloned()
    {
        if let Some((variante_idx, aridad)) = variantes.get(miembro).cloned() {
            if aridad != argumentos.len() {
                return Err(error(
                    CausaError::PayloadVarianteIncompatible {
                        variante: miembro.clone(),
                        tipo: nombre.clone(),
                        detalle: format!(
                            "se esperaban {aridad} argumento(s), se recibieron {}",
                            argumentos.len()
                        ),
                    },
                    linea,
                    columna,
                ));
            }
            let mut payload = Vec::with_capacity(argumentos.len());
            for a in argumentos {
                payload.push(evaluar_con(a, env)?);
            }
            return Ok(Some(Valor::EnumNominal {
                tipo_id,
                variante: variante_idx,
                payload,
            }));
        }
        return Err(error(
            CausaError::VarianteEnumDesconocida {
                variante: miembro.clone(),
                tipo: nombre.clone(),
            },
            linea,
            columna,
        ));
    }

    if !matches!(callee, Expresion::Acceso { .. }) {
        let callee_val = evaluar_con(callee, env)?;
        if matches!(
            callee_val,
            Valor::Funcion(_) | Valor::FuncionClausura { .. }
        ) {
            let mut vals = Vec::new();
            for argumento in argumentos {
                vals.push(evaluar_con(argumento, env)?);
            }
            return env.llamar_valor_resultado(callee_val, &vals, linea, columna);
        }
    }

    if let Expresion::Acceso {
        objeto, miembro, ..
    } = callee
    {
        // S8.4: método asociado Tipo.metodo(...)
        if let Expresion::Variable { nombre, .. } = objeto.as_ref()
            && let Some(tipo_id) = env.buscar_tipo_id_nominal(nombre)
        {
            if let Some(ret) = llamar_metodo_nominal(
                env, tipo_id, nombre, miembro, None, argumentos, linea, columna,
            )? {
                return Ok(ret);
            }
            // Si es tipo nominal conocido y no es método asociado, no caer a VariableNoDefinida.
            // (Construcciones de variante enum ya fueron manejadas arriba)
            if env.nominales_enum.contains_key(nombre) {
                // variante desconocida ya manejada arriba; nada que hacer
            } else {
                return Err(error(
                    CausaError::MetodoNoEncontrado {
                        metodo: miembro.clone(),
                        tipo: nombre.clone(),
                    },
                    linea,
                    columna,
                ));
            }
        }
        // Evaluar objeto; si es nominal, método de instancia. Si es módulo, dispatch módulo.
        let obj_val = evaluar_con(objeto, env)?;
        match obj_val {
            Valor::EstructuraNominal {
                tipo_id,
                ref campos,
            } => {
                let tipo_nombre = env
                    .nombre_tipo_nominal_por_id(tipo_id)
                    .unwrap_or_else(|| "<nominal>".to_string());
                // Si hay campo con ese nombre, puede ser un valor invocable; no tratar como método.
                let es_campo = env
                    .nominales
                    .values()
                    .any(|(id, nombres)| *id == tipo_id && nombres.iter().any(|n| n == miembro));
                if !es_campo {
                    if let Some(ret) = llamar_metodo_nominal(
                        env,
                        tipo_id,
                        &tipo_nombre,
                        miembro,
                        Some(obj_val.clone()),
                        argumentos,
                        linea,
                        columna,
                    )? {
                        return Ok(ret);
                    }
                    return Err(error(
                        CausaError::MetodoNoEncontrado {
                            metodo: miembro.clone(),
                            tipo: tipo_nombre,
                        },
                        linea,
                        columna,
                    ));
                }
                // campo invocable
                let idx = env
                    .nominales
                    .values()
                    .find(|(id, _)| *id == tipo_id)
                    .and_then(|(_, nombres)| nombres.iter().position(|n| n == miembro));
                if let Some(i) = idx {
                    let callee_val = campos[i].clone();
                    if matches!(
                        callee_val,
                        Valor::Funcion(_) | Valor::FuncionClausura { .. }
                    ) {
                        let mut vals = Vec::new();
                        for argumento in argumentos {
                            vals.push(evaluar_con(argumento, env)?);
                        }
                        return env.llamar_valor_resultado(callee_val, &vals, linea, columna);
                    }
                }
                return Err(error(
                    CausaError::MetodoNoEncontrado {
                        metodo: miembro.clone(),
                        tipo: tipo_nombre,
                    },
                    linea,
                    columna,
                ));
            }
            Valor::EnumNominal { tipo_id, .. } => {
                let tipo_nombre = env
                    .nombre_tipo_nominal_por_id(tipo_id)
                    .unwrap_or_else(|| "<nominal>".to_string());
                if let Some(ret) = llamar_metodo_nominal(
                    env,
                    tipo_id,
                    &tipo_nombre,
                    miembro,
                    Some(obj_val.clone()),
                    argumentos,
                    linea,
                    columna,
                )? {
                    return Ok(ret);
                }
                return Err(error(
                    CausaError::MetodoNoEncontrado {
                        metodo: miembro.clone(),
                        tipo: tipo_nombre,
                    },
                    linea,
                    columna,
                ));
            }
            Valor::Modulo(modulo) => {
                let miembro = miembro.clone();
                let fdef = if let Some(SimbodoExportado::Funcion(f)) =
                    modulo.exportaciones.get(&miembro)
                {
                    f.clone()
                } else if modulo
                    .entorno
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .funcion(&miembro)
                    .is_some()
                {
                    return Err(error(
                        CausaError::SimbodoPrivado {
                            nombre: miembro.clone(),
                            modulo: modulo.ruta.display().to_string(),
                        },
                        linea,
                        columna,
                    ));
                } else {
                    return Err(error(
                        CausaError::SimbodoNoExportado {
                            nombre: miembro.clone(),
                            modulo: modulo.ruta.display().to_string(),
                        },
                        linea,
                        columna,
                    ));
                };
                let mut vals = Vec::new();
                for argumento in argumentos {
                    vals.push(evaluar_con(argumento, env)?);
                }
                if vals.len() != fdef.parametros.len() {
                    return Err(error(
                        CausaError::FirmaInvalida {
                            funcion: miembro.clone(),
                            esperado: fdef.parametros.len(),
                            obtenido: vals.len(),
                        },
                        linea,
                        columna,
                    ));
                }
                let mut env_func = modulo
                    .entorno
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .clone();
                if env_func.cargador.is_none() {
                    env_func.cargador = env.cargador.clone();
                }
                env_func.archivo = Some(modulo.ruta.display().to_string());
                env_func.en_funcion = true;
                env_func.ambitos.push(HashMap::new());
                for ((param, _), arg) in fdef.parametros.iter().zip(vals) {
                    env_func.insertar_variable(
                        param.clone(),
                        VariableInfo {
                            valor: arg,
                            tipo_declarado: None,
                            mutable: true,
                            es_const: false,
                        },
                    );
                }
                let resultado = env_func.ejecutar_funcion_sentencias(&fdef.cuerpo, &miembro);
                env_func.ambitos.pop();
                return resultado;
            }
            otro => {
                return Err(error(
                    CausaError::AsignacionIncompatible {
                        esperado: "modulo".into(),
                        obtenido: otro.nombre_tipo().to_string(),
                    },
                    linea,
                    columna,
                ));
            }
        }
    }
    Err(error(
        CausaError::AsignacionIncompatible {
            esperado: "acceso a miembro".into(),
            obtenido: "expresión".into(),
        },
        linea,
        columna,
    ))
}

fn nombre_llamada_indirecta(callee: &Expresion, env: &Entorno) -> String {
    match callee {
        Expresion::Acceso { miembro, .. } => miembro.clone(),
        Expresion::Variable { nombre, .. } => match env.buscar(nombre) {
            Some(Valor::Funcion(funcion)) => funcion,
            _ => "clausura".to_string(),
        },
        _ => "clausura".to_string(),
    }
}

fn evaluar_expresion_sentencia(
    expresion: &Expresion,
    env: &mut Entorno,
) -> Result<Option<Valor>, ErrorEjecucion> {
    match expresion {
        Expresion::Llamada {
            nombre,
            argumentos,
            argumentos_tipo: _,
            linea,
            columna,
        } => evaluar_llamada_directa(nombre, argumentos, *linea, *columna, env),
        Expresion::LlamadaIndirecta {
            callee,
            argumentos,
            linea,
            columna,
        } => evaluar_llamada_indirecta(callee, argumentos, *linea, *columna, env),
        _ => evaluar_con(expresion, env).map(Some),
    }
}

/// Evalúa una expresión con un entorno vacío (compatibilidad con el núcleo previo).
pub fn evaluar(e: &Expresion) -> Result<Valor, ErrorEjecucion> {
    evaluar_con(e, &mut Entorno::nueva())
}

/// Ubicación aproximada de una expresión (literal o variable más a la izquierda).
fn ubicacion(e: &Expresion) -> (usize, usize) {
    match e {
        Expresion::Literal { linea, columna, .. }
        | Expresion::Variable { linea, columna, .. }
        | Expresion::ConstruccionEstructura { linea, columna, .. }
        | Expresion::ConstruccionVariante { linea, columna, .. }
        | Expresion::Coincidir { linea, columna, .. } => (*linea, *columna),
        Expresion::Suma(a, _)
        | Expresion::Resta(a, _)
        | Expresion::Multiplicacion(a, _)
        | Expresion::Division(a, _)
        | Expresion::Modulo(a, _)
        | Expresion::IgualIgual(a, _)
        | Expresion::Distinto(a, _)
        | Expresion::Menor(a, _)
        | Expresion::MenorIgual(a, _)
        | Expresion::Mayor(a, _)
        | Expresion::MayorIgual(a, _)
        | Expresion::No(a)
        | Expresion::Y(a, _)
        | Expresion::O(a, _) => ubicacion(a),
        Expresion::Llamada { linea, columna, .. }
        | Expresion::ArregloLiteral { linea, columna, .. }
        | Expresion::Indice { linea, columna, .. }
        | Expresion::Acceso { linea, columna, .. }
        | Expresion::LlamadaIndirecta { linea, columna, .. }
        | Expresion::Lambda { linea, columna, .. }
        | Expresion::Rango { linea, columna, .. } => (*linea, *columna),
    }
}

fn binaria(
    a: &Expresion,
    b: &Expresion,
    env: &mut Entorno,
    op: impl Fn(&Valor, &Valor) -> Result<Valor, MotivoAritmetico>,
) -> Result<Valor, ErrorEjecucion> {
    let va = evaluar_con(a, env)?;
    let vb = evaluar_con(b, env)?;
    op(&va, &vb).map_err(|motivo| {
        let (linea, columna) = ubicacion(a);
        error(CausaError::Aritmetica(motivo), linea, columna)
    })
}

fn comparar(
    a: &Expresion,
    b: &Expresion,
    env: &mut Entorno,
    permitir_igualdad_nulo: bool,
    resultado_nan: bool,
    pred: impl Fn(std::cmp::Ordering) -> bool,
) -> Result<Valor, ErrorEjecucion> {
    let va = evaluar_con(a, env)?;
    let vb = evaluar_con(b, env)?;
    let (linea, columna) = ubicacion(a);
    if matches!(
        va,
        Valor::EstructuraNominal { .. } | Valor::EnumNominal { .. }
    ) || matches!(
        vb,
        Valor::EstructuraNominal { .. } | Valor::EnumNominal { .. }
    ) {
        let tipo = match (&va, &vb) {
            (Valor::EstructuraNominal { .. } | Valor::EnumNominal { .. }, _) => {
                va.nombre_tipo().to_string()
            }
            (_, Valor::EstructuraNominal { .. } | Valor::EnumNominal { .. }) => {
                vb.nombre_tipo().to_string()
            }
            _ => "nominal".to_string(),
        };
        return Err(error(
            CausaError::IgualdadNominalNoSoportada { tipo },
            linea,
            columna,
        ));
    }
    if matches!(va, Valor::Nulo) || matches!(vb, Valor::Nulo) {
        if permitir_igualdad_nulo {
            if matches!((&va, &vb), (Valor::Nulo, Valor::Nulo)) {
                return Ok(Valor::Logico(pred(std::cmp::Ordering::Equal)));
            }
            // != tipos en ==/!= : no-igual (no error)
            return Ok(Valor::Logico(pred(std::cmp::Ordering::Less)));
        }
        return Err(error(
            CausaError::TiposIncompatibles {
                izquierdo: va.nombre_tipo(),
                derecho: vb.nombre_tipo(),
            },
            linea,
            columna,
        ));
    }
    if matches!(va, Valor::Logico(_)) || matches!(vb, Valor::Logico(_)) {
        if permitir_igualdad_nulo {
            if let (Valor::Logico(x), Valor::Logico(y)) = (&va, &vb) {
                return Ok(Valor::Logico(pred(x.cmp(y))));
            }
            // != tipos en ==/!= : no-igual (no error)
            return Ok(Valor::Logico(pred(std::cmp::Ordering::Less)));
        }
        return Err(error(
            CausaError::TiposIncompatibles {
                izquierdo: va.nombre_tipo(),
                derecho: vb.nombre_tipo(),
            },
            linea,
            columna,
        ));
    }
    // Conversión implícita aprobada ADR-0005 §1.4
    match (&va, &vb) {
        (&Valor::Entero(x), &Valor::Entero(y)) => Ok(Valor::Logico(pred(x.cmp(&y)))),
        (&Valor::Entero(x), &Valor::Decimal(y)) => {
            Ok(Valor::Logico(pred((x as i128 * FACTOR_ESCALA).cmp(&y))))
        }
        (&Valor::Decimal(x), &Valor::Entero(y)) => {
            Ok(Valor::Logico(pred(x.cmp(&(y as i128 * FACTOR_ESCALA)))))
        }
        (&Valor::Entero(x), &Valor::Real(y)) => match (x as f64).partial_cmp(&y) {
            Some(orden) => Ok(Valor::Logico(pred(orden))),
            None => Ok(Valor::Logico(resultado_nan)),
        },
        (&Valor::Real(x), &Valor::Entero(y)) => match x.partial_cmp(&(y as f64)) {
            Some(orden) => Ok(Valor::Logico(pred(orden))),
            None => Ok(Valor::Logico(resultado_nan)),
        },
        (&Valor::Decimal(x), &Valor::Decimal(y)) => Ok(Valor::Logico(pred(x.cmp(&y)))),
        (&Valor::Real(x), &Valor::Real(y)) => match x.partial_cmp(&y) {
            Some(orden) => Ok(Valor::Logico(pred(orden))),
            None => Ok(Valor::Logico(resultado_nan)),
        },
        (&Valor::Decimal(_), &Valor::Real(_)) | (&Valor::Real(_), &Valor::Decimal(_)) => {
            // Prohibido hasta conversión explícita (ADR-0007).
            Err(error(
                CausaError::TiposIncompatibles {
                    izquierdo: va.nombre_tipo(),
                    derecho: vb.nombre_tipo(),
                },
                linea,
                columna,
            ))
        }
        // Comparaciones de texto (solo == y !=).
        #[allow(clippy::needless_borrowed_reference)]
        (&Valor::Texto(ref a), &Valor::Texto(ref b)) => Ok(Valor::Logico(pred(a.cmp(b)))),
        _ => Err(error(
            CausaError::TiposIncompatibles {
                izquierdo: va.nombre_tipo(),
                derecho: vb.nombre_tipo(),
            },
            linea,
            columna,
        )),
    }
}

fn es_builtin(nombre: &str) -> bool {
    matches!(
        nombre,
        "leer"
            | "leer_entero"
            | "leer_decimal"
            | "leer_real"
            | "longitud"
            | "contiene"
            | "empieza_con"
            | "termina_con"
            | "es_vacio"
            | "mayusculas"
            | "minusculas"
            | "recortar"
            | "reemplazar"
            | "subcadena"
            | "dividir"
            | "unir"
            | "a_entero"
            | "a_decimal"
            | "a_real"
            | "texto"
            | "abrir"
            | "leer_linea"
            | "leer_todo"
            | "escribir"
            | "escribir_linea"
            | "cerrar"
            | "fin_de_archivo"
            | "abs"
            | "max"
            | "min"
            | "raiz"
            | "potencia"
            | "redondear"
            | "map"
            | "filtrar"
            | "reducir"
            | "piso"
            | "techo"
            | "posicion"
            | "repetir"
            | "agregar"
            | "eliminar"
            | "invertir"
            | "ordenar"
            | "existe_archivo"
            | "leer_archivo"
            | "escribir_archivo"
            | "iniciar_tarea"
            | "esperar_tarea"
            | "crear_canal"
            | "enviar"
            | "recibir"
            | "cerrar_canal"
            | "cancelar_tarea"
            | "esperar_todas_tareas"
            | "cargar_ffi"
            | "llamar_ffi"
            | "descargar_ffi"
            | "json_parsear"
            | "json_intentar_parsear"
            | "json_serializar"
            | "json_obtener"
            | "ahora"
            | "fecha_actual"
            | "formatear_fecha"
            | "web_consola_log"
            | "web_ahora_ms"
            | "web_storage_leer"
            | "web_storage_guardar"
            | "web_dom_obtener_texto"
            | "web_dom_poner_texto"
            | "web_dom_obtener_valor"
            | "web_dom_poner_valor"
            | "web_fetch_texto"
            | "http_get"
            | "http_post"
            | "http_escuchar"
            | "http_aceptar"
            | "http_responder"
            | "http_cerrar_servidor"
            | "http_req_metodo"
            | "http_req_ruta"
            | "http_req_cuerpo"
            | "http_req_header"
            | "http_req_query"
            | "http_req_path"
            | "http_servir"
            | "http_siguiente"
            | "http_responder_archivo"
            | "kv_leer"
            | "kv_guardar"
            | "kv_borrar"
            | "kv_claves"
            | "kv_existe"
            | "kv_sumar"
            | "kv_guardar_si_no_existe"
            | "kv_lista_agregar"
            | "kv_lista_leer"
            | "jwt_firmar_hs256"
            | "jwt_verificar_hs256"
            | "db_ejecutar"
            | "db_consultar"
            | "http_metricas"
            | "http_responder_chunked"
            | "https_escuchar"
            | "http_responder_inicio"
            | "http_enviar_chunk"
            | "http_responder_fin"
    )
}

static HTTP_REQUESTS_TOTAL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static HTTP_RESPONSES_TOTAL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static HTTP_ERRORS_TOTAL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static HTTP_ACTIVE_CONNS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static HTTP_STATUS_2XX: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static HTTP_STATUS_4XX: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static HTTP_STATUS_5XX: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static HTTP_BYTES_OUT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub(crate) fn http_metric_requests_total() -> u64 {
    HTTP_REQUESTS_TOTAL.load(std::sync::atomic::Ordering::Relaxed)
}
pub(crate) fn http_metric_responses_total() -> u64 {
    HTTP_RESPONSES_TOTAL.load(std::sync::atomic::Ordering::Relaxed)
}
pub(crate) fn http_metric_errors_total() -> u64 {
    HTTP_ERRORS_TOTAL.load(std::sync::atomic::Ordering::Relaxed)
}
pub(crate) fn http_metric_active_conns() -> u64 {
    HTTP_ACTIVE_CONNS.load(std::sync::atomic::Ordering::Relaxed)
}
pub(crate) fn http_metric_inc_responses() {
    HTTP_RESPONSES_TOTAL.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}
pub(crate) fn http_metric_inc_status(status: u16, bytes_out: u64) {
    match status {
        200..=299 => {
            HTTP_STATUS_2XX.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        400..=499 => {
            HTTP_STATUS_4XX.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        500..=599 => {
            HTTP_STATUS_5XX.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        _ => {}
    }
    HTTP_BYTES_OUT.fetch_add(bytes_out, std::sync::atomic::Ordering::Relaxed);
}
pub(crate) fn http_metric_status_2xx() -> u64 {
    HTTP_STATUS_2XX.load(std::sync::atomic::Ordering::Relaxed)
}
pub(crate) fn http_metric_status_4xx() -> u64 {
    HTTP_STATUS_4XX.load(std::sync::atomic::Ordering::Relaxed)
}
pub(crate) fn http_metric_status_5xx() -> u64 {
    HTTP_STATUS_5XX.load(std::sync::atomic::Ordering::Relaxed)
}
pub(crate) fn http_metric_bytes_out() -> u64 {
    HTTP_BYTES_OUT.load(std::sync::atomic::Ordering::Relaxed)
}

#[allow(dead_code)]
pub(crate) struct HttpParseError {
    pub detail: String,
    pub status_line: &'static [u8],
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn builtin_http_leer_request(
    stream: &mut crate::valor::HttpStream,
    _peer: &str,
    timeout_ms: u64,
    max_body_bytes: usize,
    buf_extra: Vec<u8>,
) -> Result<(crate::valor::HttpReqInterno, bool, Vec<u8>), HttpParseError> {
    builtin_http_leer_request_cfg(
        stream,
        _peer,
        timeout_ms,
        max_body_bytes,
        16 * 1024,
        100,
        buf_extra,
    )
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn builtin_http_leer_request_cfg(
    stream: &mut crate::valor::HttpStream,
    _peer: &str,
    timeout_ms: u64,
    max_body_bytes: usize,
    max_header_bytes: usize,
    max_headers: usize,
    buf_extra: Vec<u8>,
) -> Result<(crate::valor::HttpReqInterno, bool, Vec<u8>), HttpParseError> {
    stream.set_nonblocking(false).ok();
    let read_ms = if timeout_ms == 0 {
        5000
    } else {
        timeout_ms.min(300_000)
    };
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_millis(read_ms)));
    let _ = stream.set_write_timeout(Some(std::time::Duration::from_millis(read_ms)));
    use std::io::Read;
    let mut buf = buf_extra;
    let mut tmp = [0u8; 1024];
    let mut header_end = None;
    let mut read_err = false;
    let mut timed_out = false;
    let mut saw_eof = false;
    let mut total_read: usize = 0;
    if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
        header_end = Some(pos + 4);
    }
    while header_end.is_none() && buf.len() < max_header_bytes.saturating_mul(4).max(64 * 1024) {
        let n = match stream.read(&mut tmp) {
            Ok(0) => {
                saw_eof = true;
                break;
            }
            Ok(n) => n,
            Err(e)
                if e.kind() == std::io::ErrorKind::WouldBlock
                    || e.kind() == std::io::ErrorKind::TimedOut =>
            {
                timed_out = true;
                break;
            }
            Err(_) => {
                read_err = true;
                break;
            }
        };
        total_read += n;
        buf.extend_from_slice(&tmp[..n]);
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            header_end = Some(pos + 4);
        }
    }
    if read_err || header_end.is_none() {
        let (detail, status_line): (&str, &'static [u8]) = if buf.len() >= 64 * 1024 {
            ("headers demasiado grandes", b"HTTP/1.1 431 Request Header Fields Too Large\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
        } else if timed_out {
            (
                "timeout leyendo request",
                b"HTTP/1.1 408 Request Timeout\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            )
        } else if saw_eof && total_read == 0 && buf.is_empty() {
            ("conexion cerrada", b"")
        } else {
            (
                "request HTTP inválida o incompleta",
                b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            )
        };
        return Err(HttpParseError {
            detail: detail.into(),
            status_line,
        });
    }
    let hend = header_end.unwrap();
    if hend > max_header_bytes {
        return Err(HttpParseError { detail: String::new(), status_line: b"HTTP/1.1 431 Request Header Fields Too Large\r\nContent-Length: 0\r\nConnection: close\r\n\r\n" });
    }
    let head = String::from_utf8_lossy(&buf[..hend]).to_string();
    let mut lines = head.split("\r\n");
    let req_line = lines.next().unwrap_or("");
    let mut parts = req_line.split_whitespace();
    let metodo = parts.next().unwrap_or("").to_string();
    let ruta = parts.next().unwrap_or("").to_string();
    let version = parts.next().unwrap_or("").to_string();
    let extra = parts.next();
    let metodo_ok = !metodo.is_empty()
        && metodo
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-');
    let ruta_ok = !ruta.is_empty() && (ruta.starts_with('/') || ruta == "*") && ruta.len() <= 8192;
    let version_ok = version == "HTTP/1.1" || version == "HTTP/1.0";
    if !metodo_ok || !ruta_ok || !version_ok || extra.is_some() {
        let status: &'static [u8] = if ruta.len() > 8192 {
            b"HTTP/1.1 414 URI Too Long\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        } else {
            b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        };
        return Err(HttpParseError {
            detail: "request line inválida".into(),
            status_line: status,
        });
    }
    let mut headers = Vec::new();
    let mut content_length: usize = 0;
    let mut bad_header = false;
    let mut too_many_headers = false;
    let mut unsupported_te = false;
    for l in lines {
        if l.is_empty() {
            break;
        }
        if l.len() > 8192 {
            bad_header = true;
            break;
        }
        if let Some((k, v)) = l.split_once(':') {
            let k = k.trim().to_string();
            let v = v.trim().to_string();
            let token_ok = !k.is_empty()
                && k.chars().all(|c| {
                    c.is_ascii_alphanumeric()
                        || matches!(
                            c,
                            '!' | '#'
                                | '$'
                                | '%'
                                | '&'
                                | '\''
                                | '*'
                                | '+'
                                | '-'
                                | '.'
                                | '^'
                                | '_'
                                | '`'
                                | '|'
                                | '~'
                        )
                });
            if !token_ok || v.chars().any(|c| c == '\r' || c == '\n') {
                bad_header = true;
                break;
            }
            if k.eq_ignore_ascii_case("content-length") {
                content_length = v.trim().parse::<usize>().unwrap_or(usize::MAX);
            }
            if k.eq_ignore_ascii_case("transfer-encoding") && v.to_lowercase().contains("chunked") {
                unsupported_te = true;
            }
            headers.push((k, v));
            if headers.len() > max_headers {
                too_many_headers = true;
                break;
            }
        } else {
            bad_header = true;
            break;
        }
    }
    if too_many_headers {
        return Err(HttpParseError { detail: String::new(), status_line: b"HTTP/1.1 431 Request Header Fields Too Large\r\nContent-Length: 0\r\nConnection: close\r\n\r\n" });
    }
    if bad_header {
        return Err(HttpParseError {
            detail: "header inválido".into(),
            status_line:
                b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        });
    }
    if unsupported_te {
        return Err(HttpParseError {
            detail: "transfer-encoding chunked no soportado".into(),
            status_line:
                b"HTTP/1.1 501 Not Implemented\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        });
    }
    if content_length > max_body_bytes {
        return Err(HttpParseError {
            detail: "body excede límite".into(),
            status_line:
                b"HTTP/1.1 413 Payload Too Large\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        });
    }
    let mut body_bytes = buf[hend..].to_vec();
    let mut tmp2 = [0u8; 1024];
    let mut body_err = false;
    let mut body_timeout = false;
    while body_bytes.len() < content_length {
        let n = match stream.read(&mut tmp2) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e)
                if e.kind() == std::io::ErrorKind::WouldBlock
                    || e.kind() == std::io::ErrorKind::TimedOut =>
            {
                body_timeout = true;
                break;
            }
            Err(_) => {
                body_err = true;
                break;
            }
        };
        body_bytes.extend_from_slice(&tmp2[..n]);
        if body_bytes.len() > max_body_bytes {
            body_err = true;
            break;
        }
    }
    if body_err || body_bytes.len() < content_length {
        let status: &'static [u8] = if body_timeout {
            b"HTTP/1.1 408 Request Timeout\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        } else {
            b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        };
        return Err(HttpParseError {
            detail: "body incompleto o inválido".into(),
            status_line: status,
        });
    }
    let next_extra = if body_bytes.len() > content_length {
        body_bytes.split_off(content_length)
    } else {
        Vec::new()
    };
    let body = String::from_utf8_lossy(&body_bytes).to_string();
    let version_l = version.to_uppercase();
    let conn_header = headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("connection"))
        .map(|(_, v)| v.to_lowercase())
        .unwrap_or_default();
    let keep_alive = if version_l == "HTTP/1.1" {
        conn_header != "close"
    } else {
        conn_header == "keep-alive"
    };
    Ok((
        crate::valor::HttpReqInterno {
            metodo,
            ruta,
            version,
            headers,
            body,
        },
        keep_alive,
        next_extra,
    ))
}

#[allow(dead_code)]
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn builtin_http_aceptar_simple(
    listener: &std::net::TcpListener,
    _addr: &str,
    timeout_ms: u64,
    max_body_bytes: usize,
) -> Result<Valor, String> {
    builtin_http_aceptar_simple_cfg(
        listener,
        _addr,
        timeout_ms,
        max_body_bytes,
        5000,
        16 * 1024,
        100,
    )
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn builtin_http_aceptar_simple_cfg(
    listener: &std::net::TcpListener,
    _addr: &str,
    timeout_ms: u64,
    max_body_bytes: usize,
    read_timeout_ms: u64,
    max_header_bytes: usize,
    max_headers: usize,
) -> Result<Valor, String> {
    builtin_http_aceptar_simple_cfg_tls(
        listener,
        _addr,
        timeout_ms,
        max_body_bytes,
        read_timeout_ms,
        max_header_bytes,
        max_headers,
        None,
    )
}

#[allow(clippy::too_many_arguments)]
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn builtin_http_aceptar_simple_cfg_tls(
    listener: &std::net::TcpListener,
    _addr: &str,
    timeout_ms: u64,
    max_body_bytes: usize,
    read_timeout_ms: u64,
    max_header_bytes: usize,
    max_headers: usize,
    tls_cfg: Option<std::sync::Arc<rustls::ServerConfig>>,
) -> Result<Valor, String> {
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let inicio = std::time::Instant::now();
    loop {
        if inicio.elapsed().as_millis() as u64 >= timeout_ms {
            return Err("timeout esperando conexión".into());
        }
        let (tcp_s, p) = match listener.accept() {
            Ok((s, p)) => (s, p.to_string()),
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(std::time::Duration::from_millis(10));
                continue;
            }
            Err(e) => return Err(e.to_string()),
        };
        let mut s = if let Some(cfg) = &tls_cfg {
            let _ = tcp_s.set_read_timeout(Some(std::time::Duration::from_millis(
                read_timeout_ms.min(5000),
            )));
            let _ = tcp_s.set_write_timeout(Some(std::time::Duration::from_millis(
                read_timeout_ms.min(5000),
            )));
            let conn = match rustls::ServerConnection::new(std::sync::Arc::clone(cfg)) {
                Ok(c) => c,
                Err(_) => {
                    continue;
                }
            };
            let mut tls = rustls::StreamOwned::new(conn, tcp_s);
            // force handshake by doing a no-op read/write via complete_io
            if tls.conn.complete_io(&mut tls.sock).is_err() {
                continue;
            }
            crate::valor::HttpStream::Tls(Box::new(tls))
        } else {
            crate::valor::HttpStream::Tcp(tcp_s)
        };
        match builtin_http_leer_request_cfg(
            &mut s,
            &p,
            read_timeout_ms,
            max_body_bytes,
            max_header_bytes,
            max_headers,
            Vec::new(),
        ) {
            Ok((req, keep_alive, buf_extra)) => {
                HTTP_REQUESTS_TOTAL.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                eprintln!(
                    "[basilisco-http] method={} path={} peer={}",
                    req.metodo, req.ruta, p
                );
                return Ok(Valor::ConexionHttp(std::sync::Arc::new(
                    std::sync::Mutex::new(crate::valor::ConexionHttpInterno {
                        stream: s,
                        peer: p,
                        req: Some(req),
                        respondida: false,
                        keep_alive,
                        buf_extra,
                    }),
                )));
            }
            Err(err) => {
                HTTP_ERRORS_TOTAL.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                use std::io::Write;
                let _ = s.write_all(err.status_line);
                let _ = s.flush();
                continue;
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn cargar_tls_server_config(
    cert_path: &str,
    key_path: &str,
    ca_path: Option<&str>,
) -> Result<std::sync::Arc<rustls::ServerConfig>, String> {
    let _ = rustls::crypto::ring::default_provider().install_default();
    let cert_bytes = std::fs::read(cert_path).map_err(|e| format!("no se pudo leer cert: {e}"))?;
    let key_bytes = std::fs::read(key_path).map_err(|e| format!("no se pudo leer key: {e}"))?;
    let certs: Vec<_> = rustls_pemfile::certs(&mut &cert_bytes[..])
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("cert PEM inválido: {e}"))?;
    let key = rustls_pemfile::private_key(&mut &key_bytes[..])
        .map_err(|e| format!("key PEM inválida: {e}"))?
        .ok_or_else(|| "no se encontró private key en PEM".to_string())?;
    let builder = rustls::ServerConfig::builder();
    let config = if let Some(ca) = ca_path {
        let ca_bytes = std::fs::read(ca).map_err(|e| format!("no se pudo leer CA: {e}"))?;
        let mut roots = rustls::RootCertStore::empty();
        let mut cur = std::io::Cursor::new(ca_bytes);
        for cert in rustls_pemfile::certs(&mut cur)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| format!("CA PEM inválida: {e}"))?
        {
            roots.add(cert).map_err(|e| format!("CA inválida: {e}"))?;
        }
        let verifier = rustls::server::WebPkiClientVerifier::builder(std::sync::Arc::new(roots))
            .build()
            .map_err(|e| format!("verificador mTLS inválido: {e}"))?;
        builder
            .with_client_cert_verifier(verifier)
            .with_single_cert(certs, key)
            .map_err(|e| format!("config TLS inválida: {e}"))?
    } else {
        builder
            .with_no_client_auth()
            .with_single_cert(certs, key)
            .map_err(|e| format!("config TLS inválida: {e}"))?
    };
    Ok(std::sync::Arc::new(config))
}

fn err_builtin(causa: CausaError, linea: usize, columna: usize) -> ErrorEjecucion {
    error(causa, linea, columna)
}

#[allow(clippy::result_large_err)]
pub(crate) fn json_builtin_core(nombre: &str, args: &[Valor]) -> Result<Valor, CausaError> {
    match nombre {
        "json_parsear" => {
            if args.len() != 1 {
                return Err(CausaError::FirmaInvalida {
                    funcion: "json_parsear".to_string(),
                    esperado: 1,
                    obtenido: args.len(),
                });
            }
            let texto = match &args[0] {
                Valor::Texto(s) => s.clone(),
                otro => {
                    return Err(CausaError::AsignacionIncompatible {
                        esperado: "texto".to_string(),
                        obtenido: otro.nombre_tipo().to_string(),
                    });
                }
            };
            let jv: serde_json::Value =
                serde_json::from_str(&texto).map_err(|e| CausaError::ErrorJson {
                    detalle: format!("JSON inválido: {e}"),
                })?;
            Ok(json_a_valor(jv))
        }
        "json_intentar_parsear" => {
            if args.len() != 1 {
                return Err(CausaError::FirmaInvalida {
                    funcion: "json_intentar_parsear".to_string(),
                    esperado: 1,
                    obtenido: args.len(),
                });
            }
            let texto = match &args[0] {
                Valor::Texto(s) => s.clone(),
                otro => {
                    return Err(CausaError::AsignacionIncompatible {
                        esperado: "texto".to_string(),
                        obtenido: otro.nombre_tipo().to_string(),
                    });
                }
            };
            match serde_json::from_str::<serde_json::Value>(&texto) {
                Ok(jv) => Ok(json_a_valor(jv)),
                Err(_) => Ok(Valor::Nulo),
            }
        }
        "json_serializar" => {
            if args.len() != 1 {
                return Err(CausaError::FirmaInvalida {
                    funcion: "json_serializar".to_string(),
                    esperado: 1,
                    obtenido: args.len(),
                });
            }
            let jv = valor_a_json(&args[0]).map_err(|msg| CausaError::ErrorJson {
                detalle: format!("valor no serializable en JSON: {msg}"),
            })?;
            let s = serde_json::to_string(&jv).map_err(|e| CausaError::ErrorJson {
                detalle: format!("no se pudo serializar JSON: {e}"),
            })?;
            Ok(Valor::Texto(s))
        }
        "json_obtener" => {
            if args.len() != 2 {
                return Err(CausaError::FirmaInvalida {
                    funcion: "json_obtener".to_string(),
                    esperado: 2,
                    obtenido: args.len(),
                });
            }
            let mapa = match &args[0] {
                Valor::Objeto(m) => m.clone(),
                otro => {
                    return Err(CausaError::AsignacionIncompatible {
                        esperado: "objeto".to_string(),
                        obtenido: otro.nombre_tipo().to_string(),
                    });
                }
            };
            let clave = match &args[1] {
                Valor::Texto(s) => s.clone(),
                otro => {
                    return Err(CausaError::AsignacionIncompatible {
                        esperado: "texto".to_string(),
                        obtenido: otro.nombre_tipo().to_string(),
                    });
                }
            };
            Ok(mapa.get(&clave).cloned().unwrap_or(Valor::Nulo))
        }
        _ => Err(CausaError::VariableNoDefinida(nombre.to_string())),
    }
}

fn evaluar_builtin_json(
    nombre: &str,
    args: &[Valor],
    linea: usize,
    columna: usize,
) -> Result<Valor, ErrorEjecucion> {
    json_builtin_core(nombre, args).map_err(|causa| err_builtin(causa, linea, columna))
}

#[allow(clippy::result_large_err)]
pub(crate) fn ffi_builtin_core(nombre: &str, args: &[Valor]) -> Result<Valor, CausaError> {
    match nombre {
        "cargar_ffi" => {
            if args.len() != 1 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 1,
                    obtenido: args.len(),
                });
            }
            let ruta = match &args[0] {
                Valor::Texto(s) => s.clone(),
                otro => {
                    return Err(CausaError::AsignacionIncompatible {
                        esperado: "texto".to_string(),
                        obtenido: otro.nombre_tipo().to_string(),
                    });
                }
            };
            let ctx = ffi_contexto_actual();
            cargar_libreria_en_contexto(&ruta, &ctx).map(Valor::Entero)
        }
        "descargar_ffi" => {
            if args.len() != 1 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 1,
                    obtenido: args.len(),
                });
            }
            let id = match &args[0] {
                Valor::Entero(v) => *v,
                otro => {
                    return Err(CausaError::AsignacionIncompatible {
                        esperado: "entero".to_string(),
                        obtenido: otro.nombre_tipo().to_string(),
                    });
                }
            };
            let ctx = ffi_contexto_actual();
            descargar_libreria_en_contexto(id, &ctx).map(|_| Valor::Nulo)
        }
        "llamar_ffi" => {
            if args.len() != 3 && args.len() != 4 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 4,
                    obtenido: args.len(),
                });
            }
            let id = match &args[0] {
                Valor::Entero(v) => *v,
                otro => {
                    return Err(CausaError::AsignacionIncompatible {
                        esperado: "entero (id de biblioteca)".to_string(),
                        obtenido: otro.nombre_tipo().to_string(),
                    });
                }
            };
            let simbolo = match &args[1] {
                Valor::Texto(s) => s.clone(),
                otro => {
                    return Err(CausaError::AsignacionIncompatible {
                        esperado: "texto (símbolo)".to_string(),
                        obtenido: otro.nombre_tipo().to_string(),
                    });
                }
            };
            let argumentos = match &args[2] {
                Valor::Lista(xs) | Valor::Arreglo(xs) => xs.clone(),
                Valor::Nulo => Vec::new(),
                otro => {
                    return Err(CausaError::AsignacionIncompatible {
                        esperado: "lista (argumentos)".to_string(),
                        obtenido: otro.nombre_tipo().to_string(),
                    });
                }
            };
            let retorno = if args.len() == 4 {
                match &args[3] {
                    Valor::Texto(s) => s.clone(),
                    otro => {
                        return Err(CausaError::AsignacionIncompatible {
                            esperado: "texto (tipo de retorno)".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        });
                    }
                }
            } else {
                "entero".to_string()
            };
            let ctx = ffi_contexto_actual();
            llamar_funcion_en_contexto(id, &simbolo, &argumentos, &retorno, &ctx)
        }
        _ => Err(CausaError::VariableNoDefinida(nombre.to_string())),
    }
}

fn evaluar_builtin_ffi(
    nombre: &str,
    args: &[Valor],
    linea: usize,
    columna: usize,
) -> Result<Valor, ErrorEjecucion> {
    ffi_builtin_core(nombre, args).map_err(|c| err_builtin(c, linea, columna))
}

#[allow(clippy::result_large_err)]
pub(crate) fn canal_builtin_core(nombre: &str, args: &[Valor]) -> Result<Valor, CausaError> {
    match nombre {
        "crear_canal" => {
            let reg = canales_actual();
            let mut canales = reg.lock().unwrap_or_else(|e| e.into_inner());
            let id = canales.len();
            canales.push(crear_canal_nuevo());
            Ok(Valor::Entero(id as i64))
        }
        "enviar" => {
            if args.len() != 2 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 2,
                    obtenido: args.len(),
                });
            }
            let id = match &args[0] {
                Valor::Entero(v) => *v as usize,
                otro => {
                    return Err(CausaError::AsignacionIncompatible {
                        esperado: "entero (id de canal)".to_string(),
                        obtenido: otro.nombre_tipo().to_string(),
                    });
                }
            };
            let valor = args[1].clone();
            let reg = canales_actual();
            let canales = reg.lock().unwrap_or_else(|e| e.into_inner());
            if id >= canales.len() {
                return Err(CausaError::CanalInexistente { id });
            }
            let canal = std::sync::Arc::clone(&canales[id]);
            drop(canales);
            let (lock, cv) = &*canal;
            let mut estado = lock.lock().unwrap_or_else(|e| e.into_inner());
            if estado.cerrado {
                return Err(CausaError::CanalCerrado { id });
            }
            estado.buffer.push(valor);
            cv.notify_one();
            Ok(Valor::Nulo)
        }
        "recibir" => {
            if args.is_empty() || args.len() > 2 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 1,
                    obtenido: args.len(),
                });
            }
            let id = match &args[0] {
                Valor::Entero(v) => *v as usize,
                otro => {
                    return Err(CausaError::AsignacionIncompatible {
                        esperado: "entero (id de canal)".to_string(),
                        obtenido: otro.nombre_tipo().to_string(),
                    });
                }
            };
            let timeout_ms = match args.get(1) {
                None => u64::MAX,
                Some(Valor::Entero(v)) if *v >= 0 => *v as u64,
                Some(_) => {
                    return Err(CausaError::AsignacionIncompatible {
                        esperado: "entero >= 0 (timeout_ms)".to_string(),
                        obtenido: args[1].nombre_tipo().to_string(),
                    });
                }
            };
            let reg = canales_actual();
            let canales = reg.lock().unwrap_or_else(|e| e.into_inner());
            if id >= canales.len() {
                return Err(CausaError::CanalInexistente { id });
            }
            let canal = std::sync::Arc::clone(&canales[id]);
            drop(canales);
            let (lock, cv) = &*canal;
            let mut estado = lock.lock().unwrap_or_else(|e| e.into_inner());
            loop {
                if !estado.buffer.is_empty() {
                    return Ok(estado.buffer.remove(0));
                }
                if estado.cerrado {
                    return Err(CausaError::CanalCerradoVacio { id });
                }
                let (s, res) = cv
                    .wait_timeout(estado, Duration::from_millis(timeout_ms))
                    .unwrap();
                estado = s;
                if res.timed_out() {
                    return Err(CausaError::TiempoAgotado {
                        detalle: format!(
                            "recibir canal {id} excedió el timeout de {timeout_ms} ms"
                        ),
                    });
                }
            }
        }
        "cerrar_canal" => {
            if args.len() != 1 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 1,
                    obtenido: args.len(),
                });
            }
            let id = match &args[0] {
                Valor::Entero(v) => *v as usize,
                otro => {
                    return Err(CausaError::AsignacionIncompatible {
                        esperado: "entero (id de canal)".to_string(),
                        obtenido: otro.nombre_tipo().to_string(),
                    });
                }
            };
            let reg = canales_actual();
            let canales = reg.lock().unwrap_or_else(|e| e.into_inner());
            if id >= canales.len() {
                return Err(CausaError::CanalInexistente { id });
            }
            let canal = std::sync::Arc::clone(&canales[id]);
            drop(canales);
            let (lock, cv) = &*canal;
            let mut estado = lock.lock().unwrap_or_else(|e| e.into_inner());
            estado.cerrado = true;
            cv.notify_all();
            Ok(Valor::Nulo)
        }
        _ => Err(CausaError::VariableNoDefinida(nombre.to_string())),
    }
}

#[allow(clippy::result_large_err)]
pub(crate) fn iniciar_tarea_args(args: &[Valor]) -> Result<(String, Vec<Valor>), CausaError> {
    if args.is_empty() {
        return Err(CausaError::FirmaInvalida {
            funcion: "iniciar_tarea".to_string(),
            esperado: 1,
            obtenido: 0,
        });
    }
    let func_name = match &args[0] {
        Valor::Texto(s) => s.clone(),
        otro => {
            return Err(CausaError::AsignacionIncompatible {
                esperado: "texto".to_string(),
                obtenido: otro.nombre_tipo().to_string(),
            });
        }
    };
    Ok((func_name, args[1..].to_vec()))
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn registrar_tarea(handle: JoinHandleResultado) -> i64 {
    let reg_tareas = tareas_actual();
    let mut tareas = reg_tareas.lock().unwrap_or_else(|e| e.into_inner());
    let id = tareas.len();
    tareas.push(RegistroTarea {
        handle: Some(handle),
        cancelada: AtomicBool::new(false),
    });
    id as i64
}

#[cfg(target_arch = "wasm32")]
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub(crate) fn registrar_tarea(_handle: JoinHandleResultado) -> i64 {
    let reg_tareas = tareas_actual();
    let mut tareas = reg_tareas.lock().unwrap_or_else(|e| e.into_inner());
    let id = tareas.len();
    tareas.push(RegistroTarea {
        handle: None,
        cancelada: AtomicBool::new(false),
    });
    id as i64
}

/// Marca una tarea como cancelada. Es idempotente y no detiene el hilo de
/// la tarea a la fuerza (Rust no permite matar hilos de forma segura). El
/// efecto observable se realiza en `esperar_tarea`, que reporta
/// `tarea_cancelada` si la marca estaba activa al hacer el join.
#[allow(clippy::result_large_err)]
pub(crate) fn cancelar_tarea_core(args: &[Valor]) -> Result<Valor, CausaError> {
    if args.len() != 1 {
        return Err(CausaError::FirmaInvalida {
            funcion: "cancelar_tarea".to_string(),
            esperado: 1,
            obtenido: args.len(),
        });
    }
    let id = match &args[0] {
        Valor::Entero(v) => *v as usize,
        otro => {
            return Err(CausaError::AsignacionIncompatible {
                esperado: "entero".to_string(),
                obtenido: otro.nombre_tipo().to_string(),
            });
        }
    };
    let reg = tareas_actual();
    let mut tareas = reg.lock().unwrap_or_else(|e| e.into_inner());
    if id >= tareas.len() {
        return Err(CausaError::TareaInexistente { id });
    }
    let entry = &mut tareas[id];
    if entry.handle.is_none() {
        return Err(CausaError::TareaYaEsperada { id });
    }
    entry.cancelada.store(true, Ordering::SeqCst);
    Ok(Valor::Nulo)
}

/// Join de todas las tareas pendientes del contexto de ejecución actual.
/// Devuelve `nulo` si todas finalizan con éxito; propaga el primer error de
/// tarea (`tarea_fallida` / `tarea_cancelada`) encontrado. Las tareas ya
/// esperadas se omiten. No cancela tareas en curso.
#[cfg(not(target_arch = "wasm32"))]
#[allow(clippy::result_large_err, clippy::type_complexity)]
pub(crate) fn esperar_todas_tareas_core() -> Result<Valor, CausaError> {
    let pendientes: Vec<(usize, Option<JoinHandleResultado>, bool)> = {
        let reg = tareas_actual();
        let mut tareas = reg.lock().unwrap_or_else(|e| e.into_inner());
        let mut out = Vec::new();
        for (id, entry) in tareas.iter_mut().enumerate() {
            let cancelada = entry.cancelada.load(Ordering::SeqCst);
            out.push((id, entry.handle.take(), cancelada));
        }
        out
    };
    for (id, handle, cancelada) in pendientes {
        let Some(h) = handle else { continue };
        match h.join() {
            Ok(Ok(_)) => {
                if cancelada {
                    return Err(CausaError::TareaCancelada { id });
                }
            }
            Ok(Err(e)) => return Err(CausaError::TareaFallida { id, detalle: e }),
            Err(_) => {
                return Err(CausaError::TareaFallida {
                    id,
                    detalle: "pánico en tarea".to_string(),
                });
            }
        }
    }
    Ok(Valor::Nulo)
}

#[cfg(target_arch = "wasm32")]
#[allow(clippy::result_large_err)]
pub(crate) fn esperar_todas_tareas_core() -> Result<Valor, CausaError> {
    Err(CausaError::NoSoportado {
        mensaje: "tareas (esperar_todas_tareas) no disponibles en backend wasm32 (sin hilos OS)"
            .to_string(),
    })
}

pub(crate) fn esperar_tarea_core<E>(
    args: &[Valor],
    mut mk_err: impl FnMut(CausaError) -> E,
) -> Result<Valor, E> {
    if args.len() != 1 {
        return Err(mk_err(CausaError::FirmaInvalida {
            funcion: "esperar_tarea".to_string(),
            esperado: 1,
            obtenido: args.len(),
        }));
    }
    let id = match &args[0] {
        Valor::Entero(v) => *v as usize,
        otro => {
            return Err(mk_err(CausaError::AsignacionIncompatible {
                esperado: "entero".to_string(),
                obtenido: otro.nombre_tipo().to_string(),
            }));
        }
    };
    let (handle, cancelada) = {
        let reg = tareas_actual();
        let mut tareas = reg.lock().unwrap_or_else(|e| e.into_inner());
        if id >= tareas.len() {
            return Err(mk_err(CausaError::TareaInexistente { id }));
        }
        let entry = &mut tareas[id];
        let cancelada = entry.cancelada.load(Ordering::SeqCst);
        let handle = entry.handle.take();
        (handle, cancelada)
    };
    match handle {
        Some(h) => {
            #[cfg(not(target_arch = "wasm32"))]
            {
                match h.join() {
                    Ok(Ok(v)) => {
                        if cancelada {
                            return Err(mk_err(CausaError::TareaCancelada { id }));
                        }
                        Ok(v)
                    }
                    Ok(Err(e)) => Err(mk_err(CausaError::TareaFallida { id, detalle: e })),
                    Err(_) => Err(mk_err(CausaError::TareaFallida {
                        id,
                        detalle: "pánico en tarea".to_string(),
                    })),
                }
            }
            #[cfg(target_arch = "wasm32")]
            {
                let _ = (h, cancelada);
                Err(mk_err(CausaError::NoSoportado {
                    mensaje:
                        "tareas (esperar_tarea) no disponibles en backend wasm32 (sin hilos OS)"
                            .to_string(),
                }))
            }
        }
        None => Err(mk_err(CausaError::TareaYaEsperada { id })),
    }
}

fn evaluar_builtin_concurrencia(
    nombre: &str,
    args: &[Valor],
    linea: usize,
    columna: usize,
    entorno: &mut Entorno,
) -> Result<Valor, ErrorEjecucion> {
    match nombre {
        "iniciar_tarea" => {
            let (func_name, tarea_args) =
                iniciar_tarea_args(args).map_err(|c| err_builtin(c, linea, columna))?;
            if !entorno.funciones.contains_key(&func_name) {
                return Err(err_builtin(
                    CausaError::TareaFuncionNoEncontrada { nombre: func_name },
                    linea,
                    columna,
                ));
            }
            #[cfg(target_arch = "wasm32")]
            {
                let _ = (tarea_args, &entorno);
                return Err(err_builtin(
                    CausaError::NoSoportado {
                        mensaje:
                            "tareas (iniciar_tarea) no disponibles en backend wasm32 (sin hilos OS)"
                                .to_string(),
                    },
                    linea,
                    columna,
                ));
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let env_clone = entorno.clone();
                let canales_ctx = canales_actual();
                let tareas_ctx = tareas_actual();
                let ffi_ctx = ffi_contexto_actual();
                let handle = thread::spawn(move || {
                    instalar_registros(canales_ctx, tareas_ctx, ffi_ctx);
                    let mut env = env_clone;
                    let argumentos = tarea_args
                        .into_iter()
                        .map(|v| Expresion::Literal {
                            valor: v,
                            linea: 0,
                            columna: 0,
                        })
                        .collect();
                    let expr = Expresion::Llamada {
                        nombre: func_name.clone(),
                        argumentos,
                        argumentos_tipo: Vec::new(),
                        linea: 0,
                        columna: 0,
                    };
                    evaluar_con(&expr, &mut env).map_err(|e| e.to_string())
                });
                Ok(Valor::Entero(registrar_tarea(handle)))
            }
        }
        "esperar_tarea" => esperar_tarea_core(args, |c| err_builtin(c, linea, columna)),
        "cancelar_tarea" => cancelar_tarea_core(args).map_err(|c| err_builtin(c, linea, columna)),
        "esperar_todas_tareas" => {
            if !args.is_empty() {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: "esperar_todas_tareas".to_string(),
                        esperado: 0,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            esperar_todas_tareas_core().map_err(|c| err_builtin(c, linea, columna))
        }
        "crear_canal" | "enviar" | "recibir" | "cerrar_canal" => {
            canal_builtin_core(nombre, args).map_err(|c| err_builtin(c, linea, columna))
        }
        _ => Err(err_builtin(
            CausaError::VariableNoDefinida(nombre.to_string()),
            linea,
            columna,
        )),
    }
}

#[allow(clippy::result_large_err)]
#[cfg_attr(target_arch = "wasm32", allow(unreachable_code))]
pub(crate) fn entrada_builtin_core(nombre: &str, args: &[Valor]) -> Result<Valor, CausaError> {
    if !args.is_empty() {
        return Err(CausaError::FirmaInvalida {
            funcion: nombre.to_string(),
            esperado: 0,
            obtenido: args.len(),
        });
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = nombre;
        return Err(CausaError::NoSoportado {
            mensaje: format!("{nombre} no disponible en backend wasm32 (sin stdin)"),
        });
    }
    let mut entrada = String::new();
    std::io::stdin()
        .lock()
        .read_line(&mut entrada)
        .map_err(|e| CausaError::ErrorDeArchivo {
            ruta: "<stdin>".to_string(),
            detalle: e.to_string(),
        })?;
    if entrada.ends_with('\n') {
        entrada.pop();
    }
    if entrada.ends_with('\r') {
        entrada.pop();
    }
    match nombre {
        "leer" => Ok(Valor::Texto(entrada)),
        "leer_entero" => {
            let texto = entrada.trim();
            texto
                .parse::<i64>()
                .map(Valor::Entero)
                .map_err(|_| CausaError::EntradaInvalida {
                    esperado: "entero".to_string(),
                    obtenido: entrada,
                })
        }
        "leer_decimal" => {
            let texto = entrada.trim();
            Valor::decimal_desde_lexema(texto).map_err(|_| CausaError::EntradaInvalida {
                esperado: "decimal".to_string(),
                obtenido: entrada,
            })
        }
        "leer_real" => {
            let texto = entrada.trim();
            texto
                .parse::<f64>()
                .map(Valor::Real)
                .map_err(|_| CausaError::EntradaInvalida {
                    esperado: "real".to_string(),
                    obtenido: entrada,
                })
        }
        _ => Err(CausaError::VariableNoDefinida(nombre.to_string())),
    }
}

fn evaluar_builtin_entrada(
    nombre: &str,
    args: &[Valor],
    linea: usize,
    columna: usize,
) -> Result<Valor, ErrorEjecucion> {
    entrada_builtin_core(nombre, args).map_err(|c| err_builtin(c, linea, columna))
}

#[allow(clippy::result_large_err)]
#[cfg_attr(target_arch = "wasm32", allow(unreachable_code))]
pub(crate) fn fs_builtin_core(
    nombre: &str,
    args: &[Valor],
    ruta_validada: Option<&str>,
) -> Result<Valor, CausaError> {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (args, ruta_validada);
        return Err(CausaError::NoSoportado {
            mensaje: format!("{nombre} no disponible en backend wasm32 (sin sistema de archivos)"),
        });
    }
    match nombre {
        "existe_archivo" => {
            if args.len() != 1 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 1,
                    obtenido: args.len(),
                });
            }
            let ruta = match (&args[0], ruta_validada) {
                (_, Some(r)) => r.to_string(),
                (Valor::Texto(r), None) => r.clone(),
                (otro, None) => {
                    return Err(CausaError::AsignacionIncompatible {
                        esperado: "texto".to_string(),
                        obtenido: otro.nombre_tipo().to_string(),
                    });
                }
            };
            Ok(Valor::Logico(std::path::Path::new(&ruta).exists()))
        }
        "leer_archivo" => {
            if args.len() != 1 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 1,
                    obtenido: args.len(),
                });
            }
            let ruta = match (&args[0], ruta_validada) {
                (_, Some(r)) => r.to_string(),
                (Valor::Texto(r), None) => r.clone(),
                (otro, None) => {
                    return Err(CausaError::AsignacionIncompatible {
                        esperado: "texto".to_string(),
                        obtenido: otro.nombre_tipo().to_string(),
                    });
                }
            };
            match std::fs::read_to_string(&ruta) {
                Ok(contenido) => Ok(Valor::Texto(contenido)),
                Err(e) => {
                    if e.kind() == std::io::ErrorKind::NotFound {
                        Err(CausaError::ArchivoNoEncontrado { ruta })
                    } else if e.kind() == std::io::ErrorKind::PermissionDenied {
                        Err(CausaError::PermisosDenegados { ruta })
                    } else {
                        Err(CausaError::ErrorDeArchivo {
                            ruta,
                            detalle: e.to_string(),
                        })
                    }
                }
            }
        }
        "escribir_archivo" => {
            if args.len() != 2 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 2,
                    obtenido: args.len(),
                });
            }
            let contenido = match &args[1] {
                Valor::Texto(s) => s.clone(),
                otro => {
                    return Err(CausaError::AsignacionIncompatible {
                        esperado: "texto".to_string(),
                        obtenido: otro.nombre_tipo().to_string(),
                    });
                }
            };
            let ruta = match (&args[0], ruta_validada) {
                (_, Some(r)) => r.to_string(),
                (Valor::Texto(r), None) => r.clone(),
                (otro, None) => {
                    return Err(CausaError::AsignacionIncompatible {
                        esperado: "texto".to_string(),
                        obtenido: otro.nombre_tipo().to_string(),
                    });
                }
            };
            match std::fs::write(&ruta, contenido) {
                Ok(()) => Ok(Valor::Nulo),
                Err(e) => {
                    if e.kind() == std::io::ErrorKind::PermissionDenied {
                        Err(CausaError::PermisosDenegados { ruta })
                    } else {
                        Err(CausaError::ErrorDeArchivo {
                            ruta,
                            detalle: e.to_string(),
                        })
                    }
                }
            }
        }
        _ => Err(CausaError::VariableNoDefinida(nombre.to_string())),
    }
}

fn evaluar_builtin_fs(
    nombre: &str,
    args: &[Valor],
    linea: usize,
    columna: usize,
    entorno: &Entorno,
) -> Result<Valor, ErrorEjecucion> {
    match nombre {
        "existe_archivo" | "leer_archivo" => {
            if args.len() != 1 {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: nombre.to_string(),
                        esperado: 1,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            match &args[0] {
                Valor::Texto(ruta) => {
                    let ruta_segura = validar_ruta_archivo(ruta, entorno, linea, columna)?;
                    let ruta_str = ruta_segura.display().to_string();
                    fs_builtin_core(nombre, args, Some(&ruta_str))
                        .map_err(|c| err_builtin(c, linea, columna))
                }
                otro => Err(err_builtin(
                    CausaError::AsignacionIncompatible {
                        esperado: "texto".to_string(),
                        obtenido: otro.nombre_tipo().to_string(),
                    },
                    linea,
                    columna,
                )),
            }
        }
        "escribir_archivo" => {
            if args.len() != 2 {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: nombre.to_string(),
                        esperado: 2,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            match (&args[0], &args[1]) {
                (Valor::Texto(ruta), Valor::Texto(_)) => {
                    let ruta_segura = validar_ruta_archivo(ruta, entorno, linea, columna)?;
                    let ruta_str = ruta_segura.display().to_string();
                    fs_builtin_core(nombre, args, Some(&ruta_str))
                        .map_err(|c| err_builtin(c, linea, columna))
                }
                (Valor::Texto(_), otro) => Err(err_builtin(
                    CausaError::AsignacionIncompatible {
                        esperado: "texto".to_string(),
                        obtenido: otro.nombre_tipo().to_string(),
                    },
                    linea,
                    columna,
                )),
                (otro, _) => Err(err_builtin(
                    CausaError::AsignacionIncompatible {
                        esperado: "texto".to_string(),
                        obtenido: otro.nombre_tipo().to_string(),
                    },
                    linea,
                    columna,
                )),
            }
        }
        _ => Err(err_builtin(
            CausaError::VariableNoDefinida(nombre.to_string()),
            linea,
            columna,
        )),
    }
}

fn evaluar_builtin_colecciones(
    nombre: &str,
    args: &[Valor],
    linea: usize,
    columna: usize,
    entorno: &mut Entorno,
) -> Result<Valor, ErrorEjecucion> {
    match nombre {
        "map" | "filtrar" | "reducir" => coleccion_funcional_core(
            nombre,
            args,
            |func_val, call_args| entorno.llamar_por_valor(func_val, &call_args, linea, columna),
            |c| err_builtin(c, linea, columna),
        ),
        _ => Err(err_builtin(
            CausaError::VariableNoDefinida(nombre.to_string()),
            linea,
            columna,
        )),
    }
}

#[allow(clippy::result_large_err)]
pub(crate) fn math_builtin_core(nombre: &str, args: &[Valor]) -> Result<Valor, CausaError> {
    evaluar_builtin_matematicas(nombre, args, 0, 0).map_err(|e| *e.causa)
}

pub(crate) fn evaluar_builtin_matematicas(
    nombre: &str,
    args: &[Valor],
    linea: usize,
    columna: usize,
) -> Result<Valor, ErrorEjecucion> {
    match nombre {
        "abs" => {
            if args.len() != 1 {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: nombre.to_string(),
                        esperado: 1,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            match &args[0] {
                Valor::Entero(v) => match v.checked_abs() {
                    Some(a) => Ok(Valor::Entero(a)),
                    None => Err(err_builtin(
                        CausaError::Aritmetica(MotivoAritmetico::DesbordamientoEntero),
                        linea,
                        columna,
                    )),
                },
                Valor::Decimal(v) => Ok(Valor::Decimal(v.abs())),
                Valor::Real(v) => Ok(Valor::Real(v.abs())),
                otro => Err(err_builtin(
                    CausaError::AsignacionIncompatible {
                        esperado: "número".to_string(),
                        obtenido: otro.nombre_tipo().to_string(),
                    },
                    linea,
                    columna,
                )),
            }
        }
        "max" => {
            if args.len() != 2 {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: nombre.to_string(),
                        esperado: 2,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            match (&args[0], &args[1]) {
                (Valor::Entero(a), Valor::Entero(b)) => Ok(Valor::Entero(*a.max(b))),
                (Valor::Decimal(a), Valor::Decimal(b)) => Ok(Valor::Decimal(*a.max(b))),
                (Valor::Real(a), Valor::Real(b)) => Ok(Valor::Real(a.max(*b))),
                (Valor::Entero(a), Valor::Real(b)) => Ok(Valor::Real((*a as f64).max(*b))),
                (Valor::Real(a), Valor::Entero(b)) => Ok(Valor::Real(a.max(*b as f64))),
                _ => Err(err_builtin(
                    CausaError::AsignacionIncompatible {
                        esperado: "números compatibles".to_string(),
                        obtenido: args[0].nombre_tipo().to_string(),
                    },
                    linea,
                    columna,
                )),
            }
        }
        "min" => {
            if args.len() != 2 {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: nombre.to_string(),
                        esperado: 2,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            match (&args[0], &args[1]) {
                (Valor::Entero(a), Valor::Entero(b)) => Ok(Valor::Entero(*a.min(b))),
                (Valor::Decimal(a), Valor::Decimal(b)) => Ok(Valor::Decimal(*a.min(b))),
                (Valor::Real(a), Valor::Real(b)) => Ok(Valor::Real(a.min(*b))),
                (Valor::Entero(a), Valor::Real(b)) => Ok(Valor::Real((*a as f64).min(*b))),
                (Valor::Real(a), Valor::Entero(b)) => Ok(Valor::Real(a.min(*b as f64))),
                _ => Err(err_builtin(
                    CausaError::AsignacionIncompatible {
                        esperado: "números compatibles".to_string(),
                        obtenido: args[0].nombre_tipo().to_string(),
                    },
                    linea,
                    columna,
                )),
            }
        }
        "raiz" => {
            if args.len() != 1 {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: nombre.to_string(),
                        esperado: 1,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            let v = match &args[0] {
                Valor::Entero(x) => *x as f64,
                Valor::Decimal(x) => *x as f64 / FACTOR_ESCALA as f64,
                Valor::Real(x) => *x,
                otro => {
                    return Err(err_builtin(
                        CausaError::AsignacionIncompatible {
                            esperado: "número".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            Ok(Valor::Real(v.sqrt()))
        }
        "potencia" => {
            if args.len() != 2 {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: nombre.to_string(),
                        esperado: 2,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            match (&args[0], &args[1]) {
                (Valor::Entero(base), Valor::Entero(exp)) if *exp >= 0 => {
                    match base.checked_pow(*exp as u32) {
                        Some(r) => Ok(Valor::Entero(r)),
                        None => Err(err_builtin(
                            CausaError::Aritmetica(MotivoAritmetico::DesbordamientoEntero),
                            linea,
                            columna,
                        )),
                    }
                }
                _ => {
                    let base = match &args[0] {
                        Valor::Entero(x) => *x as f64,
                        Valor::Decimal(x) => *x as f64 / FACTOR_ESCALA as f64,
                        Valor::Real(x) => *x,
                        _ => {
                            return Err(err_builtin(
                                CausaError::AsignacionIncompatible {
                                    esperado: "número".to_string(),
                                    obtenido: args[0].nombre_tipo().to_string(),
                                },
                                linea,
                                columna,
                            ));
                        }
                    };
                    let exp = match &args[1] {
                        Valor::Entero(x) => *x as f64,
                        Valor::Decimal(x) => *x as f64 / FACTOR_ESCALA as f64,
                        Valor::Real(x) => *x,
                        _ => {
                            return Err(err_builtin(
                                CausaError::AsignacionIncompatible {
                                    esperado: "número".to_string(),
                                    obtenido: args[1].nombre_tipo().to_string(),
                                },
                                linea,
                                columna,
                            ));
                        }
                    };
                    Ok(Valor::Real(base.powf(exp)))
                }
            }
        }
        "piso" | "techo" | "redondear" => {
            if args.len() != 1 {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: nombre.to_string(),
                        esperado: 1,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            let n: i64 = match &args[0] {
                Valor::Entero(v) => *v,
                Valor::Decimal(v) => {
                    let s = FACTOR_ESCALA;
                    let base = *v / s;
                    let rem = *v % s;
                    let res = match nombre {
                        "piso" => {
                            if rem != 0 && *v < 0 {
                                base - 1
                            } else {
                                base
                            }
                        }
                        "techo" => {
                            if rem != 0 && *v > 0 {
                                base + 1
                            } else {
                                base
                            }
                        }
                        _ => {
                            // half away from zero
                            let sign: i128 = if *v < 0 { -1 } else { 1 };
                            let av = v.abs();
                            let abase = av / s;
                            let arem = av % s;
                            let arred = if arem * 2 >= s { abase + 1 } else { abase };
                            sign * arred
                        }
                    };
                    i64::try_from(res).map_err(|_| {
                        err_builtin(
                            CausaError::Aritmetica(MotivoAritmetico::DesbordamientoEntero),
                            linea,
                            columna,
                        )
                    })?
                }
                Valor::Real(v) => {
                    if !v.is_finite() {
                        return Err(err_builtin(
                            CausaError::Aritmetica(MotivoAritmetico::DesbordamientoEntero),
                            linea,
                            columna,
                        ));
                    }
                    let n = match nombre {
                        "piso" => v.floor(),
                        "techo" => v.ceil(),
                        _ => v.round(), // half away from zero
                    };
                    // Intervalo válido i64: [-2^63, 2^63). No usar i64::MAX as f64 (redondea a 2^63).
                    const LIMITE_SUP_EXCLUSIVO: f64 = 9223372036854775808.0_f64; // 2^63
                    if n < i64::MIN as f64 || n >= LIMITE_SUP_EXCLUSIVO {
                        return Err(err_builtin(
                            CausaError::Aritmetica(MotivoAritmetico::DesbordamientoEntero),
                            linea,
                            columna,
                        ));
                    }
                    // Safe: bounds checked above; dentro de [-2^63, 2^63).
                    n as i64
                }
                otro => {
                    return Err(err_builtin(
                        CausaError::AsignacionIncompatible {
                            esperado: "número".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            Ok(Valor::Entero(n))
        }
        _ => Err(err_builtin(
            CausaError::VariableNoDefinida(nombre.to_string()),
            linea,
            columna,
        )),
    }
}

#[allow(clippy::result_large_err)]
pub(crate) fn text_builtin_core(nombre: &str, args: &[Valor]) -> Result<Valor, CausaError> {
    match nombre {
        "longitud" => {
            if args.len() != 1 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 1,
                    obtenido: args.len(),
                });
            }
            match &args[0] {
                Valor::Texto(t) => Ok(Valor::Entero(t.chars().count() as i64)),
                Valor::Lista(v) | Valor::Arreglo(v) => Ok(Valor::Entero(v.len() as i64)),
                Valor::Objeto(m) => Ok(Valor::Entero(m.len() as i64)),
                otro => Err(CausaError::AsignacionIncompatible {
                    esperado: "texto, lista, arreglo u objeto".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
            }
        }
        "empieza_con" => {
            if args.len() != 2 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 2,
                    obtenido: args.len(),
                });
            }
            match (&args[0], &args[1]) {
                (Valor::Texto(t), Valor::Texto(sub)) => {
                    Ok(Valor::Logico(t.starts_with(sub.as_str())))
                }
                (Valor::Texto(_), otro) => Err(CausaError::AsignacionIncompatible {
                    esperado: "texto".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
                (otro, _) => Err(CausaError::AsignacionIncompatible {
                    esperado: "texto".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
            }
        }
        "termina_con" => {
            if args.len() != 2 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 2,
                    obtenido: args.len(),
                });
            }
            match (&args[0], &args[1]) {
                (Valor::Texto(t), Valor::Texto(sub)) => {
                    Ok(Valor::Logico(t.ends_with(sub.as_str())))
                }
                (Valor::Texto(_), otro) => Err(CausaError::AsignacionIncompatible {
                    esperado: "texto".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
                (otro, _) => Err(CausaError::AsignacionIncompatible {
                    esperado: "texto".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
            }
        }
        "es_vacio" => {
            if args.len() != 1 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 1,
                    obtenido: args.len(),
                });
            }
            match &args[0] {
                Valor::Texto(t) => Ok(Valor::Logico(t.is_empty())),
                Valor::Arreglo(e) | Valor::Lista(e) => Ok(Valor::Logico(e.is_empty())),
                otro => Err(CausaError::AsignacionIncompatible {
                    esperado: "texto, arreglo o lista".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
            }
        }
        "mayusculas" => {
            if args.len() != 1 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 1,
                    obtenido: args.len(),
                });
            }
            match &args[0] {
                Valor::Texto(t) => Ok(Valor::Texto(t.to_uppercase())),
                otro => Err(CausaError::AsignacionIncompatible {
                    esperado: "texto".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
            }
        }
        "minusculas" => {
            if args.len() != 1 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 1,
                    obtenido: args.len(),
                });
            }
            match &args[0] {
                Valor::Texto(t) => Ok(Valor::Texto(t.to_lowercase())),
                otro => Err(CausaError::AsignacionIncompatible {
                    esperado: "texto".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
            }
        }
        "recortar" => {
            if args.len() != 1 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 1,
                    obtenido: args.len(),
                });
            }
            match &args[0] {
                Valor::Texto(t) => Ok(Valor::Texto(t.trim().to_string())),
                otro => Err(CausaError::AsignacionIncompatible {
                    esperado: "texto".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
            }
        }
        "a_entero" => {
            if args.len() != 1 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 1,
                    obtenido: args.len(),
                });
            }
            match &args[0] {
                Valor::Texto(t) => t.trim().parse::<i64>().map(Valor::Entero).map_err(|_| {
                    CausaError::ConversionTextoInvalida {
                        valor: t.clone(),
                        esperado: "entero".to_string(),
                    }
                }),
                otro => Err(CausaError::AsignacionIncompatible {
                    esperado: "texto".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
            }
        }
        "a_decimal" => {
            if args.len() != 1 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 1,
                    obtenido: args.len(),
                });
            }
            match &args[0] {
                Valor::Texto(t) => Valor::decimal_desde_lexema(t.trim()).map_err(|_| {
                    CausaError::ConversionTextoInvalida {
                        valor: t.clone(),
                        esperado: "decimal".to_string(),
                    }
                }),
                otro => Err(CausaError::AsignacionIncompatible {
                    esperado: "texto".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
            }
        }
        "a_real" => {
            if args.len() != 1 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 1,
                    obtenido: args.len(),
                });
            }
            match &args[0] {
                Valor::Texto(t) => t.trim().parse::<f64>().map(Valor::Real).map_err(|_| {
                    CausaError::ConversionTextoInvalida {
                        valor: t.clone(),
                        esperado: "real".to_string(),
                    }
                }),
                otro => Err(CausaError::AsignacionIncompatible {
                    esperado: "texto".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
            }
        }
        "repetir" => {
            if args.len() != 2 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 2,
                    obtenido: args.len(),
                });
            }
            match (&args[0], &args[1]) {
                (Valor::Texto(s), Valor::Entero(n)) => {
                    if *n < 0 {
                        return Err(CausaError::AsignacionIncompatible {
                            esperado: "entero no negativo".to_string(),
                            obtenido: "entero negativo".to_string(),
                        });
                    }
                    Ok(Valor::Texto(s.repeat(*n as usize)))
                }
                (Valor::Texto(_), otro) => Err(CausaError::AsignacionIncompatible {
                    esperado: "entero".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
                (otro, _) => Err(CausaError::AsignacionIncompatible {
                    esperado: "texto".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
            }
        }
        "reemplazar" => {
            if args.len() != 3 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 3,
                    obtenido: args.len(),
                });
            }
            match (&args[0], &args[1], &args[2]) {
                (Valor::Texto(t), Valor::Texto(buscar), Valor::Texto(nuevo)) => {
                    Ok(Valor::Texto(t.replace(buscar, nuevo)))
                }
                (Valor::Texto(_), Valor::Texto(_), otro) => {
                    Err(CausaError::AsignacionIncompatible {
                        esperado: "texto".to_string(),
                        obtenido: otro.nombre_tipo().to_string(),
                    })
                }
                (Valor::Texto(_), otro, _) => Err(CausaError::AsignacionIncompatible {
                    esperado: "texto".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
                (otro, _, _) => Err(CausaError::AsignacionIncompatible {
                    esperado: "texto".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
            }
        }
        "subcadena" => {
            if args.len() != 3 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 3,
                    obtenido: args.len(),
                });
            }
            match (&args[0], &args[1], &args[2]) {
                (Valor::Texto(t), Valor::Entero(inicio), Valor::Entero(fin)) => {
                    let chars: Vec<char> = t.chars().collect();
                    let (i, f) = (*inicio, *fin);
                    if i < 0 || f < 0 || i > f || f as usize > chars.len() {
                        let indice = if i < 0 {
                            i
                        } else if f < 0 {
                            f
                        } else if i > f {
                            i
                        } else {
                            f
                        };
                        return Err(CausaError::IndiceTextoFueraDeRango {
                            indice,
                            longitud: chars.len(),
                        });
                    }
                    Ok(Valor::Texto(
                        chars[i as usize..f as usize].iter().collect::<String>(),
                    ))
                }
                (Valor::Texto(_), Valor::Entero(_), otro) => {
                    Err(CausaError::AsignacionIncompatible {
                        esperado: "entero".to_string(),
                        obtenido: otro.nombre_tipo().to_string(),
                    })
                }
                (Valor::Texto(_), otro, _) => Err(CausaError::AsignacionIncompatible {
                    esperado: "entero".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
                (otro, _, _) => Err(CausaError::AsignacionIncompatible {
                    esperado: "texto".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
            }
        }
        "dividir" => {
            if args.len() != 2 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 2,
                    obtenido: args.len(),
                });
            }
            match (&args[0], &args[1]) {
                (Valor::Texto(t), Valor::Texto(sep)) => {
                    if sep.is_empty() {
                        return Err(CausaError::SeparadorVacio);
                    }
                    let partes: Vec<Valor> =
                        t.split(sep).map(|p| Valor::Texto(p.to_string())).collect();
                    Ok(Valor::Lista(partes))
                }
                (Valor::Texto(_), otro) => Err(CausaError::AsignacionIncompatible {
                    esperado: "texto".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
                (otro, _) => Err(CausaError::AsignacionIncompatible {
                    esperado: "texto".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
            }
        }
        "unir" => {
            if args.len() != 2 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 2,
                    obtenido: args.len(),
                });
            }
            match (&args[0], &args[1]) {
                (Valor::Lista(items), Valor::Texto(sep)) => {
                    let mut partes = Vec::with_capacity(items.len());
                    for item in items {
                        match item {
                            Valor::Texto(s) => partes.push(s.clone()),
                            otro => {
                                return Err(CausaError::ConversionTextoInvalida {
                                    valor: otro.to_string(),
                                    esperado: "texto".to_string(),
                                });
                            }
                        }
                    }
                    Ok(Valor::Texto(partes.join(sep)))
                }
                (Valor::Lista(_), otro) => Err(CausaError::AsignacionIncompatible {
                    esperado: "texto".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
                (otro, _) => Err(CausaError::AsignacionIncompatible {
                    esperado: "lista<texto>".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
            }
        }
        "texto" => {
            if args.len() != 1 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 1,
                    obtenido: args.len(),
                });
            }
            Ok(Valor::Texto(args[0].to_string()))
        }
        _ => Err(CausaError::VariableNoDefinida(nombre.to_string())),
    }
}

fn evaluar_builtin_texto(
    nombre: &str,
    args: &[Valor],
    linea: usize,
    columna: usize,
) -> Result<Valor, ErrorEjecucion> {
    match nombre {
        "longitud" => text_builtin_core(nombre, args).map_err(|c| err_builtin(c, linea, columna)),
        "empieza_con" | "termina_con" | "es_vacio" | "mayusculas" | "minusculas" | "recortar" => {
            text_builtin_core(nombre, args).map_err(|c| err_builtin(c, linea, columna))
        }
        "repetir" | "reemplazar" | "subcadena" | "dividir" | "unir" | "a_entero" | "a_decimal"
        | "a_real" | "texto" => {
            text_builtin_core(nombre, args).map_err(|c| err_builtin(c, linea, columna))
        }
        _ => Err(err_builtin(
            CausaError::VariableNoDefinida(nombre.to_string()),
            linea,
            columna,
        )),
    }
}

#[allow(clippy::result_large_err)]
#[cfg_attr(target_arch = "wasm32", allow(unreachable_code))]
pub(crate) fn tiempo_builtin_core(nombre: &str, args: &[Valor]) -> Result<Valor, CausaError> {
    match nombre {
        "ahora" => {
            #[cfg(target_arch = "wasm32")]
            {
                let _ = args;
                return Err(CausaError::NoSoportado {
                    mensaje: "ahora no disponible en backend wasm32 (usar import de host/tiempo)"
                        .to_string(),
                });
            }
            if !args.is_empty() {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 0,
                    obtenido: args.len(),
                });
            }
            Ok(crate::fechas::ahora())
        }
        "fecha_actual" => {
            #[cfg(target_arch = "wasm32")]
            {
                let _ = args;
                return Err(CausaError::NoSoportado {
                    mensaje:
                        "fecha_actual no disponible en backend wasm32 (usar import de host/tiempo)"
                            .to_string(),
                });
            }
            if !args.is_empty() {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 0,
                    obtenido: args.len(),
                });
            }
            Ok(crate::fechas::fecha_actual())
        }
        "formatear_fecha" => {
            if args.len() != 2 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 2,
                    obtenido: args.len(),
                });
            }
            let ms = match &args[0] {
                Valor::Entero(v) => *v,
                otro => {
                    return Err(CausaError::AsignacionIncompatible {
                        esperado: "entero".to_string(),
                        obtenido: otro.nombre_tipo().to_string(),
                    });
                }
            };
            let formato = match &args[1] {
                Valor::Texto(s) => s.clone(),
                otro => {
                    return Err(CausaError::AsignacionIncompatible {
                        esperado: "texto".to_string(),
                        obtenido: otro.nombre_tipo().to_string(),
                    });
                }
            };
            Ok(crate::fechas::formatear_fecha(ms, &formato))
        }
        _ => Err(CausaError::VariableNoDefinida(nombre.to_string())),
    }
}

#[cfg(all(target_arch = "wasm32", feature = "wasm-web"))]
mod web_host {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = console, js_name = log)]
        pub fn js_console_log(s: &str);
        #[wasm_bindgen(js_namespace = Date, js_name = now)]
        pub fn js_date_now() -> f64;
    }

    #[wasm_bindgen(inline_js = "
export function bsk_storage_get(key) {
  try { const v = globalThis.localStorage?.getItem(key); return v == null ? '' : String(v); }
  catch (e) { return ''; }
}
export function bsk_storage_set(key, value) {
  try { globalThis.localStorage?.setItem(key, value); return true; }
  catch (e) { return false; }
}
export function bsk_dom_get_text(id) {
  try { const el = globalThis.document?.getElementById(id); return el ? (el.textContent ?? '') : ''; }
  catch (e) { return ''; }
}
export function bsk_dom_set_text(id, value) {
  try { const el = globalThis.document?.getElementById(id); if (el) { el.textContent = value; return true; } return false; }
  catch (e) { return false; }
}
export function bsk_dom_get_value(id) {
  try { const el = globalThis.document?.getElementById(id); return el && ('value' in el) ? String(el.value ?? '') : ''; }
  catch (e) { return ''; }
}
export function bsk_dom_set_value(id, value) {
  try { const el = globalThis.document?.getElementById(id); if (el && ('value' in el)) { el.value = value; return true; } return false; }
  catch (e) { return false; }
}
export function bsk_fetch_text(url) {
  try {
    // Sync XHR: simple para demo/spike. Limitado por CORS y bloquea hilo UI.
    const xhr = new XMLHttpRequest();
    xhr.open('GET', url, false);
    xhr.send(null);
    if (xhr.status >= 200 && xhr.status < 300) return String(xhr.responseText ?? '');
    return `__BSK_FETCH_ERROR__:HTTP ${xhr.status}`;
  } catch (e) {
    return `__BSK_FETCH_ERROR__:${String(e)}`;
  }
}
")]
    extern "C" {
        #[wasm_bindgen(js_name = bsk_storage_get)]
        pub fn js_storage_get(key: &str) -> String;
        #[wasm_bindgen(js_name = bsk_storage_set)]
        pub fn js_storage_set(key: &str, value: &str) -> bool;
        #[wasm_bindgen(js_name = bsk_dom_get_text)]
        pub fn js_dom_get_text(id: &str) -> String;
        #[wasm_bindgen(js_name = bsk_dom_set_text)]
        pub fn js_dom_set_text(id: &str, value: &str) -> bool;
        #[wasm_bindgen(js_name = bsk_dom_get_value)]
        pub fn js_dom_get_value(id: &str) -> String;
        #[wasm_bindgen(js_name = bsk_dom_set_value)]
        pub fn js_dom_set_value(id: &str, value: &str) -> bool;
        #[wasm_bindgen(js_name = bsk_fetch_text)]
        pub fn js_fetch_text(url: &str) -> String;
    }
}

#[cfg(all(target_arch = "wasm32", feature = "wasm-web"))]
pub(crate) fn web_host_log(s: &str) {
    web_host::js_console_log(s);
}
#[cfg(all(target_arch = "wasm32", feature = "wasm-web"))]
pub(crate) fn web_host_ahora_ms() -> i64 {
    web_host::js_date_now() as i64
}
#[cfg(all(target_arch = "wasm32", feature = "wasm-web"))]
pub(crate) fn web_host_storage_get(key: &str) -> String {
    web_host::js_storage_get(key)
}
#[cfg(all(target_arch = "wasm32", feature = "wasm-web"))]
pub(crate) fn web_host_storage_set(key: &str, value: &str) -> bool {
    web_host::js_storage_set(key, value)
}
#[cfg(all(target_arch = "wasm32", feature = "wasm-web"))]
pub(crate) fn web_host_dom_get_text(id: &str) -> String {
    web_host::js_dom_get_text(id)
}
#[cfg(all(target_arch = "wasm32", feature = "wasm-web"))]
pub(crate) fn web_host_dom_set_text(id: &str, value: &str) -> bool {
    web_host::js_dom_set_text(id, value)
}
#[cfg(all(target_arch = "wasm32", feature = "wasm-web"))]
pub(crate) fn web_host_dom_get_value(id: &str) -> String {
    web_host::js_dom_get_value(id)
}
#[cfg(all(target_arch = "wasm32", feature = "wasm-web"))]
pub(crate) fn web_host_dom_set_value(id: &str, value: &str) -> bool {
    web_host::js_dom_set_value(id, value)
}
#[cfg(all(target_arch = "wasm32", feature = "wasm-web"))]
pub(crate) fn web_host_fetch_text(url: &str) -> String {
    web_host::js_fetch_text(url)
}

fn evaluar_builtin_web(
    nombre: &str,
    args: &[Valor],
    linea: usize,
    columna: usize,
) -> Result<Valor, ErrorEjecucion> {
    match nombre {
        "web_consola_log" => {
            if args.len() != 1 {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: nombre.to_string(),
                        esperado: 1,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            #[cfg(all(target_arch = "wasm32", feature = "wasm-web"))]
            {
                web_host::js_console_log(&args[0].to_string());
                Ok(Valor::Nulo)
            }
            #[cfg(not(all(target_arch = "wasm32", feature = "wasm-web")))]
            {
                let _ = args;
                Err(err_builtin(
                    CausaError::NoSoportado {
                        mensaje: "web_consola_log solo disponible en wasm32 (feature wasm-web)"
                            .to_string(),
                    },
                    linea,
                    columna,
                ))
            }
        }
        "web_ahora_ms" => {
            if !args.is_empty() {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: nombre.to_string(),
                        esperado: 0,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            #[cfg(all(target_arch = "wasm32", feature = "wasm-web"))]
            {
                Ok(Valor::Entero(web_host::js_date_now() as i64))
            }
            #[cfg(not(all(target_arch = "wasm32", feature = "wasm-web")))]
            {
                Err(err_builtin(
                    CausaError::NoSoportado {
                        mensaje: "web_ahora_ms solo disponible en wasm32 (feature wasm-web)"
                            .to_string(),
                    },
                    linea,
                    columna,
                ))
            }
        }
        "web_storage_leer" => {
            if args.len() != 1 {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: nombre.to_string(),
                        esperado: 1,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            let clave = match &args[0] {
                Valor::Texto(s) => s.clone(),
                otro => {
                    return Err(err_builtin(
                        CausaError::TipoParametroIncompatible {
                            funcion: nombre.to_string(),
                            parametro: "clave".to_string(),
                            esperado: "texto".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            #[cfg(all(target_arch = "wasm32", feature = "wasm-web"))]
            {
                Ok(Valor::Texto(web_host::js_storage_get(&clave)))
            }
            #[cfg(not(all(target_arch = "wasm32", feature = "wasm-web")))]
            {
                let _ = clave;
                Err(err_builtin(
                    CausaError::NoSoportado {
                        mensaje: "web_storage_leer solo disponible en wasm32 (feature wasm-web)"
                            .to_string(),
                    },
                    linea,
                    columna,
                ))
            }
        }
        "web_storage_guardar" => {
            if args.len() != 2 {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: nombre.to_string(),
                        esperado: 2,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            let clave = match &args[0] {
                Valor::Texto(s) => s.clone(),
                otro => {
                    return Err(err_builtin(
                        CausaError::TipoParametroIncompatible {
                            funcion: nombre.to_string(),
                            parametro: "clave".to_string(),
                            esperado: "texto".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            let valor = match &args[1] {
                Valor::Texto(s) => s.clone(),
                otro => {
                    return Err(err_builtin(
                        CausaError::TipoParametroIncompatible {
                            funcion: nombre.to_string(),
                            parametro: "valor".to_string(),
                            esperado: "texto".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            #[cfg(all(target_arch = "wasm32", feature = "wasm-web"))]
            {
                web_host::js_storage_set(&clave, &valor);
                Ok(Valor::Nulo)
            }
            #[cfg(not(all(target_arch = "wasm32", feature = "wasm-web")))]
            {
                let _ = (clave, valor);
                Err(err_builtin(
                    CausaError::NoSoportado {
                        mensaje: "web_storage_guardar solo disponible en wasm32 (feature wasm-web)"
                            .to_string(),
                    },
                    linea,
                    columna,
                ))
            }
        }
        "web_dom_obtener_texto" => {
            if args.len() != 1 {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: nombre.to_string(),
                        esperado: 1,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            let id = match &args[0] {
                Valor::Texto(s) => s.clone(),
                otro => {
                    return Err(err_builtin(
                        CausaError::TipoParametroIncompatible {
                            funcion: nombre.to_string(),
                            parametro: "id".to_string(),
                            esperado: "texto".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            #[cfg(all(target_arch = "wasm32", feature = "wasm-web"))]
            {
                Ok(Valor::Texto(web_host::js_dom_get_text(&id)))
            }
            #[cfg(not(all(target_arch = "wasm32", feature = "wasm-web")))]
            {
                let _ = id;
                Err(err_builtin(
                    CausaError::NoSoportado {
                        mensaje:
                            "web_dom_obtener_texto solo disponible en wasm32 (feature wasm-web)"
                                .to_string(),
                    },
                    linea,
                    columna,
                ))
            }
        }
        "web_dom_poner_texto" => {
            if args.len() != 2 {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: nombre.to_string(),
                        esperado: 2,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            let id = match &args[0] {
                Valor::Texto(s) => s.clone(),
                otro => {
                    return Err(err_builtin(
                        CausaError::TipoParametroIncompatible {
                            funcion: nombre.to_string(),
                            parametro: "id".to_string(),
                            esperado: "texto".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            let valor = match &args[1] {
                Valor::Texto(s) => s.clone(),
                otro => {
                    return Err(err_builtin(
                        CausaError::TipoParametroIncompatible {
                            funcion: nombre.to_string(),
                            parametro: "valor".to_string(),
                            esperado: "texto".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            #[cfg(all(target_arch = "wasm32", feature = "wasm-web"))]
            {
                web_host::js_dom_set_text(&id, &valor);
                Ok(Valor::Nulo)
            }
            #[cfg(not(all(target_arch = "wasm32", feature = "wasm-web")))]
            {
                let _ = (id, valor);
                Err(err_builtin(
                    CausaError::NoSoportado {
                        mensaje: "web_dom_poner_texto solo disponible en wasm32 (feature wasm-web)"
                            .to_string(),
                    },
                    linea,
                    columna,
                ))
            }
        }
        "web_dom_obtener_valor" => {
            if args.len() != 1 {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: nombre.to_string(),
                        esperado: 1,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            let id = match &args[0] {
                Valor::Texto(s) => s.clone(),
                otro => {
                    return Err(err_builtin(
                        CausaError::TipoParametroIncompatible {
                            funcion: nombre.to_string(),
                            parametro: "id".to_string(),
                            esperado: "texto".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            #[cfg(all(target_arch = "wasm32", feature = "wasm-web"))]
            {
                Ok(Valor::Texto(web_host::js_dom_get_value(&id)))
            }
            #[cfg(not(all(target_arch = "wasm32", feature = "wasm-web")))]
            {
                let _ = id;
                Err(err_builtin(
                    CausaError::NoSoportado {
                        mensaje:
                            "web_dom_obtener_valor solo disponible en wasm32 (feature wasm-web)"
                                .to_string(),
                    },
                    linea,
                    columna,
                ))
            }
        }
        "web_dom_poner_valor" => {
            if args.len() != 2 {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: nombre.to_string(),
                        esperado: 2,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            let id = match &args[0] {
                Valor::Texto(s) => s.clone(),
                otro => {
                    return Err(err_builtin(
                        CausaError::TipoParametroIncompatible {
                            funcion: nombre.to_string(),
                            parametro: "id".to_string(),
                            esperado: "texto".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            let valor = match &args[1] {
                Valor::Texto(s) => s.clone(),
                otro => {
                    return Err(err_builtin(
                        CausaError::TipoParametroIncompatible {
                            funcion: nombre.to_string(),
                            parametro: "valor".to_string(),
                            esperado: "texto".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            #[cfg(all(target_arch = "wasm32", feature = "wasm-web"))]
            {
                web_host::js_dom_set_value(&id, &valor);
                Ok(Valor::Nulo)
            }
            #[cfg(not(all(target_arch = "wasm32", feature = "wasm-web")))]
            {
                let _ = (id, valor);
                Err(err_builtin(
                    CausaError::NoSoportado {
                        mensaje: "web_dom_poner_valor solo disponible en wasm32 (feature wasm-web)"
                            .to_string(),
                    },
                    linea,
                    columna,
                ))
            }
        }
        "web_fetch_texto" => {
            if args.len() != 1 {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: nombre.to_string(),
                        esperado: 1,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            let url = match &args[0] {
                Valor::Texto(s) => s.clone(),
                otro => {
                    return Err(err_builtin(
                        CausaError::TipoParametroIncompatible {
                            funcion: nombre.to_string(),
                            parametro: "url".to_string(),
                            esperado: "texto".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            #[cfg(all(target_arch = "wasm32", feature = "wasm-web"))]
            {
                let r = web_host::js_fetch_text(&url);
                if let Some(err) = r.strip_prefix("__BSK_FETCH_ERROR__:") {
                    return Err(err_builtin(
                        CausaError::NoSoportado {
                            mensaje: format!("web_fetch_texto fallo: {err}"),
                        },
                        linea,
                        columna,
                    ));
                }
                Ok(Valor::Texto(r))
            }
            #[cfg(not(all(target_arch = "wasm32", feature = "wasm-web")))]
            {
                let _ = url;
                Err(err_builtin(
                    CausaError::NoSoportado {
                        mensaje: "web_fetch_texto solo disponible en wasm32 (feature wasm-web)"
                            .to_string(),
                    },
                    linea,
                    columna,
                ))
            }
        }
        _ => Err(err_builtin(
            CausaError::NoSoportado {
                mensaje: format!("{nombre} no disponible en este backend"),
            },
            linea,
            columna,
        )),
    }
}

fn evaluar_builtin_tiempo(
    nombre: &str,
    args: &[Valor],
    linea: usize,
    columna: usize,
) -> Result<Valor, ErrorEjecucion> {
    tiempo_builtin_core(nombre, args).map_err(|c| err_builtin(c, linea, columna))
}

#[allow(clippy::result_large_err)]
#[cfg_attr(target_arch = "wasm32", allow(unreachable_code))]
pub(crate) fn archivo_abrir_core(ruta: &str, modo: &str) -> Result<Valor, CausaError> {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (ruta, modo);
        return Err(CausaError::NoSoportado {
            mensaje: "abrir no disponible en backend wasm32 (sin sistema de archivos)".to_string(),
        });
    }
    let file_result = match modo {
        "leer" => std::fs::File::open(ruta),
        "escribir" => std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(ruta),
        "agregar" => std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(ruta),
        _ => {
            return Err(CausaError::ErrorDeArchivo {
                ruta: ruta.to_string(),
                detalle: format!("modo inválido: {modo}"),
            });
        }
    };
    let archivo = match file_result {
        Ok(f) => f,
        Err(e) => {
            if e.kind() == std::io::ErrorKind::NotFound {
                return Err(CausaError::ArchivoNoEncontrado {
                    ruta: ruta.to_string(),
                });
            }
            if e.kind() == std::io::ErrorKind::PermissionDenied {
                return Err(CausaError::PermisosDenegados {
                    ruta: ruta.to_string(),
                });
            }
            return Err(CausaError::ErrorDeArchivo {
                ruta: ruta.to_string(),
                detalle: e.to_string(),
            });
        }
    };
    let (lector, escritor) = match modo {
        "leer" => (Some(std::io::BufReader::new(archivo)), None),
        "escribir" | "agregar" => (None, Some(std::io::BufWriter::new(archivo))),
        _ => (None, None),
    };
    Ok(Valor::Archivo(std::sync::Arc::new(std::sync::Mutex::new(
        crate::valor::ArchivoInterno {
            ruta: ruta.to_string(),
            modo: modo.to_string(),
            cerrado: false,
            lector,
            escritor,
        },
    ))))
}

#[allow(clippy::result_large_err)]
#[cfg_attr(target_arch = "wasm32", allow(unreachable_code))]
pub(crate) fn archivo_handle_core(nombre: &str, args: &[Valor]) -> Result<Valor, CausaError> {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = args;
        return Err(CausaError::NoSoportado {
            mensaje: format!("{nombre} no disponible en backend wasm32 (sin sistema de archivos)"),
        });
    }
    match nombre {
        "leer_linea" => {
            if args.len() != 1 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 1,
                    obtenido: args.len(),
                });
            }
            match &args[0] {
                Valor::Archivo(arc) => {
                    let mut guard = arc.lock().unwrap_or_else(|e| e.into_inner());
                    if guard.cerrado {
                        return Err(CausaError::ArchivoYaCerrado);
                    }
                    let ruta = guard.ruta.clone();
                    let lector =
                        guard
                            .lector
                            .as_mut()
                            .ok_or_else(|| CausaError::ErrorDeArchivo {
                                ruta: ruta.clone(),
                                detalle: "archivo no abierto en modo lectura".to_string(),
                            })?;
                    let mut linea_texto = String::new();
                    match std::io::BufRead::read_line(lector, &mut linea_texto) {
                        Ok(0) => Ok(Valor::Texto(String::new())),
                        Ok(_) => {
                            if linea_texto.ends_with('\n') {
                                linea_texto.pop();
                            }
                            if linea_texto.ends_with('\r') {
                                linea_texto.pop();
                            }
                            Ok(Valor::Texto(linea_texto))
                        }
                        Err(e) => Err(CausaError::ErrorDeArchivo {
                            ruta,
                            detalle: e.to_string(),
                        }),
                    }
                }
                otro => Err(CausaError::AsignacionIncompatible {
                    esperado: "archivo".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
            }
        }
        "leer_todo" => {
            if args.len() != 1 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 1,
                    obtenido: args.len(),
                });
            }
            match &args[0] {
                Valor::Archivo(arc) => {
                    let mut guard = arc.lock().unwrap_or_else(|e| e.into_inner());
                    if guard.cerrado {
                        return Err(CausaError::ArchivoYaCerrado);
                    }
                    let ruta = guard.ruta.clone();
                    let lector =
                        guard
                            .lector
                            .as_mut()
                            .ok_or_else(|| CausaError::ErrorDeArchivo {
                                ruta: ruta.clone(),
                                detalle: "archivo no abierto en modo lectura".to_string(),
                            })?;
                    let mut contenido = String::new();
                    std::io::Read::read_to_string(lector, &mut contenido).map_err(|e| {
                        CausaError::ErrorDeArchivo {
                            ruta,
                            detalle: e.to_string(),
                        }
                    })?;
                    Ok(Valor::Texto(contenido))
                }
                otro => Err(CausaError::AsignacionIncompatible {
                    esperado: "archivo".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
            }
        }
        "escribir" => {
            if args.len() != 2 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 2,
                    obtenido: args.len(),
                });
            }
            match (&args[0], &args[1]) {
                (Valor::Archivo(arc), Valor::Texto(t)) => {
                    let mut guard = arc.lock().unwrap_or_else(|e| e.into_inner());
                    if guard.cerrado {
                        return Err(CausaError::ArchivoYaCerrado);
                    }
                    let ruta = guard.ruta.clone();
                    let escritor =
                        guard
                            .escritor
                            .as_mut()
                            .ok_or_else(|| CausaError::ErrorDeArchivo {
                                ruta: ruta.clone(),
                                detalle: "archivo no abierto en modo escritura".to_string(),
                            })?;
                    std::io::Write::write_all(escritor, t.as_bytes()).map_err(|e| {
                        CausaError::ErrorDeArchivo {
                            ruta,
                            detalle: e.to_string(),
                        }
                    })?;
                    Ok(Valor::Nulo)
                }
                (Valor::Archivo(_), otro) => Err(CausaError::AsignacionIncompatible {
                    esperado: "texto".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
                (otro, _) => Err(CausaError::AsignacionIncompatible {
                    esperado: "archivo".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
            }
        }
        "escribir_linea" => {
            if args.len() != 2 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 2,
                    obtenido: args.len(),
                });
            }
            match (&args[0], &args[1]) {
                (Valor::Archivo(arc), Valor::Texto(t)) => {
                    let mut guard = arc.lock().unwrap_or_else(|e| e.into_inner());
                    if guard.cerrado {
                        return Err(CausaError::ArchivoYaCerrado);
                    }
                    let ruta = guard.ruta.clone();
                    let escritor =
                        guard
                            .escritor
                            .as_mut()
                            .ok_or_else(|| CausaError::ErrorDeArchivo {
                                ruta: ruta.clone(),
                                detalle: "archivo no abierto en modo escritura".to_string(),
                            })?;
                    std::io::Write::write_all(escritor, t.as_bytes())
                        .and_then(|_| std::io::Write::write_all(escritor, b"\n"))
                        .map_err(|e| CausaError::ErrorDeArchivo {
                            ruta,
                            detalle: e.to_string(),
                        })?;
                    Ok(Valor::Nulo)
                }
                (Valor::Archivo(_), otro) => Err(CausaError::AsignacionIncompatible {
                    esperado: "texto".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
                (otro, _) => Err(CausaError::AsignacionIncompatible {
                    esperado: "archivo".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
            }
        }
        "cerrar" => {
            if args.len() != 1 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 1,
                    obtenido: args.len(),
                });
            }
            match &args[0] {
                Valor::Archivo(arc) => {
                    let mut guard = arc.lock().unwrap_or_else(|e| e.into_inner());
                    if let Some(w) = guard.escritor.as_mut() {
                        let _ = std::io::Write::flush(w);
                    }
                    guard.cerrado = true;
                    guard.lector = None;
                    guard.escritor = None;
                    Ok(Valor::Nulo)
                }
                otro => Err(CausaError::AsignacionIncompatible {
                    esperado: "archivo".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
            }
        }
        "fin_de_archivo" => {
            if args.len() != 1 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 1,
                    obtenido: args.len(),
                });
            }
            match &args[0] {
                Valor::Archivo(arc) => {
                    let mut guard = arc.lock().unwrap_or_else(|e| e.into_inner());
                    if guard.cerrado {
                        return Err(CausaError::ArchivoYaCerrado);
                    }
                    let ruta = guard.ruta.clone();
                    match guard.lector.as_mut() {
                        Some(lector) => {
                            let buf = std::io::BufRead::fill_buf(lector).map_err(|e| {
                                CausaError::ErrorDeArchivo {
                                    ruta,
                                    detalle: e.to_string(),
                                }
                            })?;
                            Ok(Valor::Logico(buf.is_empty()))
                        }
                        None => Ok(Valor::Logico(false)),
                    }
                }
                otro => Err(CausaError::AsignacionIncompatible {
                    esperado: "archivo".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
            }
        }
        _ => Err(CausaError::VariableNoDefinida(nombre.to_string())),
    }
}

fn evaluar_builtin_archivos(
    nombre: &str,
    args: &[Valor],
    linea: usize,
    columna: usize,
    entorno: &Entorno,
) -> Result<Valor, ErrorEjecucion> {
    match nombre {
        "abrir" => {
            if args.len() != 2 {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: nombre.to_string(),
                        esperado: 2,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            match (&args[0], &args[1]) {
                (Valor::Texto(ruta), Valor::Texto(modo)) => {
                    let ruta_segura = validar_ruta_archivo(ruta, entorno, linea, columna)?;
                    let ruta_segura_str = ruta_segura.display().to_string();
                    archivo_abrir_core(&ruta_segura_str, modo)
                        .map_err(|c| err_builtin(c, linea, columna))
                }
                _ => Err(err_builtin(
                    CausaError::AsignacionIncompatible {
                        esperado: "texto, texto".to_string(),
                        obtenido: args[0].nombre_tipo().to_string(),
                    },
                    linea,
                    columna,
                )),
            }
        }
        "leer_linea" | "leer_todo" | "escribir" | "escribir_linea" | "cerrar"
        | "fin_de_archivo" => {
            archivo_handle_core(nombre, args).map_err(|c| err_builtin(c, linea, columna))
        }
        _ => Err(err_builtin(
            CausaError::VariableNoDefinida(nombre.to_string()),
            linea,
            columna,
        )),
    }
}

#[allow(clippy::result_large_err)]
pub(crate) fn coleccion_mut_builtin_core(
    nombre: &str,
    args: &[Valor],
) -> Result<Valor, CausaError> {
    match nombre {
        "posicion" => {
            if args.len() != 2 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 2,
                    obtenido: args.len(),
                });
            }
            match (&args[0], &args[1]) {
                (Valor::Texto(t), Valor::Texto(sub)) => {
                    let idx = t
                        .find(sub.as_str())
                        .map(|b| t[..b].chars().count() as i64)
                        .unwrap_or(-1);
                    Ok(Valor::Entero(idx))
                }
                (Valor::Arreglo(xs), v) | (Valor::Lista(xs), v) => {
                    let idx = xs
                        .iter()
                        .position(|x| x == v)
                        .map(|i| i as i64)
                        .unwrap_or(-1);
                    Ok(Valor::Entero(idx))
                }
                (otro, _) => Err(CausaError::AsignacionIncompatible {
                    esperado: "texto, arreglo o lista".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
            }
        }
        "agregar" => {
            if args.len() != 2 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 2,
                    obtenido: args.len(),
                });
            }
            match &args[0] {
                Valor::Arreglo(v) => {
                    let mut n = v.clone();
                    n.push(args[1].clone());
                    Ok(Valor::Arreglo(n))
                }
                Valor::Lista(v) => {
                    let mut n = v.clone();
                    n.push(args[1].clone());
                    Ok(Valor::Lista(n))
                }
                otro => Err(CausaError::AsignacionIncompatible {
                    esperado: "arreglo o lista".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
            }
        }
        "eliminar" => {
            if args.len() != 2 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 2,
                    obtenido: args.len(),
                });
            }
            match (&args[0], &args[1]) {
                (Valor::Arreglo(v), Valor::Entero(i)) => match (*i).try_into() {
                    Ok(idx) if idx < v.len() => {
                        let mut n = v.clone();
                        n.remove(idx);
                        Ok(Valor::Arreglo(n))
                    }
                    _ => Err(CausaError::IndiceFueraDeRango {
                        indice: *i,
                        tamano: v.len(),
                    }),
                },
                (Valor::Lista(v), Valor::Entero(i)) => match (*i).try_into() {
                    Ok(idx) if idx < v.len() => {
                        let mut n = v.clone();
                        n.remove(idx);
                        Ok(Valor::Lista(n))
                    }
                    _ => Err(CausaError::IndiceFueraDeRango {
                        indice: *i,
                        tamano: v.len(),
                    }),
                },
                (Valor::Arreglo(_) | Valor::Lista(_), otro) => {
                    Err(CausaError::AsignacionIncompatible {
                        esperado: "entero".to_string(),
                        obtenido: otro.nombre_tipo().to_string(),
                    })
                }
                (otro, _) => Err(CausaError::AsignacionIncompatible {
                    esperado: "arreglo o lista".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
            }
        }
        _ => Err(CausaError::VariableNoDefinida(nombre.to_string())),
    }
}

fn evaluar_builtin_colecciones_mut(
    nombre: &str,
    args: &[Valor],
    linea: usize,
    columna: usize,
) -> Result<Valor, ErrorEjecucion> {
    match nombre {
        "posicion" => {
            coleccion_mut_builtin_core(nombre, args).map_err(|c| err_builtin(c, linea, columna))
        }
        "agregar" | "eliminar" => {
            coleccion_mut_builtin_core(nombre, args).map_err(|c| err_builtin(c, linea, columna))
        }
        _ => Err(err_builtin(
            CausaError::VariableNoDefinida(nombre.to_string()),
            linea,
            columna,
        )),
    }
}

#[allow(clippy::result_large_err)]
pub(crate) fn coleccion_funcional_core<E>(
    nombre: &str,
    args: &[Valor],
    mut invocar: impl FnMut(Valor, Vec<Valor>) -> Result<Valor, E>,
    mut mk_err: impl FnMut(CausaError) -> E,
) -> Result<Valor, E> {
    match nombre {
        "map" => {
            if args.len() != 2 {
                return Err(mk_err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 2,
                    obtenido: args.len(),
                }));
            }
            let func_val = args[1].clone();
            match &args[0] {
                Valor::Arreglo(v) => {
                    let mut out = Vec::new();
                    for item in v {
                        out.push(invocar(func_val.clone(), vec![item.clone()])?);
                    }
                    Ok(Valor::Arreglo(out))
                }
                Valor::Lista(v) => {
                    let mut out = Vec::new();
                    for item in v {
                        out.push(invocar(func_val.clone(), vec![item.clone()])?);
                    }
                    Ok(Valor::Lista(out))
                }
                otro => Err(mk_err(CausaError::AsignacionIncompatible {
                    esperado: "arreglo o lista".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                })),
            }
        }
        "filtrar" => {
            if args.len() != 2 {
                return Err(mk_err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 2,
                    obtenido: args.len(),
                }));
            }
            let func_val = args[1].clone();
            match &args[0] {
                Valor::Arreglo(v) => {
                    let mut out = Vec::new();
                    for item in v {
                        let r = invocar(func_val.clone(), vec![item.clone()])?;
                        match r {
                            Valor::Logico(true) => out.push(item.clone()),
                            Valor::Logico(false) => {}
                            otro => {
                                return Err(mk_err(CausaError::AsignacionIncompatible {
                                    esperado: "lógico".to_string(),
                                    obtenido: otro.nombre_tipo().to_string(),
                                }));
                            }
                        }
                    }
                    Ok(Valor::Arreglo(out))
                }
                Valor::Lista(v) => {
                    let mut out = Vec::new();
                    for item in v {
                        let r = invocar(func_val.clone(), vec![item.clone()])?;
                        match r {
                            Valor::Logico(true) => out.push(item.clone()),
                            Valor::Logico(false) => {}
                            otro => {
                                return Err(mk_err(CausaError::AsignacionIncompatible {
                                    esperado: "lógico".to_string(),
                                    obtenido: otro.nombre_tipo().to_string(),
                                }));
                            }
                        }
                    }
                    Ok(Valor::Lista(out))
                }
                otro => Err(mk_err(CausaError::AsignacionIncompatible {
                    esperado: "arreglo o lista".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                })),
            }
        }
        "reducir" => {
            if args.len() != 3 {
                return Err(mk_err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 3,
                    obtenido: args.len(),
                }));
            }
            let func_val = args[1].clone();
            let mut acc = args[2].clone();
            match &args[0] {
                Valor::Arreglo(v) | Valor::Lista(v) => {
                    for item in v {
                        acc = invocar(func_val.clone(), vec![acc.clone(), item.clone()])?;
                    }
                    Ok(acc)
                }
                otro => Err(mk_err(CausaError::AsignacionIncompatible {
                    esperado: "arreglo o lista".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                })),
            }
        }
        _ => Err(mk_err(CausaError::VariableNoDefinida(nombre.to_string()))),
    }
}

#[allow(clippy::result_large_err)]
pub(crate) fn coleccion_util_builtin_core(
    nombre: &str,
    args: &[Valor],
) -> Result<Valor, CausaError> {
    match nombre {
        "contiene" => {
            if args.len() != 2 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 2,
                    obtenido: args.len(),
                });
            }
            match &args[0] {
                Valor::Arreglo(v) | Valor::Lista(v) => Ok(Valor::Logico(
                    v.iter().any(|x| valores_iguales(x, &args[1])),
                )),
                Valor::Texto(t) => match &args[1] {
                    Valor::Texto(sub) => Ok(Valor::Logico(t.contains(sub))),
                    otro => Err(CausaError::AsignacionIncompatible {
                        esperado: "texto".to_string(),
                        obtenido: otro.nombre_tipo().to_string(),
                    }),
                },
                otro => Err(CausaError::AsignacionIncompatible {
                    esperado: "arreglo, lista o texto".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
            }
        }
        "invertir" => {
            if args.len() != 1 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 1,
                    obtenido: args.len(),
                });
            }
            match &args[0] {
                Valor::Arreglo(v) => {
                    let mut n = v.clone();
                    n.reverse();
                    Ok(Valor::Arreglo(n))
                }
                Valor::Lista(v) => {
                    let mut n = v.clone();
                    n.reverse();
                    Ok(Valor::Lista(n))
                }
                Valor::Texto(t) => {
                    let mut c: Vec<char> = t.chars().collect();
                    c.reverse();
                    Ok(Valor::Texto(c.into_iter().collect()))
                }
                otro => Err(CausaError::AsignacionIncompatible {
                    esperado: "arreglo, lista o texto".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
            }
        }
        "ordenar" => {
            if args.len() != 1 {
                return Err(CausaError::FirmaInvalida {
                    funcion: nombre.to_string(),
                    esperado: 1,
                    obtenido: args.len(),
                });
            }
            match &args[0] {
                Valor::Arreglo(v) => {
                    let mut n = v.clone();
                    if !ordenar_valores(&mut n) {
                        return Err(CausaError::AsignacionIncompatible {
                            esperado: "valores ordenables".to_string(),
                            obtenido: "valores no ordenables".to_string(),
                        });
                    }
                    Ok(Valor::Arreglo(n))
                }
                Valor::Lista(v) => {
                    let mut n = v.clone();
                    if !ordenar_valores(&mut n) {
                        return Err(CausaError::AsignacionIncompatible {
                            esperado: "valores ordenables".to_string(),
                            obtenido: "valores no ordenables".to_string(),
                        });
                    }
                    Ok(Valor::Lista(n))
                }
                Valor::Texto(t) => {
                    let mut c: Vec<char> = t.chars().collect();
                    c.sort();
                    Ok(Valor::Texto(c.into_iter().collect()))
                }
                otro => Err(CausaError::AsignacionIncompatible {
                    esperado: "arreglo, lista o texto".to_string(),
                    obtenido: otro.nombre_tipo().to_string(),
                }),
            }
        }
        _ => Err(CausaError::VariableNoDefinida(nombre.to_string())),
    }
}

fn evaluar_builtin_colecciones_util(
    nombre: &str,
    args: &[Valor],
    linea: usize,
    columna: usize,
) -> Result<Valor, ErrorEjecucion> {
    match nombre {
        "contiene" => {
            coleccion_util_builtin_core(nombre, args).map_err(|c| err_builtin(c, linea, columna))
        }
        "invertir" => {
            coleccion_util_builtin_core(nombre, args).map_err(|c| err_builtin(c, linea, columna))
        }
        "ordenar" => {
            coleccion_util_builtin_core(nombre, args).map_err(|c| err_builtin(c, linea, columna))
        }
        _ => Err(err_builtin(
            CausaError::VariableNoDefinida(nombre.to_string()),
            linea,
            columna,
        )),
    }
}

#[allow(clippy::result_large_err)]
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub(crate) fn http_enviar_respuesta_core(
    conn_val: &Valor,
    status: u16,
    resp_headers: Vec<(String, String)>,
    body: String,
) -> Result<Valor, CausaError> {
    let arc = match conn_val {
        Valor::ConexionHttp(a) => std::sync::Arc::clone(a),
        otro => {
            return Err(CausaError::AsignacionIncompatible {
                esperado: "conexion_http".into(),
                obtenido: otro.nombre_tipo().to_string(),
            });
        }
    };
    let mut conn = arc.lock().map_err(|_| CausaError::ErrorDeRed {
        url: "<conexion_http>".into(),
        detalle: "mutex envenenado".into(),
    })?;
    if conn.respondida {
        return Err(CausaError::ErrorDeRed {
            url: conn.peer.clone(),
            detalle: "conexión ya respondida".into(),
        });
    }
    let reason = match status {
        200 => "OK",
        201 => "Created",
        400 => "Bad Request",
        404 => "Not Found",
        500 => "Internal Server Error",
        _ => "OK",
    };
    let mut resp = format!("HTTP/1.1 {} {}\r\n", status, reason);
    let has_ct = resp_headers
        .iter()
        .any(|(k, _)| k.eq_ignore_ascii_case("content-type"));
    let has_cl = resp_headers
        .iter()
        .any(|(k, _)| k.eq_ignore_ascii_case("content-length"));
    let wants_close = resp_headers
        .iter()
        .any(|(k, v)| k.eq_ignore_ascii_case("connection") && v.eq_ignore_ascii_case("close"));
    let keep_alive = conn.keep_alive && !wants_close;
    if !has_ct {
        resp.push_str("Content-Type: text/plain; charset=utf-8\r\n");
    }
    if !has_cl {
        resp.push_str(&format!("Content-Length: {}\r\n", body.len()));
    }
    if keep_alive {
        resp.push_str("Connection: keep-alive\r\n");
    } else {
        resp.push_str("Connection: close\r\n");
    }
    for (k, v) in &resp_headers {
        resp.push_str(&format!("{}: {}\r\n", k, v));
    }
    resp.push_str("\r\n");
    resp.push_str(&body);
    use std::io::Write;
    conn.stream
        .write_all(resp.as_bytes())
        .map_err(|e| CausaError::ErrorDeRed {
            url: conn.peer.clone(),
            detalle: e.to_string(),
        })?;
    conn.stream.flush().ok();
    conn.respondida = true;
    conn.keep_alive = keep_alive;
    http_metric_inc_responses();
    http_metric_inc_status(status, body.len() as u64);
    eprintln!(
        "[basilisco-http] response status={} bytes={} peer={}",
        status,
        body.len(),
        conn.peer
    );
    Ok(Valor::Nulo)
}

#[allow(clippy::result_large_err)]
pub(crate) fn http_req_builtin_core(nombre: &str, args: &[Valor]) -> Result<Valor, CausaError> {
    let esperado = if nombre == "http_req_header" { 2 } else { 1 };
    if args.len() != esperado {
        return Err(CausaError::FirmaInvalida {
            funcion: nombre.to_string(),
            esperado,
            obtenido: args.len(),
        });
    }
    let a = match &args[0] {
        Valor::ConexionHttp(a) => std::sync::Arc::clone(a),
        otro => {
            return Err(CausaError::AsignacionIncompatible {
                esperado: "conexion_http".into(),
                obtenido: otro.nombre_tipo().to_string(),
            });
        }
    };
    let g = a.lock().map_err(|_| CausaError::ErrorDeRed {
        url: "<conexion_http>".into(),
        detalle: "mutex envenenado".into(),
    })?;
    let r = g.req.clone().ok_or_else(|| CausaError::ErrorDeRed {
        url: g.peer.clone(),
        detalle: "sin request".into(),
    })?;
    match nombre {
        "http_req_metodo" => Ok(Valor::Texto(r.metodo)),
        "http_req_ruta" => Ok(Valor::Texto(r.ruta)),
        "http_req_cuerpo" => Ok(Valor::Texto(r.body)),
        "http_req_path" => {
            let path = r
                .ruta
                .split_once('?')
                .map(|(p, _)| p.to_string())
                .unwrap_or(r.ruta);
            Ok(Valor::Texto(path))
        }
        "http_req_query" => {
            let q = r
                .ruta
                .split_once('?')
                .map(|(_, q)| q.to_string())
                .unwrap_or_default();
            Ok(Valor::Texto(q))
        }
        "http_req_header" => {
            let nombre_h = match &args[1] {
                Valor::Texto(s) => s.to_lowercase(),
                otro => {
                    return Err(CausaError::AsignacionIncompatible {
                        esperado: "texto".into(),
                        obtenido: otro.nombre_tipo().to_string(),
                    });
                }
            };
            for (k, v) in &r.headers {
                if k.to_lowercase() == nombre_h {
                    return Ok(Valor::Texto(v.clone()));
                }
            }
            Ok(Valor::Nulo)
        }
        _ => Err(CausaError::VariableNoDefinida(nombre.to_string())),
    }
}

fn evaluar_builtin_http_req(
    nombre: &str,
    args: &[Valor],
    linea: usize,
    columna: usize,
) -> Result<Valor, ErrorEjecucion> {
    http_req_builtin_core(nombre, args).map_err(|c| err_builtin(c, linea, columna))
}

#[allow(unused_variables)]
fn evaluar_builtin_http_servir(
    nombre: &str,
    args: &[Valor],
    linea: usize,
    columna: usize,
    entorno: &mut Entorno,
) -> Result<Valor, ErrorEjecucion> {
    match nombre {
        #[cfg(not(target_arch = "wasm32"))]
        "http_servir" => {
            if args.len() < 2 || args.len() > 4 {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: nombre.to_string(),
                        esperado: 2,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            let (listener, addr, tls_cfg) = match &args[0] {
                Valor::ServidorHttp(arc) => {
                    let g = arc.lock().map_err(|_| {
                        err_builtin(
                            CausaError::ErrorDeRed {
                                url: "<servidor_http>".into(),
                                detalle: "mutex envenenado".into(),
                            },
                            linea,
                            columna,
                        )
                    })?;
                    (
                        g.listener.try_clone().map_err(|e| {
                            err_builtin(
                                CausaError::ErrorDeRed {
                                    url: g.addr.clone(),
                                    detalle: e.to_string(),
                                },
                                linea,
                                columna,
                            )
                        })?,
                        g.addr.clone(),
                        g.tls.clone(),
                    )
                }
                otro => {
                    return Err(err_builtin(
                        CausaError::AsignacionIncompatible {
                            esperado: "servidor_http".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            let func_name = match &args[1] {
                Valor::Texto(s) => s.clone(),
                otro => {
                    return Err(err_builtin(
                        CausaError::AsignacionIncompatible {
                            esperado: "texto".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            if !entorno.funciones.contains_key(&func_name) {
                return Err(err_builtin(
                    CausaError::TareaFuncionNoEncontrada { nombre: func_name },
                    linea,
                    columna,
                ));
            }
            let mut timeout_ms: u64 = 30000;
            let mut max_workers: usize = 64;
            let mut max_body: usize = 1024 * 1024;
            let mut read_timeout_ms: u64 = 5000;
            let mut max_header_bytes: usize = 16 * 1024;
            let mut max_headers: usize = 100;
            if args.len() >= 3 {
                match &args[2] {
                    Valor::Entero(n) if *n >= 0 => timeout_ms = *n as u64,
                    Valor::Objeto(m) => {
                        if let Some(Valor::Entero(n)) = m.get("timeout_ms")
                            && *n >= 0
                        {
                            timeout_ms = *n as u64;
                        }
                        if let Some(Valor::Entero(n)) = m.get("max_workers")
                            && *n > 0
                        {
                            max_workers = *n as usize;
                        }
                        if let Some(Valor::Entero(n)) = m.get("max_body_bytes")
                            && *n > 0
                        {
                            max_body = *n as usize;
                        }
                        if let Some(Valor::Entero(n)) = m.get("read_timeout_ms")
                            && *n > 0
                        {
                            read_timeout_ms = *n as u64;
                        }
                        if let Some(Valor::Entero(n)) = m.get("max_header_bytes")
                            && *n > 0
                        {
                            max_header_bytes = *n as usize;
                        }
                        if let Some(Valor::Entero(n)) = m.get("max_headers")
                            && *n > 0
                        {
                            max_headers = *n as usize;
                        }
                    }
                    otro => {
                        return Err(err_builtin(
                            CausaError::AsignacionIncompatible {
                                esperado: "entero o mapa".into(),
                                obtenido: otro.nombre_tipo().to_string(),
                            },
                            linea,
                            columna,
                        ));
                    }
                }
            }
            if args.len() == 4 {
                match &args[3] {
                    Valor::Entero(n) if *n > 0 => max_workers = *n as usize,
                    otro => {
                        return Err(err_builtin(
                            CausaError::AsignacionIncompatible {
                                esperado: "entero".into(),
                                obtenido: otro.nombre_tipo().to_string(),
                            },
                            linea,
                            columna,
                        ));
                    }
                }
            }
            let sem =
                std::sync::Arc::new((std::sync::Mutex::new(0usize), std::sync::Condvar::new()));
            let env_base = entorno.clone();
            let canales_ctx = canales_actual();
            let tareas_ctx = tareas_actual();
            loop {
                {
                    let (lock, cv) = &*sem;
                    let mut count = lock.lock().unwrap_or_else(|e| e.into_inner());
                    while *count >= max_workers {
                        count = cv.wait(count).unwrap_or_else(|e| e.into_inner());
                    }
                    *count += 1;
                }
                let conn = match builtin_http_aceptar_simple_cfg_tls(
                    &listener,
                    &addr,
                    timeout_ms,
                    max_body,
                    read_timeout_ms,
                    max_header_bytes,
                    max_headers,
                    tls_cfg.clone(),
                ) {
                    Ok(c) => c,
                    Err(e) => {
                        let (lock, cv) = &*sem;
                        let mut count = lock.lock().unwrap_or_else(|e| e.into_inner());
                        *count = count.saturating_sub(1);
                        cv.notify_one();
                        if e == "timeout esperando conexión" {
                            continue;
                        }
                        return Err(err_builtin(
                            CausaError::ErrorDeRed {
                                url: addr.clone(),
                                detalle: e,
                            },
                            linea,
                            columna,
                        ));
                    }
                };
                let env_clone = env_base.clone();
                let fn_name = func_name.clone();
                let sem2 = std::sync::Arc::clone(&sem);
                let ch = canales_ctx.clone();
                let ta = tareas_ctx.clone();
                let ff = ffi_contexto_actual();
                std::thread::spawn(move || {
                    instalar_registros(ch, ta, ff);
                    let mut env = env_clone;
                    let conn_val = conn;
                    loop {
                        let argumentos = vec![Expresion::Literal {
                            valor: conn_val.clone(),
                            linea: 0,
                            columna: 0,
                        }];
                        let expr = Expresion::Llamada {
                            nombre: fn_name.clone(),
                            argumentos,
                            argumentos_tipo: Vec::new(),
                            linea: 0,
                            columna: 0,
                        };
                        let _ = evaluar_con(&expr, &mut env);
                        // keep-alive: leer siguiente request en la misma conexión
                        let next = {
                            let mut g = match &conn_val {
                                Valor::ConexionHttp(a) => match a.lock() {
                                    Ok(x) => x,
                                    Err(_) => break,
                                },
                                _ => break,
                            };
                            if !g.respondida || !g.keep_alive {
                                break;
                            }
                            let peer = g.peer.clone();
                            let extra = std::mem::take(&mut g.buf_extra);
                            match builtin_http_leer_request(
                                &mut g.stream,
                                &peer,
                                5000,
                                1024 * 1024,
                                extra,
                            ) {
                                Ok((req, keep_alive, next_extra)) => {
                                    g.req = Some(req);
                                    g.respondida = false;
                                    g.keep_alive = keep_alive;
                                    g.buf_extra = next_extra;
                                    true
                                }
                                Err(err) => {
                                    if !err.status_line.is_empty() {
                                        use std::io::Write;
                                        let _ = g.stream.write_all(err.status_line);
                                        let _ = g.stream.flush();
                                    }
                                    false
                                }
                            }
                        };
                        if !next {
                            break;
                        }
                    }
                    let (lock, cv) = &*sem2;
                    let mut count = lock.lock().unwrap_or_else(|e| e.into_inner());
                    *count = count.saturating_sub(1);
                    cv.notify_one();
                });
            }
        }
        #[cfg(target_arch = "wasm32")]
        "http_servir" => {
            return Err(err_builtin(
                CausaError::NoSoportado {
                    mensaje: "http_servir no disponible en backend wasm32".to_string(),
                },
                linea,
                columna,
            ));
        }
        _ => Err(err_builtin(
            CausaError::VariableNoDefinida(nombre.to_string()),
            linea,
            columna,
        )),
    }
}

fn evaluar_builtin_http_respuesta(
    nombre: &str,
    args: &[Valor],
    linea: usize,
    columna: usize,
) -> Result<Valor, ErrorEjecucion> {
    match nombre {
        #[cfg(not(target_arch = "wasm32"))]
        "http_responder" => {
            if args.len() != 4 {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: nombre.to_string(),
                        esperado: 4,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            let arc = match &args[0] {
                Valor::ConexionHttp(a) => std::sync::Arc::clone(a),
                otro => {
                    return Err(err_builtin(
                        CausaError::AsignacionIncompatible {
                            esperado: "conexion_http".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            let status = match &args[1] {
                Valor::Entero(n) if *n >= 100 && *n <= 599 => *n as u16,
                otro => {
                    return Err(err_builtin(
                        CausaError::AsignacionIncompatible {
                            esperado: "entero (100-599)".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            let mut resp_headers: Vec<(String, String)> = Vec::new();
            match &args[2] {
                Valor::Objeto(m) => {
                    for (k, v) in m {
                        let vs = match v {
                            Valor::Texto(s) => s.clone(),
                            _ => v.to_string(),
                        };
                        resp_headers.push((k.clone(), vs));
                    }
                }
                Valor::Texto(s) => {
                    for l in s.split("\r\n") {
                        let l = l.trim();
                        if l.is_empty() {
                            continue;
                        }
                        if let Some((k, v)) = l.split_once(':') {
                            resp_headers.push((k.trim().to_string(), v.trim().to_string()));
                        }
                    }
                }
                _ => {}
            }
            let body = match &args[3] {
                Valor::Texto(s) => s.clone(),
                otro => {
                    let jv = valor_a_json(otro).map_err(|msg| {
                        err_builtin(
                            CausaError::ErrorJson {
                                detalle: format!("valor no serializable en JSON: {msg}"),
                            },
                            linea,
                            columna,
                        )
                    })?;
                    serde_json::to_string(&jv).map_err(|e| {
                        err_builtin(
                            CausaError::ErrorJson {
                                detalle: format!("no se pudo serializar JSON: {e}"),
                            },
                            linea,
                            columna,
                        )
                    })?
                }
            };
            http_enviar_respuesta_core(&Valor::ConexionHttp(arc), status, resp_headers, body)
                .map_err(|c| err_builtin(c, linea, columna))
        }
        #[cfg(target_arch = "wasm32")]
        "http_responder" => {
            return Err(err_builtin(
                CausaError::NoSoportado {
                    mensaje: "http_responder no disponible en backend wasm32".to_string(),
                },
                linea,
                columna,
            ));
        }
        "http_responder_archivo" => {
            if args.len() != 4 {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: nombre.to_string(),
                        esperado: 4,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            let status = match &args[1] {
                Valor::Entero(n) => *n as u16,
                _ => 200,
            };
            let content_type_in = match &args[2] {
                Valor::Texto(s) => s.clone(),
                _ => String::new(),
            };
            let ruta = match &args[3] {
                Valor::Texto(s) => s.clone(),
                otro => {
                    return Err(err_builtin(
                        CausaError::AsignacionIncompatible {
                            esperado: "texto".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            if ruta.contains("..") || ruta.contains('\0') {
                return Err(err_builtin(
                    CausaError::ErrorDeRed {
                        url: ruta.clone(),
                        detalle: "ruta de archivo no permitida".into(),
                    },
                    linea,
                    columna,
                ));
            }
            let content_type = if content_type_in.is_empty() || content_type_in == "auto" {
                let lower = ruta.to_lowercase();
                if lower.ends_with(".html") || lower.ends_with(".htm") {
                    "text/html; charset=utf-8".to_string()
                } else if lower.ends_with(".css") {
                    "text/css; charset=utf-8".to_string()
                } else if lower.ends_with(".js") {
                    "application/javascript; charset=utf-8".to_string()
                } else if lower.ends_with(".json") {
                    "application/json; charset=utf-8".to_string()
                } else if lower.ends_with(".txt") {
                    "text/plain; charset=utf-8".to_string()
                } else if lower.ends_with(".svg") {
                    "image/svg+xml".to_string()
                } else if lower.ends_with(".png") {
                    "image/png".to_string()
                } else if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
                    "image/jpeg".to_string()
                } else {
                    "application/octet-stream".to_string()
                }
            } else {
                content_type_in
            };
            let bytes = std::fs::read(&ruta).map_err(|e| {
                err_builtin(
                    CausaError::ErrorDeRed {
                        url: ruta.clone(),
                        detalle: format!("no se pudo leer archivo: {e}"),
                    },
                    linea,
                    columna,
                )
            })?;
            let mut conn = match &args[0] {
                Valor::ConexionHttp(arc) => arc.lock().map_err(|_| {
                    err_builtin(
                        CausaError::ErrorDeRed {
                            url: "<conexion_http>".into(),
                            detalle: "mutex envenenado".into(),
                        },
                        linea,
                        columna,
                    )
                })?,
                otro => {
                    return Err(err_builtin(
                        CausaError::AsignacionIncompatible {
                            esperado: "conexion_http".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            let reason = match status {
                200 => "OK",
                201 => "Created",
                204 => "No Content",
                400 => "Bad Request",
                404 => "Not Found",
                500 => "Internal Server Error",
                _ => "OK",
            };
            let mut resp = format!(
                "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\n",
                status,
                reason,
                content_type,
                bytes.len()
            );
            if conn.keep_alive {
                resp.push_str("Connection: keep-alive\r\n");
            } else {
                resp.push_str("Connection: close\r\n");
            }
            resp.push_str("\r\n");
            use std::io::Write;
            conn.stream.write_all(resp.as_bytes()).map_err(|e| {
                err_builtin(
                    CausaError::ErrorDeRed {
                        url: conn.peer.clone(),
                        detalle: e.to_string(),
                    },
                    linea,
                    columna,
                )
            })?;
            conn.stream.write_all(&bytes).map_err(|e| {
                err_builtin(
                    CausaError::ErrorDeRed {
                        url: conn.peer.clone(),
                        detalle: e.to_string(),
                    },
                    linea,
                    columna,
                )
            })?;
            conn.stream.flush().ok();
            conn.respondida = true;
            HTTP_RESPONSES_TOTAL.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            http_metric_inc_status(status, bytes.len() as u64);
            eprintln!(
                "[basilisco-http] response status={} bytes={} peer={} file={}",
                status,
                bytes.len(),
                conn.peer,
                ruta
            );
            Ok(Valor::Nulo)
        }
        "http_responder_chunked" => {
            if args.len() != 4 {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: nombre.to_string(),
                        esperado: 4,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            let status = match &args[1] {
                Valor::Entero(n) => *n as u16,
                _ => 200,
            };
            let content_type = match &args[2] {
                Valor::Texto(s) if !s.is_empty() => s.clone(),
                _ => "text/plain; charset=utf-8".to_string(),
            };
            let body = match &args[3] {
                Valor::Texto(s) => s.clone(),
                otro => format!("{}", otro),
            };
            let mut conn = match &args[0] {
                Valor::ConexionHttp(arc) => arc.lock().map_err(|_| {
                    err_builtin(
                        CausaError::ErrorDeRed {
                            url: "<conexion_http>".into(),
                            detalle: "mutex envenenado".into(),
                        },
                        linea,
                        columna,
                    )
                })?,
                otro => {
                    return Err(err_builtin(
                        CausaError::AsignacionIncompatible {
                            esperado: "conexion_http".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            let reason = match status {
                200 => "OK",
                404 => "Not Found",
                500 => "Internal Server Error",
                _ => "OK",
            };
            let resp = format!(
                "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n",
                status, reason, content_type
            );
            use std::io::Write;
            conn.stream.write_all(resp.as_bytes()).map_err(|e| {
                err_builtin(
                    CausaError::ErrorDeRed {
                        url: conn.peer.clone(),
                        detalle: e.to_string(),
                    },
                    linea,
                    columna,
                )
            })?;
            let bytes = body.as_bytes();
            let chunk = format!("{:X}\r\n", bytes.len());
            conn.stream.write_all(chunk.as_bytes()).ok();
            conn.stream.write_all(bytes).ok();
            conn.stream.write_all(b"\r\n0\r\n\r\n").ok();
            conn.stream.flush().ok();
            conn.respondida = true;
            conn.keep_alive = false;
            HTTP_RESPONSES_TOTAL.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            http_metric_inc_status(status, body.len() as u64);
            eprintln!(
                "[basilisco-http] response status={} bytes={} peer={} chunked=1",
                status,
                body.len(),
                conn.peer
            );
            Ok(Valor::Nulo)
        }
        "http_responder_inicio" => {
            if args.len() < 3 || args.len() > 4 {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: nombre.to_string(),
                        esperado: 3,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            let status = match &args[1] {
                Valor::Entero(n) => *n as u16,
                _ => 200,
            };
            let content_type = match &args[2] {
                Valor::Texto(s) if !s.is_empty() => s.clone(),
                _ => "text/plain; charset=utf-8".to_string(),
            };
            let mut conn = match &args[0] {
                Valor::ConexionHttp(a) => a.lock().map_err(|_| {
                    err_builtin(
                        CausaError::ErrorDeRed {
                            url: "<conexion_http>".into(),
                            detalle: "mutex envenenado".into(),
                        },
                        linea,
                        columna,
                    )
                })?,
                otro => {
                    return Err(err_builtin(
                        CausaError::AsignacionIncompatible {
                            esperado: "conexion_http".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            let reason = match status {
                200 => "OK",
                201 => "Created",
                204 => "No Content",
                400 => "Bad Request",
                404 => "Not Found",
                500 => "Internal Server Error",
                _ => "OK",
            };
            let resp = format!(
                "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n",
                status, reason, content_type
            );
            use std::io::Write;
            conn.stream.write_all(resp.as_bytes()).map_err(|e| {
                err_builtin(
                    CausaError::ErrorDeRed {
                        url: conn.peer.clone(),
                        detalle: e.to_string(),
                    },
                    linea,
                    columna,
                )
            })?;
            conn.stream.flush().ok();
            conn.keep_alive = false;
            Ok(Valor::Nulo)
        }
        "http_enviar_chunk" => {
            if args.len() != 2 {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: nombre.to_string(),
                        esperado: 2,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            let data = match &args[1] {
                Valor::Texto(s) => s.as_bytes().to_vec(),
                otro => format!("{}", otro).into_bytes(),
            };
            let mut conn = match &args[0] {
                Valor::ConexionHttp(a) => a.lock().map_err(|_| {
                    err_builtin(
                        CausaError::ErrorDeRed {
                            url: "<conexion_http>".into(),
                            detalle: "mutex envenenado".into(),
                        },
                        linea,
                        columna,
                    )
                })?,
                otro => {
                    return Err(err_builtin(
                        CausaError::AsignacionIncompatible {
                            esperado: "conexion_http".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            use std::io::Write;
            let head = format!("{:X}\r\n", data.len());
            conn.stream.write_all(head.as_bytes()).map_err(|e| {
                err_builtin(
                    CausaError::ErrorDeRed {
                        url: conn.peer.clone(),
                        detalle: e.to_string(),
                    },
                    linea,
                    columna,
                )
            })?;
            conn.stream.write_all(&data).map_err(|e| {
                err_builtin(
                    CausaError::ErrorDeRed {
                        url: conn.peer.clone(),
                        detalle: e.to_string(),
                    },
                    linea,
                    columna,
                )
            })?;
            conn.stream.write_all(b"\r\n").map_err(|e| {
                err_builtin(
                    CausaError::ErrorDeRed {
                        url: conn.peer.clone(),
                        detalle: e.to_string(),
                    },
                    linea,
                    columna,
                )
            })?;
            conn.stream.flush().ok();
            Ok(Valor::Nulo)
        }
        "http_responder_fin" => {
            if args.len() != 1 {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: nombre.to_string(),
                        esperado: 1,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            let mut conn = match &args[0] {
                Valor::ConexionHttp(a) => a.lock().map_err(|_| {
                    err_builtin(
                        CausaError::ErrorDeRed {
                            url: "<conexion_http>".into(),
                            detalle: "mutex envenenado".into(),
                        },
                        linea,
                        columna,
                    )
                })?,
                otro => {
                    return Err(err_builtin(
                        CausaError::AsignacionIncompatible {
                            esperado: "conexion_http".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            use std::io::Write;
            conn.stream.write_all(b"0\r\n\r\n").map_err(|e| {
                err_builtin(
                    CausaError::ErrorDeRed {
                        url: conn.peer.clone(),
                        detalle: e.to_string(),
                    },
                    linea,
                    columna,
                )
            })?;
            conn.stream.flush().ok();
            conn.respondida = true;
            conn.keep_alive = false;
            HTTP_RESPONSES_TOTAL.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            Ok(Valor::Nulo)
        }
        "http_metricas" => {
            let mut m = std::collections::BTreeMap::new();
            m.insert("estado".to_string(), Valor::Texto("ok".to_string()));
            m.insert(
                "requests_total".to_string(),
                Valor::Entero(
                    HTTP_REQUESTS_TOTAL.load(std::sync::atomic::Ordering::Relaxed) as i64,
                ),
            );
            m.insert(
                "responses_total".to_string(),
                Valor::Entero(
                    HTTP_RESPONSES_TOTAL.load(std::sync::atomic::Ordering::Relaxed) as i64,
                ),
            );
            m.insert(
                "errors_total".to_string(),
                Valor::Entero(HTTP_ERRORS_TOTAL.load(std::sync::atomic::Ordering::Relaxed) as i64),
            );
            m.insert(
                "active_connections".to_string(),
                Valor::Entero(HTTP_ACTIVE_CONNS.load(std::sync::atomic::Ordering::Relaxed) as i64),
            );
            m.insert(
                "status_2xx".to_string(),
                Valor::Entero(HTTP_STATUS_2XX.load(std::sync::atomic::Ordering::Relaxed) as i64),
            );
            m.insert(
                "status_4xx".to_string(),
                Valor::Entero(HTTP_STATUS_4XX.load(std::sync::atomic::Ordering::Relaxed) as i64),
            );
            m.insert(
                "status_5xx".to_string(),
                Valor::Entero(HTTP_STATUS_5XX.load(std::sync::atomic::Ordering::Relaxed) as i64),
            );
            m.insert(
                "bytes_out".to_string(),
                Valor::Entero(HTTP_BYTES_OUT.load(std::sync::atomic::Ordering::Relaxed) as i64),
            );
            Ok(Valor::Objeto(m))
        }
        "kv_guardar" => {
            if args.len() != 2 {
                return Err(err_builtin(CausaError::FirmaInvalida { funcion: nombre.to_string(), esperado: 2, obtenido: args.len() }, linea, columna));
            }
            let clave = match &args[0] { Valor::Texto(s) => s.clone(), otro => return Err(err_builtin(CausaError::AsignacionIncompatible { esperado: "texto".to_string(), obtenido: otro.nombre_tipo().to_string() }, linea, columna)) };
            let valor = match &args[1] { Valor::Texto(s) => s.clone(), otro => return Err(err_builtin(CausaError::AsignacionIncompatible { esperado: "texto".to_string(), obtenido: otro.nombre_tipo().to_string() }, linea, columna)) };
            let mut g = KV_GLOBAL.lock().map_err(|_| err_builtin(CausaError::ErrorDeRed { url: "<kv>".into(), detalle: "mutex envenenado".into() }, linea, columna))?;
            g.insert(clave, valor);
            Ok(Valor::Nulo)
        }
        "kv_leer" => {
            if args.len() != 1 {
                return Err(err_builtin(CausaError::FirmaInvalida { funcion: nombre.to_string(), esperado: 1, obtenido: args.len() }, linea, columna));
            }
            let clave = match &args[0] { Valor::Texto(s) => s.clone(), otro => return Err(err_builtin(CausaError::AsignacionIncompatible { esperado: "texto".to_string(), obtenido: otro.nombre_tipo().to_string() }, linea, columna)) };
            let g = KV_GLOBAL.lock().map_err(|_| err_builtin(CausaError::ErrorDeRed { url: "<kv>".into(), detalle: "mutex envenenado".into() }, linea, columna))?;
            Ok(Valor::Texto(g.get(&clave).cloned().unwrap_or_default()))
        }
        "kv_existe" => {
            if args.len() != 1 {
                return Err(err_builtin(CausaError::FirmaInvalida { funcion: nombre.to_string(), esperado: 1, obtenido: args.len() }, linea, columna));
            }
            let clave = match &args[0] { Valor::Texto(s) => s.clone(), otro => return Err(err_builtin(CausaError::AsignacionIncompatible { esperado: "texto".to_string(), obtenido: otro.nombre_tipo().to_string() }, linea, columna)) };
            let g = KV_GLOBAL.lock().map_err(|_| err_builtin(CausaError::ErrorDeRed { url: "<kv>".into(), detalle: "mutex envenenado".into() }, linea, columna))?;
            Ok(Valor::Logico(g.contains_key(&clave)))
        }
        "kv_borrar" => {
            if args.len() != 1 {
                return Err(err_builtin(CausaError::FirmaInvalida { funcion: nombre.to_string(), esperado: 1, obtenido: args.len() }, linea, columna));
            }
            let clave = match &args[0] { Valor::Texto(s) => s.clone(), otro => return Err(err_builtin(CausaError::AsignacionIncompatible { esperado: "texto".to_string(), obtenido: otro.nombre_tipo().to_string() }, linea, columna)) };
            let mut g = KV_GLOBAL.lock().map_err(|_| err_builtin(CausaError::ErrorDeRed { url: "<kv>".into(), detalle: "mutex envenenado".into() }, linea, columna))?;
            g.remove(&clave);
            Ok(Valor::Nulo)
        }
        "kv_claves" => {
            if !args.is_empty() {
                return Err(err_builtin(CausaError::FirmaInvalida { funcion: nombre.to_string(), esperado: 0, obtenido: args.len() }, linea, columna));
            }
            let g = KV_GLOBAL.lock().map_err(|_| err_builtin(CausaError::ErrorDeRed { url: "<kv>".into(), detalle: "mutex envenenado".into() }, linea, columna))?;
            Ok(Valor::Lista(g.keys().cloned().map(Valor::Texto).collect()))
        }
        "kv_sumar" => {
            if args.len() != 2 {
                return Err(err_builtin(CausaError::FirmaInvalida { funcion: nombre.to_string(), esperado: 2, obtenido: args.len() }, linea, columna));
            }
            let clave = match &args[0] { Valor::Texto(s) => s.clone(), otro => return Err(err_builtin(CausaError::AsignacionIncompatible { esperado: "texto".to_string(), obtenido: otro.nombre_tipo().to_string() }, linea, columna)) };
            let delta = match &args[1] { Valor::Entero(n) => *n, otro => return Err(err_builtin(CausaError::AsignacionIncompatible { esperado: "entero".to_string(), obtenido: otro.nombre_tipo().to_string() }, linea, columna)) };
            let mut g = KV_GLOBAL.lock().map_err(|_| err_builtin(CausaError::ErrorDeRed { url: "<kv>".into(), detalle: "mutex envenenado".into() }, linea, columna))?;
            let actual: i64 = g.get(&clave).and_then(|v| v.parse().ok()).unwrap_or(0);
            let nuevo = actual + delta;
            g.insert(clave, nuevo.to_string());
            Ok(Valor::Entero(nuevo))
        }
        "kv_guardar_si_no_existe" => {
            if args.len() != 2 {
                return Err(err_builtin(CausaError::FirmaInvalida { funcion: nombre.to_string(), esperado: 2, obtenido: args.len() }, linea, columna));
            }
            let clave = match &args[0] { Valor::Texto(s) => s.clone(), otro => return Err(err_builtin(CausaError::AsignacionIncompatible { esperado: "texto".to_string(), obtenido: otro.nombre_tipo().to_string() }, linea, columna)) };
            let valor = match &args[1] { Valor::Texto(s) => s.clone(), otro => return Err(err_builtin(CausaError::AsignacionIncompatible { esperado: "texto".to_string(), obtenido: otro.nombre_tipo().to_string() }, linea, columna)) };
            let mut g = KV_GLOBAL.lock().map_err(|_| err_builtin(CausaError::ErrorDeRed { url: "<kv>".into(), detalle: "mutex envenenado".into() }, linea, columna))?;
            if g.contains_key(&clave) {
                Ok(Valor::Logico(false))
            } else {
                g.insert(clave, valor);
                Ok(Valor::Logico(true))
            }
        }
        "kv_lista_agregar" => {
            if args.len() != 2 {
                return Err(err_builtin(CausaError::FirmaInvalida { funcion: nombre.to_string(), esperado: 2, obtenido: args.len() }, linea, columna));
            }
            let clave = match &args[0] { Valor::Texto(s) => s.clone(), otro => return Err(err_builtin(CausaError::AsignacionIncompatible { esperado: "texto".to_string(), obtenido: otro.nombre_tipo().to_string() }, linea, columna)) };
            let item = match &args[1] { Valor::Texto(s) => s.clone(), otro => return Err(err_builtin(CausaError::AsignacionIncompatible { esperado: "texto".to_string(), obtenido: otro.nombre_tipo().to_string() }, linea, columna)) };
            let mut g = KV_GLOBAL.lock().map_err(|_| err_builtin(CausaError::ErrorDeRed { url: "<kv>".into(), detalle: "mutex envenenado".into() }, linea, columna))?;
            let actual = g.get(&clave).cloned().unwrap_or_else(|| "[]".to_string());
            let mut arr: Vec<serde_json::Value> = serde_json::from_str(&actual).unwrap_or_else(|_| vec![]);
            let val: serde_json::Value = serde_json::from_str(&item).unwrap_or(serde_json::Value::String(item));
            arr.push(val);
            let nuevo = serde_json::to_string(&arr).unwrap_or_else(|_| "[]".to_string());
            g.insert(clave, nuevo.clone());
            Ok(Valor::Texto(nuevo))
        }
        "kv_lista_leer" => {
            if args.len() != 1 {
                return Err(err_builtin(CausaError::FirmaInvalida { funcion: nombre.to_string(), esperado: 1, obtenido: args.len() }, linea, columna));
            }
            let clave = match &args[0] { Valor::Texto(s) => s.clone(), otro => return Err(err_builtin(CausaError::AsignacionIncompatible { esperado: "texto".to_string(), obtenido: otro.nombre_tipo().to_string() }, linea, columna)) };
            let g = KV_GLOBAL.lock().map_err(|_| err_builtin(CausaError::ErrorDeRed { url: "<kv>".into(), detalle: "mutex envenenado".into() }, linea, columna))?;
            Ok(Valor::Texto(g.get(&clave).cloned().unwrap_or_else(|| "[]".to_string())))
        }
        "jwt_firmar_hs256" => {
            if args.len() != 2 {
                return Err(err_builtin(CausaError::FirmaInvalida { funcion: nombre.to_string(), esperado: 2, obtenido: args.len() }, linea, columna));
            }
            let claims_json = match &args[0] { Valor::Texto(s) => s.clone(), otro => return Err(err_builtin(CausaError::AsignacionIncompatible { esperado: "texto".to_string(), obtenido: otro.nombre_tipo().to_string() }, linea, columna)) };
            let secreto = match &args[1] { Valor::Texto(s) => s.clone(), otro => return Err(err_builtin(CausaError::AsignacionIncompatible { esperado: "texto".to_string(), obtenido: otro.nombre_tipo().to_string() }, linea, columna)) };
            let claims: serde_json::Value = serde_json::from_str(&claims_json).map_err(|e| err_builtin(CausaError::ErrorDeRed { url: "<jwt>".into(), detalle: e.to_string() }, linea, columna))?;
            let header = jsonwebtoken::Header::new(jsonwebtoken::Algorithm::HS256);
            let key = jsonwebtoken::EncodingKey::from_secret(secreto.as_bytes());
            let token = jsonwebtoken::encode(&header, &claims, &key).map_err(|e| err_builtin(CausaError::ErrorDeRed { url: "<jwt>".into(), detalle: e.to_string() }, linea, columna))?;
            Ok(Valor::Texto(token))
        }
        "jwt_verificar_hs256" => {
            if args.len() != 2 {
                return Err(err_builtin(CausaError::FirmaInvalida { funcion: nombre.to_string(), esperado: 2, obtenido: args.len() }, linea, columna));
            }
            let token = match &args[0] { Valor::Texto(s) => s.clone(), otro => return Err(err_builtin(CausaError::AsignacionIncompatible { esperado: "texto".to_string(), obtenido: otro.nombre_tipo().to_string() }, linea, columna)) };
            let secreto = match &args[1] { Valor::Texto(s) => s.clone(), otro => return Err(err_builtin(CausaError::AsignacionIncompatible { esperado: "texto".to_string(), obtenido: otro.nombre_tipo().to_string() }, linea, columna)) };
            let key = jsonwebtoken::DecodingKey::from_secret(secreto.as_bytes());
            let mut validation = jsonwebtoken::Validation::new(jsonwebtoken::Algorithm::HS256);
            validation.validate_exp = false;
            validation.required_spec_claims.clear();
            match jsonwebtoken::decode::<serde_json::Value>(&token, &key, &validation) {
                Ok(data) => Ok(Valor::Texto(serde_json::to_string(&data.claims).unwrap_or_default())),
                Err(_) => Ok(Valor::Texto(String::new())),
            }
        }
        "db_ejecutar" => {
            if args.len() != 2 {
                return Err(err_builtin(CausaError::FirmaInvalida { funcion: nombre.to_string(), esperado: 2, obtenido: args.len() }, linea, columna));
            }
            let ruta = match &args[0] { Valor::Texto(s) => s.clone(), otro => return Err(err_builtin(CausaError::AsignacionIncompatible { esperado: "texto".to_string(), obtenido: otro.nombre_tipo().to_string() }, linea, columna)) };
            let sql = match &args[1] { Valor::Texto(s) => s.clone(), otro => return Err(err_builtin(CausaError::AsignacionIncompatible { esperado: "texto".to_string(), obtenido: otro.nombre_tipo().to_string() }, linea, columna)) };
            let conn = rusqlite::Connection::open(&ruta).map_err(|e| err_builtin(CausaError::ErrorDeRed { url: ruta.clone(), detalle: e.to_string() }, linea, columna))?;
            let n = conn.execute(&sql, []).map_err(|e| err_builtin(CausaError::ErrorDeRed { url: ruta.clone(), detalle: e.to_string() }, linea, columna))?;
            Ok(Valor::Entero(n as i64))
        }
        "db_consultar" => {
            if args.len() != 2 {
                return Err(err_builtin(CausaError::FirmaInvalida { funcion: nombre.to_string(), esperado: 2, obtenido: args.len() }, linea, columna));
            }
            let ruta = match &args[0] { Valor::Texto(s) => s.clone(), otro => return Err(err_builtin(CausaError::AsignacionIncompatible { esperado: "texto".to_string(), obtenido: otro.nombre_tipo().to_string() }, linea, columna)) };
            let sql = match &args[1] { Valor::Texto(s) => s.clone(), otro => return Err(err_builtin(CausaError::AsignacionIncompatible { esperado: "texto".to_string(), obtenido: otro.nombre_tipo().to_string() }, linea, columna)) };
            let conn = rusqlite::Connection::open(&ruta).map_err(|e| err_builtin(CausaError::ErrorDeRed { url: ruta.clone(), detalle: e.to_string() }, linea, columna))?;
            let mut stmt = conn.prepare(&sql).map_err(|e| err_builtin(CausaError::ErrorDeRed { url: ruta.clone(), detalle: e.to_string() }, linea, columna))?;
            let col_count = stmt.column_count();
            let cols: Vec<String> = (0..col_count).map(|i| stmt.column_name(i).unwrap_or("").to_string()).collect();
            let mut rows = stmt.query([]).map_err(|e| err_builtin(CausaError::ErrorDeRed { url: ruta.clone(), detalle: e.to_string() }, linea, columna))?;
            let mut out: Vec<serde_json::Value> = Vec::new();
            while let Some(row) = rows.next().map_err(|e| err_builtin(CausaError::ErrorDeRed { url: ruta.clone(), detalle: e.to_string() }, linea, columna))? {
                let mut obj = serde_json::Map::new();
                for (i, c) in cols.iter().enumerate() {
                    let v: rusqlite::types::Value = row.get(i).map_err(|e| err_builtin(CausaError::ErrorDeRed { url: ruta.clone(), detalle: e.to_string() }, linea, columna))?;
                    let j = match v {
                        rusqlite::types::Value::Null => serde_json::Value::Null,
                        rusqlite::types::Value::Integer(n) => serde_json::Value::Number(n.into()),
                        rusqlite::types::Value::Real(f) => serde_json::Number::from_f64(f).map(serde_json::Value::Number).unwrap_or(serde_json::Value::Null),
                        rusqlite::types::Value::Text(t) => serde_json::Value::String(t),
                        rusqlite::types::Value::Blob(b) => serde_json::Value::String(format!("<blob:{}>", b.len())),
                    };
                    obj.insert(c.clone(), j);
                }
                out.push(serde_json::Value::Object(obj));
            }
            Ok(Valor::Texto(serde_json::to_string(&out).unwrap_or_else(|_| "[]".to_string())))
        }
        _ => Err(err_builtin(
            CausaError::VariableNoDefinida(nombre.to_string()),
            linea,
            columna,
        )),
    }
}

#[allow(unused_variables)]
fn evaluar_builtin_http_servidor(
    nombre: &str,
    args: &[Valor],
    linea: usize,
    columna: usize,
) -> Result<Valor, ErrorEjecucion> {
    match nombre {
        #[cfg(not(target_arch = "wasm32"))]
        "http_escuchar" => {
            if args.len() != 2 {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: nombre.to_string(),
                        esperado: 2,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            let host = match &args[0] {
                Valor::Texto(s) => s.clone(),
                otro => {
                    return Err(err_builtin(
                        CausaError::AsignacionIncompatible {
                            esperado: "texto".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            let puerto = match &args[1] {
                Valor::Entero(n) if *n >= 0 && *n <= 65535 => *n as u16,
                otro => {
                    return Err(err_builtin(
                        CausaError::AsignacionIncompatible {
                            esperado: "entero (0-65535)".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            let addr = format!("{}:{}", host, puerto);
            let listener = std::net::TcpListener::bind(&addr).map_err(|e| {
                err_builtin(
                    CausaError::ErrorDeRed {
                        url: addr.clone(),
                        detalle: e.to_string(),
                    },
                    linea,
                    columna,
                )
            })?;
            listener.set_nonblocking(false).ok();
            Ok(Valor::ServidorHttp(std::sync::Arc::new(
                std::sync::Mutex::new(crate::valor::ServidorHttpInterno {
                    listener,
                    addr,
                    tls: None,
                }),
            )))
        }
        #[cfg(target_arch = "wasm32")]
        "http_escuchar" => {
            return Err(err_builtin(
                CausaError::NoSoportado {
                    mensaje: "http_escuchar no disponible en backend wasm32".to_string(),
                },
                linea,
                columna,
            ));
        }
        #[cfg(not(target_arch = "wasm32"))]
        "http_cerrar_servidor" => {
            if args.len() != 1 {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: nombre.to_string(),
                        esperado: 1,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            match &args[0] {
                Valor::ServidorHttp(_) => Ok(Valor::Nulo), // drop on release; explicit no-op MVP
                otro => Err(err_builtin(
                    CausaError::AsignacionIncompatible {
                        esperado: "servidor_http".to_string(),
                        obtenido: otro.nombre_tipo().to_string(),
                    },
                    linea,
                    columna,
                )),
            }
        }
        #[cfg(target_arch = "wasm32")]
        "http_cerrar_servidor" => {
            return Err(err_builtin(
                CausaError::NoSoportado {
                    mensaje: "http_cerrar_servidor no disponible en backend wasm32".to_string(),
                },
                linea,
                columna,
            ));
        }
        #[cfg(not(target_arch = "wasm32"))]
        "https_escuchar" => {
            if args.len() < 4 || args.len() > 5 {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: nombre.to_string(),
                        esperado: 4,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            let host = match &args[0] {
                Valor::Texto(s) => s.clone(),
                otro => {
                    return Err(err_builtin(
                        CausaError::AsignacionIncompatible {
                            esperado: "texto".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            let puerto = match &args[1] {
                Valor::Entero(n) if *n >= 0 && *n <= 65535 => *n as u16,
                otro => {
                    return Err(err_builtin(
                        CausaError::AsignacionIncompatible {
                            esperado: "entero (0-65535)".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            let cert_path = match &args[2] {
                Valor::Texto(s) => s.clone(),
                otro => {
                    return Err(err_builtin(
                        CausaError::AsignacionIncompatible {
                            esperado: "texto".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            let key_path = match &args[3] {
                Valor::Texto(s) => s.clone(),
                otro => {
                    return Err(err_builtin(
                        CausaError::AsignacionIncompatible {
                            esperado: "texto".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            let tls_cfg =
                cargar_tls_server_config(&cert_path, &key_path, None).map_err(|detalle| {
                    err_builtin(
                        CausaError::ErrorDeRed {
                            url: cert_path.clone(),
                            detalle,
                        },
                        linea,
                        columna,
                    )
                })?;
            let addr = format!("{}:{}", host, puerto);
            let listener = std::net::TcpListener::bind(&addr).map_err(|e| {
                err_builtin(
                    CausaError::ErrorDeRed {
                        url: addr.clone(),
                        detalle: e.to_string(),
                    },
                    linea,
                    columna,
                )
            })?;
            listener.set_nonblocking(false).ok();
            Ok(Valor::ServidorHttp(std::sync::Arc::new(
                std::sync::Mutex::new(crate::valor::ServidorHttpInterno {
                    listener,
                    addr,
                    tls: Some(tls_cfg),
                }),
            )))
        }
        #[cfg(target_arch = "wasm32")]
        "https_escuchar" => {
            return Err(err_builtin(
                CausaError::NoSoportado {
                    mensaje: "https_escuchar no disponible en backend wasm32".to_string(),
                },
                linea,
                columna,
            ));
        }
        #[cfg(not(target_arch = "wasm32"))]
        "http_aceptar" => {
            if args.len() < 2 || args.len() > 3 {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: nombre.to_string(),
                        esperado: 2,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            let (listener, addr, tls_cfg) = match &args[0] {
                Valor::ServidorHttp(arc) => {
                    let g = arc.lock().map_err(|_| {
                        err_builtin(
                            CausaError::ErrorDeRed {
                                url: "<servidor_http>".into(),
                                detalle: "mutex envenenado".into(),
                            },
                            linea,
                            columna,
                        )
                    })?;
                    (
                        g.listener.try_clone().map_err(|e| {
                            err_builtin(
                                CausaError::ErrorDeRed {
                                    url: g.addr.clone(),
                                    detalle: e.to_string(),
                                },
                                linea,
                                columna,
                            )
                        })?,
                        g.addr.clone(),
                        g.tls.clone(),
                    )
                }
                otro => {
                    return Err(err_builtin(
                        CausaError::AsignacionIncompatible {
                            esperado: "servidor_http".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            let mut timeout_ms: u64 = 30000;
            let mut max_body_bytes: usize = 1024 * 1024;
            let mut read_timeout_ms: u64 = 5000;
            let mut max_header_bytes: usize = 16 * 1024;
            let mut max_headers: usize = 100;
            match &args[1] {
                Valor::Entero(n) if *n >= 0 => timeout_ms = *n as u64,
                Valor::Objeto(m) => {
                    if let Some(Valor::Entero(n)) = m.get("timeout_ms")
                        && *n >= 0
                    {
                        timeout_ms = *n as u64;
                    }
                    if let Some(Valor::Entero(n)) = m.get("max_body_bytes")
                        && *n > 0
                    {
                        max_body_bytes = *n as usize;
                    }
                    if let Some(Valor::Entero(n)) = m.get("read_timeout_ms")
                        && *n > 0
                    {
                        read_timeout_ms = *n as u64;
                    }
                    if let Some(Valor::Entero(n)) = m.get("max_header_bytes")
                        && *n > 0
                    {
                        max_header_bytes = *n as usize;
                    }
                    if let Some(Valor::Entero(n)) = m.get("max_headers")
                        && *n > 0
                    {
                        max_headers = *n as usize;
                    }
                }
                otro => {
                    return Err(err_builtin(
                        CausaError::AsignacionIncompatible {
                            esperado: "entero o mapa".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            }
            if args.len() == 3 {
                match &args[2] {
                    Valor::Entero(n) if *n > 0 => max_body_bytes = *n as usize,
                    otro => {
                        return Err(err_builtin(
                            CausaError::AsignacionIncompatible {
                                esperado: "entero (> 0)".to_string(),
                                obtenido: otro.nombre_tipo().to_string(),
                            },
                            linea,
                            columna,
                        ));
                    }
                }
            }
            listener.set_nonblocking(true).ok();
            let inicio = std::time::Instant::now();
            let (stream, peer, req, keep_alive, buf_extra) = loop {
                if inicio.elapsed().as_millis() as u64 >= timeout_ms {
                    return Err(err_builtin(
                        CausaError::ErrorDeRed {
                            url: addr.clone(),
                            detalle: "timeout esperando conexión".into(),
                        },
                        linea,
                        columna,
                    ));
                }
                let (tcp_s, p) = match listener.accept() {
                    Ok((s, p)) => (s, p.to_string()),
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(std::time::Duration::from_millis(10));
                        continue;
                    }
                    Err(e) => {
                        return Err(err_builtin(
                            CausaError::ErrorDeRed {
                                url: addr.clone(),
                                detalle: e.to_string(),
                            },
                            linea,
                            columna,
                        ));
                    }
                };
                let mut s = if let Some(cfg) = &tls_cfg {
                    let _ = tcp_s.set_read_timeout(Some(std::time::Duration::from_millis(
                        read_timeout_ms.min(5000),
                    )));
                    let _ = tcp_s.set_write_timeout(Some(std::time::Duration::from_millis(
                        read_timeout_ms.min(5000),
                    )));
                    let conn_tls = match rustls::ServerConnection::new(std::sync::Arc::clone(cfg)) {
                        Ok(c) => c,
                        Err(_) => continue,
                    };
                    let mut tls = rustls::StreamOwned::new(conn_tls, tcp_s);
                    if tls.conn.complete_io(&mut tls.sock).is_err() {
                        continue;
                    }
                    crate::valor::HttpStream::Tls(Box::new(tls))
                } else {
                    crate::valor::HttpStream::Tcp(tcp_s)
                };
                match builtin_http_leer_request_cfg(
                    &mut s,
                    &p,
                    read_timeout_ms,
                    max_body_bytes,
                    max_header_bytes,
                    max_headers,
                    Vec::new(),
                ) {
                    Ok((req, keep_alive, buf_extra)) => {
                        break (s, p, req, keep_alive, buf_extra);
                    }
                    Err(err) => {
                        use std::io::Write;
                        let _ = s.write_all(err.status_line);
                        let _ = s.flush();
                        continue;
                    }
                }
            };
            Ok(Valor::ConexionHttp(std::sync::Arc::new(
                std::sync::Mutex::new(crate::valor::ConexionHttpInterno {
                    stream,
                    peer,
                    req: Some(req),
                    respondida: false,
                    keep_alive,
                    buf_extra,
                }),
            )))
        }
        #[cfg(target_arch = "wasm32")]
        "http_aceptar" => {
            return Err(err_builtin(
                CausaError::NoSoportado {
                    mensaje: "http_aceptar no disponible en backend wasm32".to_string(),
                },
                linea,
                columna,
            ));
        }
        _ => Err(err_builtin(
            CausaError::VariableNoDefinida(nombre.to_string()),
            linea,
            columna,
        )),
    }
}
fn evaluar_builtin_http(
    nombre: &str,
    args: &[Valor],
    linea: usize,
    columna: usize,
    entorno: &mut Entorno,
) -> Result<Valor, ErrorEjecucion> {
    match nombre {
        "http_get" => {
            if args.len() != 1 {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: nombre.to_string(),
                        esperado: 1,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            let url = match &args[0] {
                Valor::Texto(s) => s.clone(),
                otro => {
                    return Err(err_builtin(
                        CausaError::AsignacionIncompatible {
                            esperado: "texto".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            crate::http::http_get(&url).map_err(|detalle| {
                err_builtin(
                    CausaError::ErrorDeRed {
                        url: url.clone(),
                        detalle,
                    },
                    linea,
                    columna,
                )
            })
        }
        "http_post" => {
            if args.len() != 2 {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: nombre.to_string(),
                        esperado: 2,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            let url = match &args[0] {
                Valor::Texto(s) => s.clone(),
                otro => {
                    return Err(err_builtin(
                        CausaError::AsignacionIncompatible {
                            esperado: "texto".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            let cuerpo = match &args[1] {
                Valor::Texto(s) => s.clone(),
                otro => {
                    return Err(err_builtin(
                        CausaError::AsignacionIncompatible {
                            esperado: "texto".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            crate::http::http_post(&url, &cuerpo).map_err(|detalle| {
                err_builtin(
                    CausaError::ErrorDeRed {
                        url: url.clone(),
                        detalle,
                    },
                    linea,
                    columna,
                )
            })
        }
        _ if matches!(
            nombre,
            "http_escuchar" | "http_cerrar_servidor" | "https_escuchar" | "http_aceptar"
        ) =>
        {
            evaluar_builtin_http_servidor(nombre, args, linea, columna)
        }
        _ if matches!(
            nombre,
            "http_responder"
                | "http_responder_archivo"
                | "http_responder_chunked"
                | "http_responder_inicio"
                | "http_enviar_chunk"
                | "http_responder_fin"
                | "http_metricas"
        ) =>
        {
            evaluar_builtin_http_respuesta(nombre, args, linea, columna)
        }

        #[cfg(not(target_arch = "wasm32"))]
        "http_siguiente" => {
            if args.is_empty() || args.len() > 3 {
                return Err(err_builtin(
                    CausaError::FirmaInvalida {
                        funcion: nombre.to_string(),
                        esperado: 1,
                        obtenido: args.len(),
                    },
                    linea,
                    columna,
                ));
            }
            let mut timeout_ms: u64 = 5000;
            let mut max_body_bytes: usize = 1024 * 1024;
            let mut max_header_bytes: usize = 16 * 1024;
            let mut max_headers: usize = 100;
            if args.len() >= 2 {
                match &args[1] {
                    Valor::Entero(n) if *n >= 0 => timeout_ms = *n as u64,
                    Valor::Objeto(m) => {
                        if let Some(Valor::Entero(n)) = m.get("timeout_ms")
                            && *n >= 0
                        {
                            timeout_ms = *n as u64;
                        }
                        if let Some(Valor::Entero(n)) = m.get("max_body_bytes")
                            && *n > 0
                        {
                            max_body_bytes = *n as usize;
                        }
                        if let Some(Valor::Entero(n)) = m.get("max_header_bytes")
                            && *n > 0
                        {
                            max_header_bytes = *n as usize;
                        }
                        if let Some(Valor::Entero(n)) = m.get("max_headers")
                            && *n > 0
                        {
                            max_headers = *n as usize;
                        }
                    }
                    otro => {
                        return Err(err_builtin(
                            CausaError::AsignacionIncompatible {
                                esperado: "entero o mapa".to_string(),
                                obtenido: otro.nombre_tipo().to_string(),
                            },
                            linea,
                            columna,
                        ));
                    }
                }
            }
            if args.len() == 3 {
                match &args[2] {
                    Valor::Entero(n) if *n > 0 => max_body_bytes = *n as usize,
                    otro => {
                        return Err(err_builtin(
                            CausaError::AsignacionIncompatible {
                                esperado: "entero".to_string(),
                                obtenido: otro.nombre_tipo().to_string(),
                            },
                            linea,
                            columna,
                        ));
                    }
                }
            }
            let mut conn = match &args[0] {
                Valor::ConexionHttp(arc) => arc.lock().map_err(|_| {
                    err_builtin(
                        CausaError::ErrorDeRed {
                            url: "<conexion_http>".into(),
                            detalle: "mutex envenenado".into(),
                        },
                        linea,
                        columna,
                    )
                })?,
                otro => {
                    return Err(err_builtin(
                        CausaError::AsignacionIncompatible {
                            esperado: "conexion_http".to_string(),
                            obtenido: otro.nombre_tipo().to_string(),
                        },
                        linea,
                        columna,
                    ));
                }
            };
            if !conn.respondida {
                return Err(err_builtin(
                    CausaError::ErrorDeRed {
                        url: conn.peer.clone(),
                        detalle: "debes responder la request actual antes de leer la siguiente"
                            .into(),
                    },
                    linea,
                    columna,
                ));
            }
            if !conn.keep_alive {
                return Ok(Valor::Logico(false));
            }
            let peer = conn.peer.clone();
            let extra = std::mem::take(&mut conn.buf_extra);
            let read_res = builtin_http_leer_request_cfg(
                &mut conn.stream,
                &peer,
                timeout_ms,
                max_body_bytes,
                max_header_bytes,
                max_headers,
                extra,
            );
            match read_res {
                Ok((req, keep_alive, next_extra)) => {
                    conn.req = Some(req);
                    conn.respondida = false;
                    conn.keep_alive = keep_alive;
                    conn.buf_extra = next_extra;
                    Ok(Valor::Logico(true))
                }
                Err(err) => {
                    if err.status_line.is_empty() {
                        // EOF limpio: no hay más requests
                        conn.keep_alive = false;
                        return Ok(Valor::Logico(false));
                    }
                    use std::io::Write;
                    let _ = conn.stream.write_all(err.status_line);
                    let _ = conn.stream.flush();
                    conn.keep_alive = false;
                    Ok(Valor::Logico(false))
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        "http_siguiente" => {
            return Err(err_builtin(
                CausaError::NoSoportado {
                    mensaje: "http_siguiente no disponible en backend wasm32".to_string(),
                },
                linea,
                columna,
            ));
        }
        _ if matches!(
            nombre,
            "http_req_metodo"
                | "http_req_ruta"
                | "http_req_cuerpo"
                | "http_req_header"
                | "http_req_query"
                | "http_req_path"
        ) =>
        {
            evaluar_builtin_http_req(nombre, args, linea, columna)
        }
        _ if nombre == "http_servir" => {
            evaluar_builtin_http_servir(nombre, args, linea, columna, entorno)
        }
        _ if nombre.starts_with("web_") => evaluar_builtin_web(nombre, args, linea, columna),
        _ => Err(err_builtin(
            CausaError::VariableNoDefinida(nombre.to_string()),
            linea,
            columna,
        )),
    }
}
fn evaluar_builtin(
    nombre: &str,
    args: &[Valor],
    linea: usize,
    columna: usize,
    entorno: &mut Entorno,
) -> Result<Valor, ErrorEjecucion> {
    match nombre {
        _ if matches!(
            nombre,
            "leer" | "leer_entero" | "leer_decimal" | "leer_real"
        ) =>
        {
            evaluar_builtin_entrada(nombre, args, linea, columna)
        }
        _ if matches!(
            nombre,
            "longitud"
                | "empieza_con"
                | "termina_con"
                | "es_vacio"
                | "mayusculas"
                | "minusculas"
                | "recortar"
                | "repetir"
                | "reemplazar"
                | "subcadena"
                | "dividir"
                | "unir"
                | "a_entero"
                | "a_decimal"
                | "a_real"
                | "texto"
        ) =>
        {
            evaluar_builtin_texto(nombre, args, linea, columna)
        }
        _ if matches!(
            nombre,
            "abrir"
                | "leer_linea"
                | "leer_todo"
                | "escribir"
                | "escribir_linea"
                | "cerrar"
                | "fin_de_archivo"
        ) =>
        {
            evaluar_builtin_archivos(nombre, args, linea, columna, entorno)
        }
        _ if matches!(nombre, "ahora" | "fecha_actual" | "formatear_fecha") => {
            evaluar_builtin_tiempo(nombre, args, linea, columna)
        }
        _ if nombre.starts_with("http_") || nombre == "https_escuchar" => {
            evaluar_builtin_http(nombre, args, linea, columna, entorno)
        }
        _ if matches!(
            nombre,
            "abs" | "max" | "min" | "raiz" | "potencia" | "piso" | "techo" | "redondear"
        ) =>
        {
            evaluar_builtin_matematicas(nombre, args, linea, columna)
        }
        _ if matches!(nombre, "posicion" | "agregar" | "eliminar") => {
            evaluar_builtin_colecciones_mut(nombre, args, linea, columna)
        }
        _ if matches!(nombre, "contiene" | "invertir" | "ordenar") => {
            evaluar_builtin_colecciones_util(nombre, args, linea, columna)
        }
        _ if matches!(
            nombre,
            "existe_archivo" | "leer_archivo" | "escribir_archivo"
        ) =>
        {
            evaluar_builtin_fs(nombre, args, linea, columna, entorno)
        }
        _ if matches!(nombre, "map" | "filtrar" | "reducir") => {
            evaluar_builtin_colecciones(nombre, args, linea, columna, entorno)
        }
        _ if matches!(
            nombre,
            "iniciar_tarea"
                | "esperar_tarea"
                | "cancelar_tarea"
                | "esperar_todas_tareas"
                | "crear_canal"
                | "enviar"
                | "recibir"
                | "cerrar_canal"
        ) =>
        {
            evaluar_builtin_concurrencia(nombre, args, linea, columna, entorno)
        }
        _ if matches!(nombre, "cargar_ffi" | "descargar_ffi" | "llamar_ffi") => {
            evaluar_builtin_ffi(nombre, args, linea, columna)
        }
        _ if nombre.starts_with("json_") => evaluar_builtin_json(nombre, args, linea, columna),
        _ => Err(err_builtin(
            CausaError::VariableNoDefinida(nombre.to_string()),
            linea,
            columna,
        )),
    }
}

// ------------------------------------------------------------------ JSON helpers

/// Convierte un `serde_json::Value` en un `Valor` de BASILISCO.
pub(crate) fn json_a_valor(v: serde_json::Value) -> Valor {
    match v {
        serde_json::Value::Null => Valor::Nulo,
        serde_json::Value::Bool(b) => Valor::Logico(b),
        serde_json::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Valor::Entero(i)
            } else if let Some(f) = n.as_f64() {
                Valor::Real(f)
            } else {
                // número fuera de rango de f64 (extremadamente raro)
                Valor::Real(f64::INFINITY)
            }
        }
        serde_json::Value::String(s) => Valor::Texto(s),
        serde_json::Value::Array(arr) => Valor::Lista(arr.into_iter().map(json_a_valor).collect()),
        serde_json::Value::Object(obj) => {
            let mapa = obj.into_iter().map(|(k, v)| (k, json_a_valor(v))).collect();
            Valor::Objeto(mapa)
        }
    }
}

/// Convierte un `Valor` de BASILISCO en un `serde_json::Value`.
/// Retorna `Err(String)` con el nombre del tipo si no es serializable.
pub(crate) fn valor_a_json(v: &Valor) -> Result<serde_json::Value, String> {
    match v {
        Valor::Nulo => Ok(serde_json::Value::Null),
        Valor::Logico(b) => Ok(serde_json::Value::Bool(*b)),
        Valor::Entero(n) => Ok(serde_json::Value::Number((*n).into())),
        Valor::Real(f) => {
            if f.is_nan() {
                return Err("real NaN no es representable en JSON".to_string());
            }
            if f.is_infinite() {
                return Err("real infinito no es representable en JSON".to_string());
            }
            serde_json::Number::from_f64(*f)
                .map(serde_json::Value::Number)
                .ok_or_else(|| format!("real {f} no es representable como número JSON"))
        }
        Valor::Decimal(m) => {
            // Convertir decimal a f64 para JSON
            let f = *m as f64 / crate::valor::FACTOR_ESCALA as f64;
            serde_json::Number::from_f64(f)
                .map(serde_json::Value::Number)
                .ok_or_else(|| "decimal no representable como número JSON".to_string())
        }
        Valor::Texto(s) => Ok(serde_json::Value::String(s.clone())),
        Valor::Lista(elems) | Valor::Arreglo(elems) => {
            let arr: Result<Vec<_>, _> = elems.iter().map(valor_a_json).collect();
            Ok(serde_json::Value::Array(arr?))
        }
        Valor::Objeto(mapa) => {
            let mut obj = serde_json::Map::new();
            for (k, v) in mapa {
                obj.insert(k.clone(), valor_a_json(v)?);
            }
            Ok(serde_json::Value::Object(obj))
        }
        otro => Err(format!(
            "el tipo '{}' no es serializable en JSON",
            otro.nombre_tipo()
        )),
    }
}
fn resolver_modulo(ruta: &str, base_proyecto: Option<&Path>) -> PathBuf {
    let base = PathBuf::from(ruta);
    if base.is_file() {
        return base;
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Some(bp) = base_proyecto {
            if let Some(resuelto) = crate::paquetes::resolver_desde_bloqueo_en(ruta, bp) {
                return resuelto;
            }
        } else if let Some(resuelto) = crate::paquetes::resolver_desde_bloqueo(ruta) {
            return resuelto;
        }
    }
    let prefijos: Vec<PathBuf> = if let Some(bp) = base_proyecto {
        vec![bp.to_path_buf()]
    } else {
        vec![PathBuf::from(".")]
    };
    let mut candidatos: Vec<PathBuf> = Vec::new();
    for p in &prefijos {
        candidatos.push(p.join(format!("{}.bsk", ruta)));
        candidatos.push(p.join(ruta).join("lib.bsk"));
        candidatos.push(p.join(ruta).join("src").join("lib.bsk"));
        candidatos.push(p.join("paquetes").join(ruta).join("lib.bsk"));
        candidatos.push(p.join("vendor").join(ruta).join("lib.bsk"));
    }
    for c in candidatos {
        if c.is_file() {
            return c;
        }
    }
    base
}

fn valores_iguales(a: &Valor, b: &Valor) -> bool {
    match (a, b) {
        (Valor::Entero(x), Valor::Entero(y)) => x == y,
        (Valor::Decimal(x), Valor::Decimal(y)) => x == y,
        (Valor::Real(x), Valor::Real(y)) => x == y,
        (Valor::Logico(x), Valor::Logico(y)) => x == y,
        (Valor::Texto(x), Valor::Texto(y)) => x == y,
        (Valor::Nulo, Valor::Nulo) => true,
        (Valor::Arreglo(x), Valor::Arreglo(y)) | (Valor::Lista(x), Valor::Lista(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(a, b)| valores_iguales(a, b))
        }
        _ => false,
    }
}

fn ordenar_valores(valores: &mut [Valor]) -> bool {
    if valores.is_empty() {
        return true;
    }
    let primero = &valores[0];
    for v in &valores[1..] {
        match (primero, v) {
            (Valor::Entero(_), Valor::Entero(_)) => {}
            (Valor::Decimal(_), Valor::Decimal(_)) => {}
            (Valor::Real(_), Valor::Real(_)) => {}
            (Valor::Texto(_), Valor::Texto(_)) => {}
            _ => return false,
        }
    }
    valores.sort_by(|a, b| match (a, b) {
        (Valor::Entero(x), Valor::Entero(y)) => x.cmp(y),
        (Valor::Decimal(x), Valor::Decimal(y)) => x.cmp(y),
        (Valor::Real(x), Valor::Real(y)) => x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal),
        (Valor::Texto(x), Valor::Texto(y)) => x.cmp(y),
        _ => std::cmp::Ordering::Equal,
    });
    true
}

fn validar_ruta_archivo(
    ruta: &str,
    entorno: &Entorno,
    linea: usize,
    columna: usize,
) -> Result<std::path::PathBuf, ErrorEjecucion> {
    let root = match &entorno.cargador {
        Some(c) => c
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .root()
            .to_path_buf(),
        None => std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from(".")),
    };
    let root = std::fs::canonicalize(&root).unwrap_or(root);
    let path = std::path::Path::new(ruta);
    let canonical = if path.exists() {
        std::fs::canonicalize(path).map_err(|e| {
            err_builtin(
                CausaError::ErrorDeArchivo {
                    ruta: ruta.to_string(),
                    detalle: e.to_string(),
                },
                linea,
                columna,
            )
        })?
    } else {
        let parent = path.parent().unwrap_or(std::path::Path::new("."));
        let canon_parent = std::fs::canonicalize(parent).map_err(|e| {
            err_builtin(
                CausaError::ErrorDeArchivo {
                    ruta: ruta.to_string(),
                    detalle: e.to_string(),
                },
                linea,
                columna,
            )
        })?;
        match path.file_name() {
            Some(name) => canon_parent.join(name),
            None => canon_parent,
        }
    };
    if !canonical.starts_with(&root) {
        return Err(err_builtin(
            CausaError::RutaNoPermitida {
                ruta: canonical.display().to_string(),
            },
            linea,
            columna,
        ));
    }
    Ok(canonical)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Lexer, Parser};

    fn eval(fuente: &str) -> Result<Valor, ErrorEjecucion> {
        let tokens = Lexer::nuevo(fuente).tokenizar().expect("léxico válido");
        let e = Parser::nuevo(tokens)
            .parsear_expresion()
            .expect("sintaxis válida en test");
        evaluar(&e)
    }

    // ---- PN-INT: enteros ----

    #[test]
    fn pn_int_suma_basica() {
        assert_eq!(eval("10 + 5"), Ok(Valor::Entero(15)));
    }

    #[test]
    fn pn_int_division_trunca_hacia_cero() {
        assert_eq!(eval("7 / 2"), Ok(Valor::Entero(3)));
        assert_eq!(eval("-7 / 2"), Ok(Valor::Entero(-3)));
    }

    #[test]
    fn pn_int_desbordamiento_suma_es_error() {
        // PN-INT-OVF-1: MAX + 1 → error, no MIN.
        let r = eval("9223372036854775807 + 1");
        assert!(r.is_err());
        assert!(r.unwrap_err().mensaje.contains("desbordamiento"));
    }

    #[test]
    fn pn_int_desbordamiento_resta_y_mul() {
        assert!(eval("-9223372036854775808 - 1").is_err());
        assert!(eval("9223372036854775807 * 2").is_err());
    }

    #[test]
    fn pn_int_div_min_menos_uno_es_error() {
        // PN-INT-OVF-4.
        let r = eval("-9223372036854775808 / -1");
        assert!(r.is_err());
        assert!(r.unwrap_err().mensaje.contains("desbordamiento"));
    }

    #[test]
    fn pn_int_min_mod_menos_uno_es_cero() {
        // PN-INT-OVF-5: el resto cabe.
        assert_eq!(eval("-9223372036854775808 % -1"), Ok(Valor::Entero(0)));
    }

    #[test]
    fn pn_div_cero_entero_es_error_distinto() {
        // PN-INT-OVF-6: motivo "división entre cero", no desbordamiento.
        let r = eval("10 / 0");
        assert!(r.unwrap_err().mensaje.contains("cero"));
        assert!(eval("10 % 0").unwrap_err().mensaje.contains("cero"));
    }

    // ---- PN-MOD: convenio truncado ----

    #[test]
    fn pn_mod_signo_del_dividendo() {
        assert_eq!(eval("-7 % 3"), Ok(Valor::Entero(-1)));
        assert_eq!(eval("7 % -3"), Ok(Valor::Entero(1)));
        assert_eq!(eval("-7 % -3"), Ok(Valor::Entero(-1)));
        assert_eq!(eval("6 % 3"), Ok(Valor::Entero(0)));
    }

    #[test]
    fn pn_mod_identidad_division() {
        // a == (a/b)*b + a%b
        for (a, b) in [(7, 3), (-7, 3), (7, -3), (-7, -3)] {
            let suma = eval(&format!("({a} / {b}) * {b} + {a} % {b}")).unwrap();
            assert_eq!(suma, Valor::Entero(a), "identidad para {a},{b}");
        }
    }

    // ---- PN-DEC: decimal exacto ----

    #[test]
    fn pn_dec_cero_unos_mas_dos_es_tres() {
        // 0.1 + 0.2 == 0.3 exactamente (nunca 0.30000000000000004).
        assert_eq!(eval("0.1 + 0.2"), Ok(Valor::Decimal(300_000_000)));
    }

    #[test]
    fn pn_dec_tres_unos() {
        // 0.10 + 0.10 + 0.10 == 0.30 (escala preservada).
        let r = eval("0.10 + 0.10 + 0.10").unwrap();
        assert_eq!(r.to_string(), "0.3");
        assert_eq!(r, Valor::Decimal(300_000_000));
    }

    #[test]
    fn pn_dec_division_con_redondeo() {
        // 10.0 / 4.0 = 2.5; 1.0 / 3.0 = 0.333333333 (half-even, escala 9).
        assert_eq!(eval("10.0 / 4.0").unwrap().to_string(), "2.5");
        assert_eq!(eval("1.0 / 3.0").unwrap().to_string(), "0.333333333");
    }

    #[test]
    fn pn_dec_division_por_cero_es_error() {
        assert!(eval("1.0 / 0.0").unwrap_err().mensaje.contains("cero"));
    }

    #[test]
    fn pn_mix_entero_mas_decimal_es_decimal() {
        // Conversión implícita entero→decimal (sin pérdida).
        assert_eq!(eval("2 + 3.5"), Ok(Valor::Decimal(5_500_000_000)));
    }

    #[test]
    fn pn_mix_entero_mas_real_es_real() {
        // Conversión implícita entero→real.
        assert_eq!(eval("2 + 3.5e0"), Ok(Valor::Real(5.5)));
    }

    #[test]
    fn pn_mix_decimal_y_real_requiere_conversion_explicita() {
        // Combinar decimal y real en un operador es error de tipos (decisión 16).
        let r = eval("1.5 + 2.0e0");
        assert!(r.unwrap_err().mensaje.contains("conversión"));
    }

    // ---- PN-REAL ----

    #[test]
    fn pn_real_division_por_cero_es_error() {
        // D3 aprobado: no se genera inf/NaN desde el lenguaje.
        assert!(eval("1.0e0 / 0.0e0").unwrap_err().mensaje.contains("cero"));
        assert!(eval("1.0e0 / 0").unwrap_err().mensaje.contains("cero"));
    }

    #[test]
    fn pn_real_operacion_normal() {
        assert_eq!(eval("1.5e0 * 2.0e0"), Ok(Valor::Real(3.0)));
    }

    // ---- precedencia y contexto (regresión) ----

    #[test]
    fn precedencia_y_parentesis() {
        assert_eq!(eval("2 + 3 * 4"), Ok(Valor::Entero(14)));
        assert_eq!(eval("(2 + 3) * 4"), Ok(Valor::Entero(20)));
        assert_eq!(eval("10 - 3 - 2"), Ok(Valor::Entero(5)));
    }

    #[test]
    fn continuacion_tras_operador() {
        assert_eq!(eval("10 +\n    5"), Ok(Valor::Entero(15)));
    }

    #[test]
    fn modulo_misma_precedencia_que_multiplicacion() {
        assert_eq!(eval("7 + 6 % 4"), Ok(Valor::Entero(9)));
    }

    // ---- entorno de variables (ADR-0006) ----

    fn programa(fuente: &str) -> Result<Option<Valor>, ErrorEjecucion> {
        let tokens = Lexer::nuevo(fuente).tokenizar().expect("léxico válido");
        let ss = Parser::nuevo(tokens)
            .parsear_programa()
            .expect("sintaxis válida en test");
        Entorno::nueva().ejecutar_programa(&ss)
    }

    fn causa_programa(fuente: &str) -> CausaError {
        *programa(fuente)
            .expect_err("se esperaba error de ejecución")
            .causa
    }

    #[test]
    fn declarar_usar_asignar_y_volver_a_usar() {
        let r = programa("sea x = 5\nx + 1").unwrap();
        assert_eq!(r, Some(Valor::Entero(6)));
        // El valor modificado se observa en la última expresión.
        let r = programa("sea x = 5\nx = x * 2\nx + 1").unwrap();
        assert_eq!(r, Some(Valor::Entero(11)));
    }

    #[test]
    fn declaracion_duplicada_es_error_tipeado() {
        assert_eq!(
            causa_programa("sea x = 1\nsea x = 2"),
            CausaError::DeclaracionDuplicada("x".into())
        );
    }

    #[test]
    fn referencia_a_variable_no_definida_es_error_tipeado() {
        assert_eq!(
            causa_programa("zeta + 1"),
            CausaError::VariableNoDefinida("zeta".into())
        );
    }

    #[test]
    fn asignacion_sin_declarar_no_crea_variable() {
        // Restricción del incremento: no hay declaración implícita.
        assert_eq!(
            causa_programa("x = 5"),
            CausaError::VariableNoDefinida("x".into())
        );
        // Y la variable sigue sin existir después del intento fallido.
        assert_eq!(
            causa_programa("x = 5\nx"),
            CausaError::VariableNoDefinida("x".into())
        );
    }

    #[test]
    fn asignacion_incompatible_es_error_tipeado() {
        // variable entero ← decimal: no hay conversión implícita en ese sentido.
        assert_eq!(
            causa_programa("sea x = 5\nx = 2.5"),
            CausaError::AsignacionIncompatible {
                esperado: "entero".to_string(),
                obtenido: "decimal".to_string()
            }
        );
        // variable decimal ← real.
        assert_eq!(
            causa_programa("sea x = 1.5\nx = 2.0e0"),
            CausaError::AsignacionIncompatible {
                esperado: "decimal".to_string(),
                obtenido: "real".to_string()
            }
        );
        // variable entero ← real.
        assert_eq!(
            causa_programa("sea x = 5\nx = 2.0e0"),
            CausaError::AsignacionIncompatible {
                esperado: "entero".to_string(),
                obtenido: "real".to_string()
            }
        );
    }

    #[test]
    fn asignacion_admite_conversiones_implicitas_aprobadas() {
        // entero → decimal (ADR-0005 §1.4): la variable decimal acepta un entero.
        let r = programa("sea x = 1.5\nx = 2\nx").unwrap();
        assert_eq!(r, Some(Valor::Decimal(2_000_000_000)));
        // entero → real.
        let r = programa("sea x = 2.5e0\nx = 3\nx").unwrap();
        assert_eq!(r, Some(Valor::Real(3.0)));
    }

    #[test]
    fn errores_de_variable_llevan_ubicacion() {
        let e = programa("sea x = 1\nx + zeta").expect_err("zeta no existe");
        // 'zeta' ocupa la columna 5 en "x + zeta".
        assert_eq!((e.linea, e.columna), (2, 5));
        let e = programa("sea x = 1\nsea x = 2").expect_err("duplicada");
        assert_eq!((e.linea, e.columna), (2, 5));
        let e = programa("sea x = 1\nx = 2.5").expect_err("incompatible");
        assert_eq!((e.linea, e.columna), (2, 1));
    }

    #[test]
    fn errores_aritmeticos_siguen_funcionando_en_programas() {
        assert_eq!(
            causa_programa("sea x = 10\nx / 0"),
            CausaError::Aritmetica(MotivoAritmetico::DivisionPorCero)
        );
        assert_eq!(
            causa_programa("sea x = 9223372036854775807\nx + 1"),
            CausaError::Aritmetica(MotivoAritmetico::DesbordamientoEntero)
        );
        // La ubicación del error aritmético apunta a la variable izquierda.
        let e = programa("sea x = 10\nx / 0").expect_err("división por cero");
        assert_eq!((e.linea, e.columna), (2, 1));
    }

    #[test]
    fn programa_sin_sentencia_de_expresion_no_produce_valor() {
        assert_eq!(programa("sea x = 5\nx = x + 1").unwrap(), None);
    }

    #[test]
    fn tipo_de_variable_fija_en_declaracion() {
        // La declaración fija el tipo: un entero guardado en variable entero no admite decimales.
        assert_eq!(
            causa_programa("sea x = 5\nx = 7.5"),
            CausaError::AsignacionIncompatible {
                esperado: "entero".to_string(),
                obtenido: "decimal".to_string()
            }
        );
        // Pero la referencia devuelve el valor con su tipo original.
        assert_eq!(
            programa("sea x = 7.5\nx").unwrap(),
            Some(Valor::Decimal(7_500_000_000))
        );
    }

    // ---- control de flujo y lógicos (ADR-0007) ----

    #[test]
    fn las_comparaciones_devuelven_logico() {
        assert_eq!(eval("1 == 1"), Ok(Valor::Logico(true)));
        assert_eq!(eval("1 == 2"), Ok(Valor::Logico(false)));
        assert_eq!(eval("1 != 2"), Ok(Valor::Logico(true)));
        assert_eq!(eval("1 < 2"), Ok(Valor::Logico(true)));
        assert_eq!(eval("2 <= 2"), Ok(Valor::Logico(true)));
        assert_eq!(eval("1 > 2"), Ok(Valor::Logico(false)));
        assert_eq!(eval("2 >= 2"), Ok(Valor::Logico(true)));
    }

    #[test]
    fn los_operadores_logicos_devuelven_logico() {
        assert_eq!(eval("verdadero y verdadero"), Ok(Valor::Logico(true)));
        assert_eq!(eval("verdadero y falso"), Ok(Valor::Logico(false)));
        assert_eq!(eval("falso o verdadero"), Ok(Valor::Logico(true)));
        assert_eq!(eval("falso o falso"), Ok(Valor::Logico(false)));
        assert_eq!(eval("no verdadero"), Ok(Valor::Logico(false)));
        assert_eq!(eval("no falso"), Ok(Valor::Logico(true)));
    }

    #[test]
    fn la_aritmetica_no_acepta_logicos() {
        assert_eq!(
            causa_programa("1 + verdadero"),
            CausaError::Aritmetica(MotivoAritmetico::TiposIncompatibles)
        );
        assert_eq!(
            causa_programa("verdadero + 1"),
            CausaError::Aritmetica(MotivoAritmetico::TiposIncompatibles)
        );
    }

    #[test]
    fn el_cortocircuito_evita_evaluar_el_operando_derecho() {
        // El lado derecho no se evalúa: no hay división por cero.
        assert_eq!(eval("falso y (10 / 0)"), Ok(Valor::Logico(false)));
        assert_eq!(eval("verdadero o (10 / 0)"), Ok(Valor::Logico(true)));
        // Pero si el derecho sí se evalúa, el error aparece.
        assert_eq!(
            causa_programa("verdadero y (10 / 0)"),
            CausaError::Aritmetica(MotivoAritmetico::DivisionPorCero)
        );
    }

    #[test]
    fn la_condicion_debe_ser_logica() {
        assert_eq!(
            causa_programa("si 1 {\n  2\n}"),
            CausaError::CondicionNoLogica { obtenido: "entero" }
        );
        assert_eq!(
            causa_programa("mientras 1 {\n  2\n}"),
            CausaError::CondicionNoLogica { obtenido: "entero" }
        );
    }

    #[test]
    fn el_bloque_no_produce_valor_hacia_fuera() {
        // El valor del programa es el de la última expresión de nivel superior.
        assert_eq!(
            programa("1 + 1\n{\n  5\n}").unwrap(),
            Some(Valor::Entero(2))
        );
    }

    #[test]
    fn el_bloque_usa_un_ambito_propio() {
        // La variable declarada en el bloque no sobrevive al bloque.
        assert_eq!(
            causa_programa("{\n  sea interna = 1\n}\ninterna"),
            CausaError::VariableNoDefinida("interna".into())
        );
        // El sombreado en niveles distintos está permitido.
        assert_eq!(
            programa("sea x = 1\n{\n  sea x = 2\n}\nx").unwrap(),
            Some(Valor::Entero(1))
        );
    }

    #[test]
    fn el_ciclo_se_reevalua_por_iteracion() {
        let r = programa("sea i = 0\nsea n = 0\nmientras i < 4 {\n  i = i + 1\n  n = n + 1\n}\nn")
            .unwrap();
        assert_eq!(r, Some(Valor::Entero(4)));
    }

    #[test]
    fn el_ciclo_con_cero_iteraciones_no_entra_al_cuerpo() {
        let r = programa("sea n = 0\nmientras falso {\n  n = 99\n}\nn").unwrap();
        assert_eq!(r, Some(Valor::Entero(0)));
    }

    #[test]
    fn el_limite_de_iteraciones_protege_de_bucles_infinitos() {
        // Condición siempre verdadera: el guard de iteraciones corta el ciclo.
        assert_eq!(
            causa_programa("mientras verdadero {\n  1\n}"),
            CausaError::LimiteIteraciones {
                limite: LIMITE_ITERACIONES
            }
        );
    }

    #[test]
    fn los_errores_dentro_de_un_bloque_conservan_ubicacion() {
        let e = programa("si verdadero {\n  10 / 0\n}").expect_err("división por cero");
        assert_eq!(
            *e.causa,
            CausaError::Aritmetica(MotivoAritmetico::DivisionPorCero)
        );
        assert_eq!((e.linea, e.columna), (2, 3));
    }

    // ---- INCREMENTO 5: Funciones y retorno (ADR-0008) ----

    #[test]
    fn funcion_error_tipo_retorno_incompatible() {
        // Primera llamada fija el tipo de retorno; segunda con tipo distinto falla
        let e = programa(
            r#"
            funcion id(x) {
                si x == 0 {
                    retornar 1
                }
                retornar 3.14
            }
            id(0)
            id(1)
        "#,
        )
        .expect_err("tipo de retorno incompatible");
        assert_eq!(
            *e.causa,
            CausaError::TipoDeRetornoIncompatible {
                esperado: "entero",
                obtenido: "decimal",
            }
        );
    }

    #[test]
    fn funcion_error_firma_invalida_pocos_args() {
        let e = programa(
            r#"
            funcion suma(a, b) {
                retornar a + b
            }
            suma(1)
        "#,
        )
        .expect_err("firma inválida");
        assert_eq!(
            *e.causa,
            CausaError::FirmaInvalida {
                funcion: "suma".into(),
                esperado: 2,
                obtenido: 1,
            }
        );
    }

    #[test]
    fn funcion_error_firma_invalida_muchos_args() {
        let e = programa(
            r#"
            funcion hola() {
                retornar 1
            }
            hola(1, 2)
        "#,
        )
        .expect_err("firma inválida");
        assert_eq!(
            *e.causa,
            CausaError::FirmaInvalida {
                funcion: "hola".into(),
                esperado: 0,
                obtenido: 2,
            }
        );
    }

    #[test]
    fn funcion_retorno_sin_valor_en_funcion_que_espera_valor() {
        let e = programa(
            r#"
            funcion f() {
                retornar
            }
            f()
        "#,
        )
        .expect_err("retorno sin valor");
        // ADR-0008: se permite retornar sin valor, pero el tipo es "vacío"
        // En este caso, el evaluador devuelve error por no tener valor para usar
        assert_eq!(
            *e.causa,
            CausaError::RetornoAusente {
                funcion: "f".into()
            }
        );
    }

    #[test]
    fn funcion_duplicada_es_error() {
        assert_eq!(
            causa_programa("funcion f() { retornar 1 }\nfuncion f() { retornar 2 }"),
            CausaError::DeclaracionDuplicada("f".into())
        );
    }

    #[test]
    fn f10_tarea_sobrevive_fin_main_vm() {
        let _g = instalar_contexto_ejecucion();
        let reg = canales_actual();
        reg.lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(crear_canal_nuevo());
        let src = r#"
funcion worker() -> entero {
    sea i = 0
    mientras i < 50000 { i = i + 1 }
    enviar(0, 77)
    retornar 0
}
funcion main() -> entero {
    iniciar_tarea("worker")
    retornar 1
}
"#;
        let tokens = crate::Lexer::nuevo(src).tokenizar().unwrap();
        let ss = crate::Parser::nuevo(tokens).parsear_programa().unwrap();
        let mut ctx = crate::semantico::ContextoSemantico::nuevo();
        let _ = ctx.analizar_programa(&ss);
        let (ss, _) = ctx.monomorfizar_programa(&ss);
        let hir_p = crate::hir::lower_programa(&ss, &ctx).unwrap();
        let mir_p = crate::mir::lower_programa(&hir_p);
        let mut maquina = crate::vm::MaquinaVirtual::nuevo(mir_p);
        maquina.registrar_stdlib();
        let r = maquina.ejecutar("main", &[]).unwrap();
        assert_eq!(r, Some(Valor::Entero(1)));
        let canal = reg.lock().unwrap_or_else(|e| e.into_inner())[0].clone();
        let (lock, cv) = &*canal;
        let mut estado = lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut ok = false;
        for _ in 0..200 {
            if !estado.buffer.is_empty() {
                ok = true;
                break;
            }
            let (s, _) = cv
                .wait_timeout(estado, std::time::Duration::from_millis(25))
                .unwrap();
            estado = s;
        }
        assert!(ok, "tarea VM debe completar tras fin de main");
        assert_eq!(estado.buffer[0], Valor::Entero(77));
    }

    #[test]
    fn f10_tarea_sobrevive_fin_main_tw() {
        let _g = instalar_contexto_ejecucion();
        let reg = canales_actual();
        reg.lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(crear_canal_nuevo());
        let src = r#"
funcion worker() -> entero {
    sea i = 0
    mientras i < 50000 { i = i + 1 }
    enviar(0, 88)
    retornar 0
}
funcion main() -> entero {
    iniciar_tarea("worker")
    retornar 1
}
"#;
        let tokens = crate::Lexer::nuevo(src).tokenizar().unwrap();
        let ss = crate::Parser::nuevo(tokens).parsear_programa().unwrap();
        let mut ctx = crate::semantico::ContextoSemantico::nuevo();
        let _ = ctx.analizar_programa(&ss);
        let (ss, _) = ctx.monomorfizar_programa(&ss);
        let mut env = Entorno::nueva();
        env.registrar_nominales(&ss);
        env.izar_funciones(&ss).unwrap();
        let main_call = Sentencia::Expresion(Expresion::Llamada {
            nombre: "main".into(),
            argumentos: vec![],
            argumentos_tipo: vec![],
            linea: 0,
            columna: 0,
        });
        let mut prog = ss.clone();
        prog.push(main_call);
        let r = env.ejecutar_sentencias(&prog).unwrap();
        assert_eq!(r, Some(Valor::Entero(1)));
        let canal = reg.lock().unwrap_or_else(|e| e.into_inner())[0].clone();
        let (lock, cv) = &*canal;
        let mut estado = lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut ok = false;
        for _ in 0..200 {
            if !estado.buffer.is_empty() {
                ok = true;
                break;
            }
            let (s, _) = cv
                .wait_timeout(estado, std::time::Duration::from_millis(25))
                .unwrap();
            estado = s;
        }
        assert!(ok, "tarea TW debe completar tras fin de main");
        assert_eq!(estado.buffer[0], Valor::Entero(88));
    }
}

/// Parser HTTP mínimo sobre bytes (para fuzz/tests). Devuelve (metodo,ruta,version,headers,body).
#[allow(clippy::type_complexity)]
pub fn http_parsear_request_bytes(
    buf: &[u8],
    max_body_bytes: usize,
) -> Result<(String, String, String, Vec<(String, String)>, String), &'static str> {
    let hend = buf
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .map(|p| p + 4)
        .ok_or("incomplete")?;
    if hend > 16 * 1024 {
        return Err("headers_too_large");
    }
    let head = String::from_utf8_lossy(&buf[..hend]).to_string();
    let mut lines = head.split("\r\n");
    let req_line = lines.next().unwrap_or("");
    let mut parts = req_line.split_whitespace();
    let metodo = parts.next().unwrap_or("").to_string();
    let ruta = parts.next().unwrap_or("").to_string();
    let version = parts.next().unwrap_or("").to_string();
    if parts.next().is_some() {
        return Err("bad_request_line");
    }
    let metodo_ok = !metodo.is_empty()
        && metodo
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-');
    let ruta_ok = !ruta.is_empty() && (ruta.starts_with('/') || ruta == "*") && ruta.len() <= 8192;
    let version_ok = version == "HTTP/1.1" || version == "HTTP/1.0";
    if !metodo_ok || !ruta_ok || !version_ok {
        return Err("bad_request_line");
    }
    let mut headers = Vec::new();
    let mut content_length: usize = 0;
    for l in lines {
        if l.is_empty() {
            break;
        }
        if l.len() > 8192 {
            return Err("bad_header");
        }
        let (k, v) = l.split_once(':').ok_or("bad_header")?;
        let k = k.trim().to_string();
        let v = v.trim().to_string();
        let token_ok = !k.is_empty()
            && k.chars().all(|c| {
                c.is_ascii_alphanumeric()
                    || matches!(
                        c,
                        '!' | '#'
                            | '$'
                            | '%'
                            | '&'
                            | '\''
                            | '*'
                            | '+'
                            | '-'
                            | '.'
                            | '^'
                            | '_'
                            | '`'
                            | '|'
                            | '~'
                    )
            });
        if !token_ok || v.chars().any(|c| c == '\r' || c == '\n') {
            return Err("bad_header");
        }
        if k.eq_ignore_ascii_case("content-length") {
            content_length = v
                .trim()
                .parse::<usize>()
                .map_err(|_| "bad_content_length")?;
        }
        if k.eq_ignore_ascii_case("transfer-encoding") && v.to_lowercase().contains("chunked") {
            return Err("unsupported_te");
        }
        headers.push((k, v));
        if headers.len() > 100 {
            return Err("too_many_headers");
        }
    }
    if content_length > max_body_bytes {
        return Err("body_too_large");
    }
    let body_bytes = buf[hend..].to_vec();
    if body_bytes.len() < content_length {
        return Err("incomplete_body");
    }
    let body = String::from_utf8_lossy(&body_bytes[..content_length]).to_string();
    Ok((metodo, ruta, version, headers, body))
}
