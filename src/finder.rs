//! Cliente: el Buscador. Con él en la mano, clic derecho busca el objetivo más cercano y dibuja
//! una línea guía hasta él (a través de las paredes). Agachado + clic derecho cambia de objetivo.
//! Lee los bloques que tiene el cliente, así que funciona en cualquier dimensión.
use crate::config::*;
use crate::util::overlay;
use mod_api::client::widgets::Button;
use mod_api::{
    ScreenInitPostEvent, Text,
    BlockKey, ClientHost, ItemKey, Registrar, SubmitCustomGeometryEvent, WorldDepth, WorldLine,
};
use std::sync::{Arc, Mutex, OnceLock};

const MENU_ID: &str = "horizon_utilities_buscador";

static MODE_KEYS: OnceLock<Vec<Vec<BlockKey>>> = OnceLock::new();
static FINDER_ITEM: OnceLock<ItemKey> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let _ = FINDER_ITEM.set(r.item_key(FINDER_ITEM_ID));
    let keys = FINDER_MODES
        .iter()
        .map(|(_, ids, _)| ids.iter().map(|id| r.block_key(id)).collect())
        .collect();
    let _ = MODE_KEYS.set(keys);
}

struct Scan {
    center: [i32; 3],
    next_dy: i32,
    best: Option<([i32; 3], i64)>,
}

/// Número total de objetivos: bloques (FINDER_MODES) y objetos en cofres (CHEST_TARGETS).
fn mode_count() -> usize {
    FINDER_MODES.len() + CHEST_TARGETS.len()
}

/// Objetivo de cofre, si el modo lo es.
fn chest_target(mode: usize) -> Option<usize> {
    mode.checked_sub(FINDER_MODES.len())
}

fn mode_name(mode: usize) -> String {
    match chest_target(mode) {
        Some(i) => format!("Cofre con {}", CHEST_TARGETS[i].0),
        None => FINDER_MODES[mode].0.to_string(),
    }
}

fn mode_color(mode: usize) -> u32 {
    chest_target(mode).map_or_else(|| FINDER_MODES[mode].2, |_| CHEST_COLOR)
}

#[derive(Default)]
struct State {
    mode: usize,
    /// Esperando la respuesta del servidor (modo cofre).
    waiting: bool,
    scan: Option<Scan>,
    target: Option<[i32; 3]>,
    ticks: u32,
    /// Objetivo elegido en el menú, que el siguiente tick empieza a buscar.
    pending: Option<usize>,
    /// Ya se ha hecho alguna búsqueda (agachado + usar la repite).
    used: bool,
}

#[derive(Default)]
pub struct Finder(Arc<Mutex<State>>);

pub fn holding_finder(host: &dyn ClientHost) -> bool {
    let (Some(player), Some(item)) = (host.local_player(), FINDER_ITEM.get()) else { return false };
    crate::util::hands(host, player).contains(&Some(*item))
}

fn player_pos(host: &dyn ClientHost) -> Option<[f64; 3]> {
    host.local_player().and_then(|p| p.entity().position(host))
}

fn matches(host: &dyn ClientHost, mode: usize, pos: [i32; 3]) -> bool {
    let Some(level) = host.level(&host.dimension()) else { return false };
    let Some(keys) = MODE_KEYS.get() else { return false };
    level.block_state(host, pos).is_some_and(|s| keys[mode].contains(&s.block()))
}

impl Finder {
    pub fn clear(&self) {
        let mut s = self.0.lock().unwrap();
        s.waiting = false;
        s.scan = None;
        s.target = None;
    }

