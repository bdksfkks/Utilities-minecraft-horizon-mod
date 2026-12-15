use mod_api::{PlayerRef, ServerHost};

/// Nombre de la dimensión del jugador (las tres vanilla; las de otros mods caen en overworld).
pub fn dimension_of(host: &dyn ServerHost, player: PlayerRef) -> String {
    let current = player.level(host);
    ["minecraft:overworld", "minecraft:the_nether", "minecraft:the_end"]
        .into_iter()
        .find(|d| current.is_some() && host.level(d) == current)
        .unwrap_or("minecraft:overworld")
        .to_string()
}
