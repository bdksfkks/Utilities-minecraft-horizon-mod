//! Cliente: el Buscador. Con él en la mano, clic derecho busca el objetivo más cercano y dibuja
//! una línea guía hasta él (a través de las paredes). Agachado + clic derecho cambia de objetivo.
//! Lee los bloques que tiene el cliente, así que funciona en cualquier dimensión.
use crate::config::*;
use mod_api::{
    BlockKey, ClientHost, Hand, Registrar, RenderLevelStage, RenderLevelStageEvent, Text,
    WorldDepth, WorldLine,
};
use std::sync::{Mutex, OnceLock};

static MODE_KEYS: OnceLock<Vec<Vec<BlockKey>>> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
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
}

#[derive(Default)]
pub struct Finder(Mutex<State>);

pub fn holding_finder(host: &dyn ClientHost) -> bool {
    [Hand::Main, Hand::Off]
        .into_iter()
        .any(|h| host.local_held_item_translation_key(h).as_deref() == Some(FINDER_ITEM_KEY))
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
    pub fn on_use(&self, host: &mut dyn ClientHost) -> bool {
        if !holding_finder(&*host) {
            return false;
        }
        let mut s = self.0.lock().unwrap();
        let sneaking = host
            .local_player()
            .and_then(|p| p.entity().is_shift_key_down(&*host))
            .unwrap_or(false);
        if sneaking {
            s.mode = (s.mode + 1) % mode_count();
            s.scan = None;
            s.target = None;
            s.waiting = false;
            let _ = host.show_action_bar(Text::literal(format!("Buscador: {}", mode_name(s.mode))));
        } else if let Some(i) = chest_target(s.mode) {
            s.target = None;
            s.waiting = crate::chest_search::send_query(host, i);
            let msg = if s.waiting {
                format!("Buscando {}...", mode_name(s.mode))
            } else {
                "Este servidor no tiene Horizon Utilities: no se pueden revisar cofres".to_string()
            };
            let _ = host.show_action_bar(Text::literal(msg));
        } else if let Some(p) = player_pos(&*host) {
            s.scan = Some(Scan { center: p.map(|a| a.floor() as i32), next_dy: 0, best: None });
            s.target = None;
            let _ = host.show_action_bar(Text::literal(format!("Buscando {}...", FINDER_MODES[s.mode].0)));
        }
        true
    }

    pub fn tick(&self, host: &mut dyn ClientHost) {
        let mut s = self.0.lock().unwrap();
        s.ticks = s.ticks.wrapping_add(1);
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
                let _ = host.show_action_bar(Text::literal(msg));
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
                    let _ = host.show_action_bar(Text::literal(msg));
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
                let _ = host.show_action_bar(Text::literal(format!("¡{name}: has llegado!")));
            } else {
                let _ = host.show_action_bar(Text::literal(format!("{name}: {d:.0} bloques")));
            }
        }
    }

    pub fn render(&self, host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
        if event.stage != RenderLevelStage::AfterLevel || !holding_finder(host) {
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
