//! Ajustes en Opciones > Mods > Settings: cada función se puede activar o desactivar.
//! En el móvil no hay F4: el X-Ray se enciende desde aquí (o con una tecla si tienes teclado).
use crate::compat::{self, SettingId};
use mod_api::{Host, Registrar};
use std::sync::OnceLock;

#[derive(Clone, Copy)]
pub enum S {
    XRay = 0,
    VeinMiner,
    TreeFeller,
    Replant,
    DeathMarker,
    Gamma,
    Durability,
    DynamicFps,
    Bridging,
}

const SPECS: &[(&str, &str, bool)] = &[
    ("xray", "X-Ray (minerales a través de las paredes)", false),
    ("vein_miner", "Picar vetas enteras (agachado + pico)", true),
    ("tree_feller", "Talar árboles enteros (agachado + hacha)", true),
    ("replant", "Replantar cultivos al cosechar", true),
    ("death_marker", "Marcar el punto de muerte", true),
    ("gamma", "Brillo máximo (visión nocturna sin partículas)", false),
    ("durability", "Durabilidad de la herramienta en pantalla", true),
    ("dynamic_fps", "Bajar los FPS en segundo plano (ahorra batería)", true),
    ("bridging", "Puentes rápidos (agachado + bloque + clic al aire)", true),
];

static KEYS: OnceLock<Vec<Option<SettingId>>> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let keys = SPECS
        .iter()
        .map(|(key, label, default)| compat::register_setting(r, key, label, *default))
        .collect();
    let _ = KEYS.set(keys);
}

/// Valor actual de un ajuste (su valor por defecto si no se puede leer).
pub fn on(host: &dyn Host, s: S) -> bool {
    let i = s as usize;
    KEYS.get()
        .and_then(|k| k[i].as_ref())
        .and_then(|key| compat::setting_on(host, key))
        .unwrap_or(SPECS[i].2)
}
