//! Ajustes del mod (constantes por ahora; ver TODO.md para pasarlos a la pantalla de ajustes).
pub const MOD_ID: &str = "horizon_utilities";

// Homes / TPA
pub const MAX_HOMES: usize = 5;
pub const DEFAULT_HOME: &str = "casa";
pub const TPA_TIMEOUT_TICKS: u32 = 20 * 60; // 60 s

// X-Ray
pub const XRAY_KEY_ID: &str = "xray";
pub const XRAY_DEFAULT_KEY: &str = "key.keyboard.f4";
pub const XRAY_RADIUS: i32 = 24; // bloques en cada eje
pub const XRAY_LAYERS_PER_TICK: i32 = 4; // capas Y escaneadas por tick (escaneo incremental)
pub const XRAY_MAX_BOXES: usize = 300; // 12 líneas por caja; deja margen al límite por vista
pub const XRAY_LINE_WIDTH: f32 = 2.0;

/// Minerales detectados y su color ARGB.
pub const ORES: &[(&str, u32)] = &[
    ("minecraft:coal_ore", 0xff40_4040),
    ("minecraft:deepslate_coal_ore", 0xff40_4040),
    ("minecraft:iron_ore", 0xffd8_af93),
    ("minecraft:deepslate_iron_ore", 0xffd8_af93),
    ("minecraft:copper_ore", 0xffe0_7040),
    ("minecraft:deepslate_copper_ore", 0xffe0_7040),
    ("minecraft:gold_ore", 0xffff_d700),
    ("minecraft:deepslate_gold_ore", 0xffff_d700),
    ("minecraft:nether_gold_ore", 0xffff_d700),
    ("minecraft:redstone_ore", 0xffff_2020),
    ("minecraft:deepslate_redstone_ore", 0xffff_2020),
    ("minecraft:lapis_ore", 0xff20_40ff),
    ("minecraft:deepslate_lapis_ore", 0xff20_40ff),
    ("minecraft:diamond_ore", 0xff40_ffff),
    ("minecraft:deepslate_diamond_ore", 0xff40_ffff),
    ("minecraft:emerald_ore", 0xff20_ff40),
    ("minecraft:deepslate_emerald_ore", 0xff20_ff40),
    ("minecraft:nether_quartz_ore", 0xfff0_f0f0),
    ("minecraft:ancient_debris", 0xff8b_4513),
];
