//! Lo único que cambia entre motores. Esta es la versión de Horizon (PC);
//! la de Starling (Sunrise) está en `../src/compat.rs`. El resto del código es el mismo.
use crate::config::MOD_ID;
use mod_api::{
    BlockDropsEvent, ClientHost, EquipmentSlot, Host, ItemKey, ItemStack, PlayerRef, Registrar, SettingSpec,
    Text,
};

pub type SettingId = &'static str;

pub fn register_setting(r: &mut dyn Registrar, key: &'static str, label: &str, default: bool) -> Option<SettingId> {
    r.register_setting(SettingSpec::toggle(key, label, default)).ok().map(|_| key)
}

/// Lo elegido por el jugador (None si nunca lo cambió: entonces vale el valor por defecto).
/// Se lee igual en el cliente y en el servidor.
pub fn setting_on(host: &dyn Host, id: &SettingId) -> Option<bool> {
    host.setting(MOD_ID, id).map(|v| v.trim() == "true")
}

/// Objeto que el jugador lleva en `slot`.
pub fn held_item(host: &dyn Host, player: PlayerRef, slot: EquipmentSlot) -> Option<ItemKey> {
    host.living(player.entity())?.equipment(host, slot).map(|s| s.item())
}

/// Mensaje sobre la barra de objetos.
pub fn overlay(host: &mut dyn ClientHost, line: String) {
    let _ = host.show_action_bar(Text::literal(line));
}

/// Pila que el jugador lleva en `slot` (con su daño, cantidad...).
pub fn held_stack(host: &dyn Host, player: PlayerRef, slot: EquipmentSlot) -> Option<ItemStack> {
    host.living(player.entity())?.equipment(host, slot)
}

/// ¿Es `key` la tecla `id` de este mod (cambiable en Controles)?
pub fn is_key(host: &dyn ClientHost, id: &str, _default: &str, key: &str, modifiers: u32) -> bool {
    host.key_mapping_matches(MOD_ID, id, key, modifiers)
}

/// Quita una unidad de `item` de lo que suelta el bloque (la semilla que se replanta).
pub fn take_one_drop(event: &mut BlockDropsEvent<'_>, item: ItemKey) {
    let Some(idx) = event.drops.iter().position(|d| d.stack.item() == item) else { return };
    let count = event.drops[idx].stack.count();
    if count <= 1 {
        event.drops.remove(idx);
    } else if event.drops[idx].stack.set_count(count - 1).is_ok() {
        event.drops[idx].pickup_delay = 10;
    }
}

/// En Horizon cada mod tiene una sola pantalla propia, con el id del mod.
pub fn open_menu(host: &mut dyn ClientHost) {
    host.mod_screen_open(MOD_ID);
}

pub fn menu_is_open(host: &dyn ClientHost) -> bool {
    host.mod_screen() == Some(MOD_ID)
}

/// Coloca `state` en `pos` como si lo pusiera el jugador. True si se puso.
pub fn place_block(
    host: &mut dyn mod_api::ServerHost,
    player: PlayerRef,
    level: mod_api::LevelRef,
    pos: [i32; 3],
    state: mod_api::BlockState,
) -> bool {
    player.place_block(host, level, pos, state, true).is_ok()
}