    /// Clic derecho con el Buscador. Devuelve true si lo hemos usado (para cancelar el clic).
    /// Usar el Buscador: abre el menú de objetivos. Agachado: repite la última búsqueda.
    /// Devuelve true si lo hemos usado (para cancelar la acción normal del objeto).
    pub fn on_use(&self, host: &mut dyn ClientHost) -> bool {
        if !holding_finder(&*host) {
            return false;
        }
        let sneaking = host
            .local_player()
            .and_then(|p| p.entity().is_shift_key_down(&*host))
            .unwrap_or(false);
        let mut s = self.0.lock().unwrap();
        if sneaking && s.used {
            s.pending = Some(s.mode);
        } else {
            drop(s);
            host.mod_screen_open(MENU_ID);
        }
        true
    }

    /// Botones del menú del Buscador: un objetivo por botón, X-Ray y Cancelar.
    pub fn screen_init(&self, host: &dyn ClientHost, event: &mut ScreenInitPostEvent<'_>) {
        if host.mod_screen() != Some(MENU_ID) {
            return;
        }
        // Tamaño adaptado a la pantalla (en el móvil la interfaz suele ser grande).
        const COLS: usize = 3;
        let [_, _, width, height] = event.screen.rect;
        let rows = mode_count().div_ceil(COLS) + 1;
        let gap = 3.0_f32;
        let w = ((width - 16.0 - gap * (COLS - 1) as f32) / COLS as f32).min(118.0).floor();
        let y0 = 12.0;
        let h = ((height - y0 - 8.0) / rows as f32 - gap).clamp(12.0, 20.0).floor();
        let x0 = (width / 2.0 - (COLS as f32 * w + (COLS - 1) as f32 * gap) / 2.0).floor();
        let row_y = |row: usize| y0 + row as f32 * (h + gap);
        for i in 0..mode_count() {
            let (row, col) = (i / COLS, i % COLS);
            let state = Arc::clone(&self.0);
            event.widgets.add_button(Button::new(
                [x0 + col as f32 * (w + gap), row_y(row), w, h],
                Text::literal(mode_name(i)),
                move |_, host| {
                    state.lock().unwrap().pending = Some(i);
                    host.close_screen();
                },
            ));
        }
        let last = row_y(mode_count().div_ceil(COLS)) + gap;
        let half = (COLS as f32 * w + (COLS - 1) as f32 * gap - gap) / 2.0;
        event.widgets.add_button(Button::new(
            [x0, last, half, h],
            Text::literal("X-Ray: activar / desactivar"),
            |_, host| {
                crate::xray::request_toggle();
                host.close_screen();
            },
        ));
        event.widgets.add_button(Button::new(
            [x0 + half + gap, last, half, h],
            Text::literal("Cancelar"),
            |_, host| {
                host.close_screen();
            },
        ));
    }

    /// Empieza la búsqueda de `mode` (bloques: escaneo en el cliente; cofres: pregunta al servidor).
    fn start(&self, s: &mut State, host: &mut dyn ClientHost, mode: usize) {
        s.mode = mode;
        s.used = true;
        s.scan = None;
        s.target = None;
        s.waiting = false;
        if let Some(i) = chest_target(mode) {
            s.waiting = crate::chest_search::send_query(host, i);
            let msg = if s.waiting {
                format!("Buscando {}...", mode_name(mode))
            } else {
                "El servidor no tiene Horizon Utilities: no se pueden revisar cofres".to_string()
            };
            overlay(host, msg);
        } else if let Some(p) = player_pos(&*host) {
            s.scan = Some(Scan { center: p.map(|a| a.floor() as i32), next_dy: 0, best: None });
            overlay(host, format!("Buscando {}...", mode_name(mode)));
        }
    }

