//! Extras pequeños, cada uno con su interruptor en Settings:
//! - Durabilidad: la de lo que llevas en las manos, junto a la barra de objetos, y aviso antes de romperse.
//! - FPS dinámicos: menos FPS cuando el juego no está en primer plano (ahorra batería).
//! - Cámara libre (F6 o menú del Buscador): la cámara vuela sola; el jugador se queda quieto.
//! - Brillo máximo (servidor): visión nocturna sin partículas mientras esté activado.
//! - Puentes rápidos (servidor): agachado, con un bloque, clic al aire: pone el bloque bajo el borde.
use crate::config::*;
use crate::settings::{self, S};
use mod_api::{
    BlockKey, CameraType, ClientHost, EquipmentSlot, Flow, FramerateLimitEvent, Hand, HostSide,
    KeyRegistration, Registrar, RenderGuiPostEvent, RightClickItemEvent, ServerHost,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

static AIR_KEYS: std::sync::OnceLock<Vec<BlockKey>> = std::sync::OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let _ = AIR_KEYS.set(["minecraft:air", "minecraft:cave_air", "minecraft:void_air"].map(|id| r.block_key(id)).to_vec());
    r.register_key_mapping(
        KeyRegistration::new(FREECAM_KEY_ID, FREECAM_DEFAULT_KEY).label("key.horizon_utilities.freecam"),
    );
}

// ---------------------------------------------------------------- Durabilidad

/// Último aviso dado, por mano, para no repetirlo cada tick.
static WARNED: Mutex<[bool; 2]> = Mutex::new([false; 2]);

/// Durabilidad restante y máxima de lo que lleva el jugador en cada mano.
fn durabilities(host: &dyn ClientHost) -> [Option<(u32, u32)>; 2] {
    let Some(player) = host.local_player() else { return [None, None] };
    [EquipmentSlot::MainHand, EquipmentSlot::OffHand].map(|slot| {
        let stack = crate::compat::held_stack(host, player, slot)?;
        let max = host.max_damage(stack.item()).filter(|m| *m > 0)?;
        Some((max.saturating_sub(stack.damage()), max))
    })
}

/// Avisa (una vez) cuando una herramienta está por romperse.
pub fn durability_tick(host: &mut dyn ClientHost) {
    if !settings::on(&*host, S::Durability) {
        return;
    }
    let now = durabilities(&*host);
    let mut warned = WARNED.lock().unwrap();
    for (hand, d) in now.iter().enumerate() {
        let low = d.is_some_and(|(left, max)| left * 100 <= max * DURABILITY_WARN_PERCENT);
        if low && !warned[hand] {
            let left = d.map_or(0, |(l, _)| l);
            let which = if hand == 0 { "La herramienta" } else { "Lo de la otra mano" };
            crate::util::overlay(host, format!("¡{which} está por romperse! Quedan {left} usos"));
        }
        warned[hand] = low;
    }
}

/// Texto "123/250" junto a la barra de objetos, verde → amarillo → rojo.
pub fn durability_hud(host: &dyn ClientHost, event: &mut RenderGuiPostEvent<'_>) {
    if !settings::on(host, S::Durability) || !host.playing() {
        return;
    }
    let [w, h] = event.draw.size();
    let mut y = h - 19.0;
    for (left, max) in durabilities(host).into_iter().flatten() {
        let p = left * 100 / max.max(1);
        let color = match p {
            0..=10 => 0xffff5555,
            11..=35 => 0xffffcc33,
            _ => 0xff55ff55,
        };
        event.draw.text(&format!("{left}/{max}"), [w / 2.0 + 96.0, y], color, true);
        y -= 10.0;
    }
}

// ---------------------------------------------------------------- FPS dinámicos

pub fn framerate_limit(host: &dyn ClientHost, event: &mut FramerateLimitEvent) {
    if !settings::on(host, S::DynamicFps) {
        return;
    }
    let cap = if event.minimized {
        FPS_MINIMIZED
    } else if !event.focused {
        FPS_UNFOCUSED
    } else {
        return;
    };
    if event.limit <= 0 || event.limit > cap {
        event.limit = cap;
    }
}

