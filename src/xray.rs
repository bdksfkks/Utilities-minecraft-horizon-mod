//! X-Ray de cliente: F4 lo activa/desactiva. Escanea por capas los bloques cercanos y dibuja
//! el contorno de los minerales a través de las paredes. No afecta a nada del servidor.
use crate::config::*;
use crate::settings::{self, S};
use mod_api::{
    BlockKey, ClientHost, KeyRegistration, Registrar, SubmitCustomGeometryEvent, WorldDepth,
    WorldLine,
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

pub fn register(r: &mut dyn Registrar) {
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
    /// Resultado del último barrido completo: lo que se dibuja.
    found: Vec<([i32; 3], u32)>,
}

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
            s.found.clear();
            s.pending.clear();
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
        for _ in 0..XRAY_LAYERS_PER_TICK {
            let dy = s.next_dy - r;
            for dx in -r..=r {
                for dz in -r..=r {
                    let p = [center[0] + dx, center[1] + dy, center[2] + dz];
                    if let Some(color) = level
                        .block_state(&*host, p)
                        .and_then(|state| ore_color(state.block()))
                    {
                        s.pending.push((p, color));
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
                s.next_dy = 0;
                s.center = None;
                break;
            }
        }
    }

    pub fn render(&self, event: &mut SubmitCustomGeometryEvent<'_>) {
        let s = self.0.lock().unwrap();
        if !s.enabled || s.found.is_empty() {
            return;
        }
        let mut lines = Vec::with_capacity(s.found.len() * 12);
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