    pub fn tick(&self, host: &mut dyn ClientHost) {
        let mut s = self.0.lock().unwrap();
        s.ticks = s.ticks.wrapping_add(1);
        if let Some(mode) = s.pending.take() {
            self.start(&mut s, host, mode);
        }
        let mode = s.mode;
        let name = mode_name(mode);

        // Respuesta del servidor a una búsqueda en cofres.
        if s.waiting {
            if let Some(hit) = crate::chest_search::LAST_RESULT.lock().unwrap().take() {
                s.waiting = false;
                let msg = match hit.kind {
                    0 => format!("No hay {name} en la zona cargada"),
                    k => {
                        s.target = Some(hit.pos);
                        let where_ = if k == 2 { "en un marco" } else { "en un contenedor" };
                        format!("{name}: {} {where_}", hit.count)
                    }
                };
                overlay(host, msg);
            }
            return;
        }

        if let Some(mut scan) = s.scan.take() {
            let Some(level) = host.level(&host.dimension()) else { return };
            let Some(keys) = MODE_KEYS.get() else { return };
            if chest_target(mode).is_some() {
                return;
            }
            let (r, ry, c) = (FINDER_RADIUS, FINDER_RADIUS_Y, scan.center);
            for _ in 0..FINDER_LAYERS_PER_TICK {
                // Capas alternas alrededor del jugador: 0, +1, -1, +2, -2...
                let n = scan.next_dy;
                let dy = if n % 2 == 0 { -(n / 2) } else { n / 2 + 1 };
                for dx in -r..=r {
                    for dz in -r..=r {
                        let p = [c[0] + dx, c[1] + dy, c[2] + dz];
                        let hit = level.block_state(&*host, p).is_some_and(|st| keys[mode].contains(&st.block()));
                        if hit {
                            let d = i64::from(dx * dx + dy * dy + dz * dz);
                            if scan.best.is_none_or(|(_, bd)| d < bd) {
                                scan.best = Some((p, d));
                            }
                        }
                    }
                }
                scan.next_dy += 1;
                if scan.next_dy > 2 * ry {
                    let msg = match scan.best {
                        Some((p, d)) => {
                            s.target = Some(p);
                            format!("{name}: a {} bloques", (d as f64).sqrt().round())
                        }
                        None => format!("No hay {name} en {r} bloques a la redonda"),
                    };
                    overlay(host, msg);
                    return;
                }
            }
            s.scan = Some(scan);
            return;
        }

        // Con objetivo: distancia en pantalla y comprobar si ya se ha minado/abierto.
        if let Some(t) = s.target {
            if s.ticks % 10 != 0 || !holding_finder(&*host) {
                return;
            }
            let Some(p) = player_pos(&*host) else { return };
            let d = ((p[0] - t[0] as f64 - 0.5).powi(2)
                + (p[1] - t[1] as f64).powi(2)
                + (p[2] - t[2] as f64 - 0.5).powi(2))
            .sqrt();
            let done = match chest_target(mode) {
                Some(_) => d < 2.5,
                None => !matches(&*host, mode, t),
            };
            if done {
                s.target = None;
                overlay(host, format!("¡{name}: has llegado!"));
            } else {
                overlay(host, format!("{name}: {d:.0} bloques"));
            }
        }
    }

    pub fn render(&self, host: &dyn ClientHost, event: &mut SubmitCustomGeometryEvent<'_>) {
        if !holding_finder(host) {
            return;
        }
        let s = self.0.lock().unwrap();
        let (Some(t), Some(p)) = (s.target, player_pos(host)) else { return };
        let color = mode_color(s.mode);
        let to = [t[0] as f64 + 0.5, t[1] as f64 + 0.5, t[2] as f64 + 0.5];
        // Empieza un poco delante del jugador, a la altura del pecho, para que se vea la guía.
        let chest = [p[0], p[1] + 1.1, p[2]];
        let dir = [to[0] - chest[0], to[1] - chest[1], to[2] - chest[2]];
        let len = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt().max(0.001);
        let from = [chest[0] + dir[0] / len * 0.6, chest[1] + dir[1] / len * 0.6, chest[2] + dir[2] / len * 0.6];
        let mut lines = vec![WorldLine::new(from, to, color, LINE_WIDTH + 1.0, WorldDepth::ThroughWalls)];
        crate::xray::push_box(&mut lines, t, color);
        let _ = event.draw.lines(&lines);
    }
}
