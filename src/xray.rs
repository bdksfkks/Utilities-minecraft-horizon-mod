//! X-Ray de cliente. Al activarlo:
//! - la piedra, pizarra, tierra, netherrack... dejan de dibujarse (transparencia real, en el mesher);
//! - las caras de esa piedra que dan a una cueva (expuestas) se marcan con un borde, para ver el suelo,
//!   las paredes y por dónde caminas;
//! - los minerales cercanos llevan un contorno de color.
//! Solo cambia lo que ves: el mundo, las colisiones y el servidor no cambian.
use crate::config::*;
use crate::settings::{self, S};
use mod_api::{
    BlockKey, BlockPart, BlockRenderVisibilityEvent, ClientHost, KeyRegistration, Registrar,
    SubmitCustomGeometryEvent, WorldDepth, WorldLine,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

/// Claves de bloque de los minerales y su color, resueltas al registrar.
/// Petición de cambiar el X-Ray (tecla F4 o botón del menú del Buscador).
static TOGGLE: AtomicBool = AtomicBool::new(false);

pub fn request_toggle() {
    TOGGLE.store(true, Ordering::Relaxed);
}

/// Hook `input_key`: la tecla del X-Ray (F4 por defecto, cambiable en Controles).
pub fn on_key(host: &dyn ClientHost, key: &str, pressed: bool) {
    if !pressed || !host.playing() {
        return;
    }
    let bound = host
        .mod_key_mapping(MOD_ID, XRAY_KEY_ID)
        .ok()
        .and_then(|m| m.binding(host).ok())
        .map(|(k, _)| k.to_string());
    if key == bound.as_deref().unwrap_or(XRAY_DEFAULT_KEY) {
        request_toggle();
    }
}

static ORE_KEYS: OnceLock<Vec<(BlockKey, u32)>> = OnceLock::new();

/// Si el X-Ray está activo: lo lee el mesher (en sus hilos) para ocultar la piedra.
static ACTIVE: AtomicBool = AtomicBool::new(false);
static HIDDEN_KEYS: OnceLock<Vec<BlockKey>> = OnceLock::new();
static OPEN_KEYS: OnceLock<Vec<BlockKey>> = OnceLock::new();

/// Part de bloque que oculta la piedra mientras el X-Ray está activo.
struct Hide;

#[mod_api::sunrise_part]
impl BlockPart for Hide {
    fn block_render_visibility(&self, _: &dyn ClientHost, event: &mut BlockRenderVisibilityEvent) {
        if ACTIVE.load(Ordering::Relaxed) {
            event.hidden = true;
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    let hidden: Vec<BlockKey> = XRAY_HIDDEN.iter().map(|id| r.block_key(id)).collect();
    for &key in &hidden {
        r.block_part(key, Hide);
    }
    let _ = HIDDEN_KEYS.set(hidden);
    let _ = OPEN_KEYS.set(XRAY_OPEN.iter().map(|id| r.block_key(id)).collect());
    r.register_key_mapping(
        KeyRegistration::new(XRAY_KEY_ID, XRAY_DEFAULT_KEY).label("key.horizon_utilities.xray"),
    );
    let keys = ORES.iter().map(|(id, color)| (r.block_key(id), *color)).collect();
    let _ = ORE_KEYS.set(keys);
}

fn ore_color(block: BlockKey) -> Option<u32> {
    ORE_KEYS.get()?.iter().find(|(k, _)| *k == block).map(|(_, c)| *c)
}

#[derive(Default)]
struct State {
    enabled: bool,
    /// Cambios hechos con la tecla (si hay teclado); se combinan con el ajuste.
    key_flip: bool,
    /// Centro del barrido en curso y la siguiente capa Y relativa a escanear.
    center: Option<[i32; 3]>,
    next_dy: i32,
    pending: Vec<([i32; 3], u32)>,
    pending_faces: Vec<([i32; 3], usize)>,
    /// Resultado del último barrido completo: lo que se dibuja.
    found: Vec<([i32; 3], u32)>,
    /// Caras expuestas de piedra oculta: (bloque, cara 0..6).
    faces: Vec<([i32; 3], usize)>,
}

/// Las 6 direcciones de las caras: abajo, arriba, norte, sur, oeste, este.
const DIRS: [[i32; 3]; 6] = [[0, -1, 0], [0, 1, 0], [0, 0, -1], [0, 0, 1], [-1, 0, 0], [1, 0, 0]];

#[derive(Default)]
pub struct XRay(Mutex<State>);

impl XRay {
    pub fn clear(&self) {
        let mut s = self.0.lock().unwrap();
        let (enabled, key_flip) = (s.enabled, s.key_flip);
        *s = State { enabled, key_flip, ..State::default() };
    }

    pub fn tick(&self, host: &mut dyn ClientHost) {
        let mut s = self.0.lock().unwrap();
        // Tecla o botón del menú: cada petición invierte el ajuste.
        if TOGGLE.swap(false, Ordering::Relaxed) {
            s.key_flip = !s.key_flip;
        }
        let enabled = settings::on(&*host, S::XRay) != s.key_flip;
        if enabled != s.enabled {
            s.enabled = enabled;
            crate::util::overlay(host, if enabled { "X-Ray activado" } else { "X-Ray desactivado" });
            // Ocultar o volver a mostrar la piedra: el juego vuelve a montar los chunks.
            ACTIVE.store(enabled, Ordering::Relaxed);
            host.refresh_render_visibility();
            s.found.clear();
            s.faces.clear();
            s.pending.clear();
            s.pending_faces.clear();
            s.center = None;
        }
        if !s.enabled {
            return;
        }
        let Some(pos) = host
            .local_player()
            .and_then(|p| p.entity().position(&*host))
            .map(|p| p.map(|a| a.floor() as i32))
        else {
            return;
        };
        let Some(level) = host.level(&host.dimension()) else { return };

        // Empezar un barrido nuevo cuando termina el anterior.
        let center = *s.center.get_or_insert(pos);
        let r = XRAY_RADIUS;
        let sr = XRAY_SURFACE_RADIUS;
        let (Some(hidden), Some(open)) = (HIDDEN_KEYS.get(), OPEN_KEYS.get()) else { return };
        let block_at = |p: [i32; 3]| level.block_state(&*host, p).map(|st| st.block());
        for _ in 0..XRAY_LAYERS_PER_TICK {
            let dy = s.next_dy - r;
            for dx in -r..=r {
                for dz in -r..=r {
                    let p = [center[0] + dx, center[1] + dy, center[2] + dz];
                    let Some(block) = block_at(p) else { continue };
                    if let Some(color) = ore_color(block) {
                        s.pending.push((p, color));
                    } else if dx.abs() <= sr && dy.abs() <= sr && dz.abs() <= sr && hidden.contains(&block) {
                        // Piedra oculta: marcar las caras que dan a un hueco.
                        for (face, d) in DIRS.iter().enumerate() {
                            let n = [p[0] + d[0], p[1] + d[1], p[2] + d[2]];
                            if block_at(n).is_some_and(|b| open.contains(&b)) {
                                s.pending_faces.push((p, face));
                            }
                        }
                    }
                }
            }
            s.next_dy += 1;
            if s.next_dy > 2 * r {
                // Barrido completo: publicar los más cercanos y reiniciar en la posición actual.
                let mut done = std::mem::take(&mut s.pending);
                done.sort_by_key(|(p, _)| {
                    (p[0] - pos[0]).pow(2) + (p[1] - pos[1]).pow(2) + (p[2] - pos[2]).pow(2)
                });
                done.truncate(XRAY_MAX_BOXES);
                s.found = done;
                let mut faces = std::mem::take(&mut s.pending_faces);
                faces.sort_by_key(|(p, _)| {
                    (p[0] - pos[0]).pow(2) + (p[1] - pos[1]).pow(2) + (p[2] - pos[2]).pow(2)
                });
                faces.truncate(XRAY_MAX_FACES);
                s.faces = faces;
                s.next_dy = 0;
                s.center = None;
                break;
            }
        }
    }

    pub fn render(&self, event: &mut SubmitCustomGeometryEvent<'_>) {
        let s = self.0.lock().unwrap();
        if !s.enabled {
            return;
        }
        let mut lines = Vec::with_capacity(s.found.len() * 12 + s.faces.len() * 4);
        for &(p, face) in &s.faces {
            push_face(&mut lines, p, face);
        }
        for &(p, color) in &s.found {
            push_box(&mut lines, p, color);
        }
        // Por lotes: si uno se rechaza por capacidad, los demás se dibujan igual.
        for batch in lines.chunks(480) {
            let _ = event.draw.lines(batch);
        }
    }
}

/// Las 12 aristas de un bloque, ligeramente hacia dentro.
pub fn push_box(out: &mut Vec<WorldLine>, p: [i32; 3], color: u32) {
    const E: f64 = 0.02;
    let (x0, y0, z0) = (p[0] as f64 + E, p[1] as f64 + E, p[2] as f64 + E);
    let (x1, y1, z1) = (x0 + 1.0 - 2.0 * E, y0 + 1.0 - 2.0 * E, z0 + 1.0 - 2.0 * E);
    let c = [
        [x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1],
        [x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1],
    ];
    const EDGES: [(usize, usize); 12] = [
        (0, 1), (1, 2), (2, 3), (3, 0), (4, 5), (5, 6),
        (6, 7), (7, 4), (0, 4), (1, 5), (2, 6), (3, 7),
    ];
    out.extend(EDGES.iter().map(|&(a, b)| {
        WorldLine::new(c[a], c[b], color, LINE_WIDTH, WorldDepth::ThroughWalls)
    }));
}

/// El borde (4 aristas) de una cara de un bloque, un poco hacia fuera para que no parpadee.
fn push_face(out: &mut Vec<WorldLine>, p: [i32; 3], face: usize) {
    const E: f64 = 0.005;
    let [x, y, z] = p.map(f64::from);
    let d = DIRS[face].map(f64::from);
    // Plano de la cara y los dos ejes que la recorren.
    let axis = (0..3).find(|&i| d[i] != 0.0).unwrap_or(1);
    let (u, v) = match axis {
        0 => (1, 2),
        1 => (0, 2),
        _ => (0, 1),
    };
    let mut base = [x, y, z];
    base[axis] += if d[axis] > 0.0 { 1.0 + E } else { -E };
    let corner = |a: f64, b: f64| {
        let mut c = base;
        c[u] += a;
        c[v] += b;
        c
    };
    let c = [corner(0.0, 0.0), corner(1.0, 0.0), corner(1.0, 1.0), corner(0.0, 1.0)];
    for i in 0..4 {
        out.push(WorldLine::new(c[i], c[(i + 1) % 4], XRAY_SURFACE_COLOR, 1.0, WorldDepth::Tested));
    }
}
