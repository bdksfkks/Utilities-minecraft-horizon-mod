//! Lo único que cambia entre motores. Esta es la versión de Starling (Sunrise);
//! la de Horizon (PC) está en `horizon/src/compat.rs`. El resto del código es el mismo.
use crate::config::MOD_ID;
use mod_api::{
    BlockDropsEvent, ClientHost, EquipmentSlot, Host, ItemDrop, ItemKey, ItemStack, PlayerRef, Registrar,
    SettingKey, SettingSpec, Text,
};

pub type SettingId = SettingKey;

pub fn register_setting(r: &mut dyn Registrar, key: &'static str, label: &str, default: bool) -> Option<SettingId> {
    r.register_setting(SettingSpec::toggle(key, label, default)).ok()
}

pub fn setting_on(host: &dyn Host, id: &SettingId) -> Option<bool> {
    host.setting_bool(*id).ok()
}

/// Objeto que el jugador lleva en `slot`.
pub fn held_item(host: &dyn Host, player: PlayerRef, slot: EquipmentSlot) -> Option<ItemKey> {
    let living = host.living(player.entity())?;
    living.with_equipment(host, slot, |s| s.project()).flatten().map(|s| s.item())
}

/// Mensaje sobre la barra de objetos.
pub fn overlay(host: &mut dyn ClientHost, line: String) {
    let _ = host.set_overlay_message(Text::literal(line), false);
}

/// Pila que el jugador lleva en `slot` (con su daño, cantidad...).
pub fn held_stack(host: &dyn Host, player: PlayerRef, slot: EquipmentSlot) -> Option<ItemStack> {
    host.living(player.entity())?.with_equipment(host, slot, |s| s.project()).flatten()
}

/// ¿Es `key` la tecla `id` de este mod (`default` si el jugador no la cambió en Controles)?
pub fn is_key(host: &dyn ClientHost, id: &str, default: &str, key: &str, _modifiers: u32) -> bool {
    let bound = host
        .mod_key_mapping(MOD_ID, id)
        .ok()
        .and_then(|m| m.binding(host).ok())
        .map(|(k, _)| k.to_string());
    key == bound.as_deref().unwrap_or(default)
}

/// Quita una unidad de `item` de lo que suelta el bloque (la semilla que se replanta).
pub fn take_one_drop(event: &mut BlockDropsEvent<'_>, item: ItemKey) {
    let found = event.drops.iter().enumerate().find_map(|(i, d)| {
        let stack = d.stack()?.project()?;
        (stack.item() == item).then(|| (i, stack, d.position(), d.delta_movement()))
    });
    if let Some((idx, mut stack, position, velocity)) = found {
        let count = stack.count();
        if count <= 1 {
            event.drops.remove(idx);
        } else if stack.set_count(count - 1).is_ok() {
            let _ = event.drops.replace(idx, ItemDrop::new(stack, position, velocity, 10));
        }
    }
}

/// Pantalla del menú del Buscador.
const MENU_ID: &str = "horizon_utilities_buscador";

pub fn open_menu(host: &mut dyn ClientHost) {
    host.mod_screen_open(MENU_ID);
}

pub fn menu_is_open(host: &dyn ClientHost) -> bool {
    host.mod_screen() == Some(MENU_ID)
}

/// Coloca `state` en `pos` como si lo pusiera el jugador. True si se puso.
pub fn place_block(
    host: &mut dyn mod_api::ServerHost,
    player: PlayerRef,
    level: mod_api::LevelRef,
    pos: [i32; 3],
    state: mod_api::BlockState,
) -> bool {
    player.place_block(host, level, pos, state, mod_api::BlockFace::Up, true).is_ok()
}