// ---------------------------------------------------------------- Cámara libre

static FREECAM_TOGGLE: AtomicBool = AtomicBool::new(false);

pub fn request_freecam() {
    FREECAM_TOGGLE.store(true, Ordering::Relaxed);
}

#[derive(Default)]
struct Cam {
    active: bool,
    pos: [f64; 3],
    prev: [f64; 3],
    yaw: f32,
    pitch: f32,
    /// Entrada de movimiento de este tick: [izquierda, adelante, arriba].
    input: [f32; 3],
    saved_view: Option<CameraType>,
}

static CAM: Mutex<Option<Cam>> = Mutex::new(None);

fn with_cam<R>(f: impl FnOnce(&mut Cam) -> R) -> R {
    let mut guard = CAM.lock().unwrap();
    f(guard.get_or_insert_with(Cam::default))
}

/// Hook `input_key`: F6 (cambiable en Controles).
pub fn on_key(host: &dyn ClientHost, key: &str, modifiers: u32, pressed: bool) {
    if pressed
        && host.playing()
        && crate::compat::is_key(host, FREECAM_KEY_ID, FREECAM_DEFAULT_KEY, key, modifiers)
    {
        request_freecam();
    }
}

/// Activa/desactiva y mueve la cámara (20 veces por segundo).
pub fn freecam_tick(host: &mut dyn ClientHost) {
    let toggle = FREECAM_TOGGLE.swap(false, Ordering::Relaxed);
    let player = host.local_player();
    with_cam(|c| {
        if toggle || (c.active && player.is_none()) {
            if !c.active {
                let Some(p) = player else { return };
                let Some(eye) = p.entity().eye_position(&*host) else { return };
                let [yaw, pitch] = p.entity().rotation(&*host).unwrap_or([0.0, 0.0]);
                *c = Cam { active: true, pos: eye, prev: eye, yaw, pitch, ..Cam::default() };
                // En tercera persona se ve al jugador desde la cámara libre.
                c.saved_view = Some(host.camera_type());
                host.set_camera_type(CameraType::ThirdPersonBack);
                crate::util::overlay(host, "Cámara libre activada");
            } else {
                c.active = false;
                host.set_camera_type(c.saved_view.take().unwrap_or(CameraType::FirstPerson));
                crate::util::overlay(host, "Cámara libre desactivada");
            }
        }
        if !c.active {
            return;
        }
        // Moverse hacia donde mira la cámara (en horizontal) y subir/bajar con saltar/agacharse.
        let [left, fwd, up] = c.input.map(f64::from);
        let yaw = f64::from(c.yaw).to_radians();
        let (sin, cos) = yaw.sin_cos();
        let s = FREECAM_SPEED;
        c.prev = c.pos;
        c.pos[0] += (left * cos - fwd * sin) * s;
        c.pos[1] += up * s;
        c.pos[2] += (fwd * cos + left * sin) * s;
    });
}

/// Con la cámara libre activa, la entrada de movimiento del jugador (`left` y `forward` de -1 a 1,
/// saltar y agacharse) mueve la cámara. Devuelve true si la ha tomado: quien llama deja quieto al jugador.
pub fn freecam_input(left: f32, forward: f32, jump: bool, sneak: bool) -> bool {
    with_cam(|c| {
        if c.active {
            c.input = [left, forward, (jump as i32 - sneak as i32) as f32];
        }
        c.active
    })
}

/// Girar con el ratón o el dedo (`dx`, `dy` como los da el juego) gira la cámara, no al jugador.
/// Devuelve true si lo ha tomado.
pub fn freecam_turn(dx: f64, dy: f64) -> bool {
    with_cam(|c| {
        if c.active {
            c.yaw += (dx * 0.15) as f32;
            c.pitch = (c.pitch + (dy * 0.15) as f32).clamp(-90.0, 90.0);
        }
        c.active
    })
}

