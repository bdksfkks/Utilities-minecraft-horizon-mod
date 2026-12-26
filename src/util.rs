use mod_api::{EquipmentSlot, Host, ItemKey, PlayerRef, ServerHost};

/// Nombre de la dimensión del jugador (las tres vanilla; las de otros mods caen en overworld).
pub fn dimension_of(host: &dyn ServerHost, player: PlayerRef) -> String {
    let current = player.level(host);
    ["minecraft:overworld", "minecraft:the_nether", "minecraft:the_end"]
        .into_iter()
        .find(|d| current.is_some() && host.level(d) == current)
        .unwrap_or("minecraft:overworld")
        .to_string()
}

/// Objetos en la mano principal y en la secundaria de un jugador.
pub fn hands(host: &dyn Host, player: PlayerRef) -> [Option<ItemKey>; 2] {
    [EquipmentSlot::MainHand, EquipmentSlot::OffHand].map(|slot| crate::compat::held_item(host, player, slot))
}

/// Mensaje sobre la barra de objetos (cliente).
pub fn overlay(host: &mut dyn mod_api::ClientHost, line: impl Into<String>) {
    crate::compat::overlay(host, line.into());
}