/// Posición (interpolada en el fotograma) y ángulos de la cámara libre, si está activa.
pub fn freecam_pose(partial: f32) -> Option<([f64; 3], f32, f32)> {
    with_cam(|c| {
        c.active.then(|| {
            let t = f64::from(partial.clamp(0.0, 1.0));
            let p: [f64; 3] = std::array::from_fn(|i| c.prev[i] + (c.pos[i] - c.prev[i]) * t);
            (p, c.yaw, c.pitch)
        })
    })
}

pub fn freecam_clear() {
    with_cam(|c| c.active = false);
}

// ---------------------------------------------------------------- Brillo máximo (servidor)

static GAMMA_WAS_ON: AtomicBool = AtomicBool::new(false);

/// Cada 2 s mientras esté activo: visión nocturna infinita sin partículas. Al apagarlo, se quita.
static GAMMA_TICKS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub fn gamma_tick(host: &mut dyn ServerHost) {
    let tick = GAMMA_TICKS.fetch_add(1, Ordering::Relaxed);
    let on = settings::on(&*host, S::Gamma);
    let was = GAMMA_WAS_ON.swap(on, Ordering::Relaxed);
    if on && (!was || tick % 40 == 0) {
        let _ = host
            .commands()
            .run_command("effect give @a minecraft:night_vision infinite 0 true");
    } else if !on && was {
        let _ = host.commands().run_command("effect clear @a minecraft:night_vision");
    }
}

// ---------------------------------------------------------------- Puentes rápidos (servidor)

/// Agachado, con un bloque en la mano y clic derecho al aire: coloca el bloque bajo tus pies
/// (si hay hueco) o justo delante, en el borde por el que avanzas. Gasta el bloque como siempre.
pub fn bridging(host: HostSide<'_>, event: &mut RightClickItemEvent<'_>) -> Flow {
    let HostSide::Server(host) = host else { return Flow::Continue };
    if event.cancelled || !settings::on(&*host, S::Bridging) {
        return Flow::Continue;
    }
    let click = event.click;
    let Some(player) = host.player(click.player) else { return Flow::Continue };
    if !player.entity().is_shift_key_down(&*host).unwrap_or(false) {
        return Flow::Continue;
    }
    let item = click.stack.item();
    let Some(block) = host.item_block(item) else { return Flow::Continue };
    let Some(state) = host.block_state_default(block) else { return Flow::Continue };
    let (Some(level), Some(pos), Some([yaw, _])) = (
        player.level(&*host),
        player.entity().position(&*host),
        player.entity().rotation(&*host),
    ) else {
        return Flow::Continue;
    };
    let feet = [pos[0].floor() as i32, pos[1].floor() as i32 - 1, pos[2].floor() as i32];
    // Hacia dónde mira, redondeado a uno de los 4 lados.
    let r = f64::from(yaw).to_radians();
    let (dx, dz) = (-r.sin(), r.cos());
    let step = if dx.abs() > dz.abs() { [dx.signum() as i32, 0] } else { [0, dz.signum() as i32] };
    let ahead = [feet[0] + step[0], feet[1], feet[2] + step[1]];
    let is_air = |p: [i32; 3]| {
        level
            .block_state(&*host, p)
            .is_some_and(|s| AIR_KEYS.get().is_some_and(|a| a.contains(&s.block())))
    };
    let target = if is_air(feet) {
        feet
    } else if is_air(ahead) {
        ahead
    } else {
        return Flow::Continue;
    };
    if !crate::compat::place_block(host, player, level, target, state)
    {
        return Flow::Continue;
    }
    // Gastar un bloque (en creativo no).
    if !player.is_creative(&*host).unwrap_or(false) {
        let slot = match click.hand {
            Hand::Main => EquipmentSlot::MainHand,
            Hand::Off => EquipmentSlot::OffHand,
        };
        let mut stack = click.stack.clone();
        let count = stack.count();
        let left = if count > 1 && stack.set_count(count - 1).is_ok() { Some(stack) } else { None };
        if let Some(living) = host.living(player.entity()) {
            let _ = living.set_equipment(host, slot, left);
        }
    }
    event.cancelled = true;
    Flow::Cancel
}
