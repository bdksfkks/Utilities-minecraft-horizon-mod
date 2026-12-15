//! Ajustes del mod (constantes por ahora; ver TODO.md para pasarlos a la pantalla de ajustes).
pub const MOD_ID: &str = "horizon_utilities";

// ---- Picar vetas / talar árboles (agachado) ----
pub const VEIN_MAX: usize = 64;
pub const TREE_MAX: usize = 128;
pub const PICKAXES: &[&str] = &[
    "minecraft:wooden_pickaxe", "minecraft:stone_pickaxe", "minecraft:copper_pickaxe",
    "minecraft:iron_pickaxe", "minecraft:golden_pickaxe", "minecraft:diamond_pickaxe",
    "minecraft:netherite_pickaxe",
];
pub const AXES: &[&str] = &[
    "minecraft:wooden_axe", "minecraft:stone_axe", "minecraft:copper_axe", "minecraft:iron_axe",
    "minecraft:golden_axe", "minecraft:diamond_axe", "minecraft:netherite_axe",
];

// ---- Replantado: (cultivo, propiedad de madurez, semilla) ----
pub const CROPS: &[(&str, &str, &str)] = &[
    ("minecraft:wheat", "age=7", "minecraft:wheat_seeds"),
    ("minecraft:carrots", "age=7", "minecraft:carrot"),
    ("minecraft:potatoes", "age=7", "minecraft:potato"),
    ("minecraft:beetroots", "age=3", "minecraft:beetroot_seeds"),
    ("minecraft:nether_wart", "age=3", "minecraft:nether_wart"),
];

// ---- X-Ray (F4) ----
pub const XRAY_KEY_ID: &str = "xray";
pub const XRAY_DEFAULT_KEY: &str = "key.keyboard.f4";
pub const XRAY_RADIUS: i32 = 24;
pub const XRAY_LAYERS_PER_TICK: i32 = 4;
pub const XRAY_MAX_BOXES: usize = 300;
pub const LINE_WIDTH: f32 = 2.0;

// ---- Buscador ----
pub const FINDER_ITEM_KEY: &str = "item.horizon_utilities.buscador";
pub const FINDER_RADIUS: i32 = 48; // horizontal
pub const FINDER_RADIUS_Y: i32 = 48; // vertical
pub const FINDER_LAYERS_PER_TICK: i32 = 3;

/// Objetivos del Buscador: (nombre, bloques, color ARGB). Agachado + clic derecho cambia.
pub const FINDER_MODES: &[(&str, &[&str], u32)] = &[
    ("Diamante", &["minecraft:diamond_ore", "minecraft:deepslate_diamond_ore"], 0xff40_ffff),
    ("Hierro", &["minecraft:iron_ore", "minecraft:deepslate_iron_ore"], 0xffd8_af93),
    ("Oro", &["minecraft:gold_ore", "minecraft:deepslate_gold_ore", "minecraft:nether_gold_ore"], 0xffff_d700),
    ("Esmeralda", &["minecraft:emerald_ore", "minecraft:deepslate_emerald_ore"], 0xff20_ff40),
    ("Redstone", &["minecraft:redstone_ore", "minecraft:deepslate_redstone_ore"], 0xffff_2020),
    ("Lapislázuli", &["minecraft:lapis_ore", "minecraft:deepslate_lapis_ore"], 0xff20_40ff),
    ("Cobre", &["minecraft:copper_ore", "minecraft:deepslate_copper_ore"], 0xffe0_7040),
    ("Carbón", &["minecraft:coal_ore", "minecraft:deepslate_coal_ore"], 0xff60_6060),
    ("Cuarzo", &["minecraft:nether_quartz_ore"], 0xfff0_f0f0),
    ("Escombros ancestrales", &["minecraft:ancient_debris"], 0xff8b_4513),
    ("Cofres", &["minecraft:chest", "minecraft:trapped_chest", "minecraft:barrel"], 0xffc0_8040),
    ("Generadores de mobs", &["minecraft:spawner", "minecraft:trial_spawner"], 0xffa0_40ff),
];

/// Minerales del X-Ray y su color ARGB.
pub const ORES: &[(&str, u32)] = &[
    ("minecraft:coal_ore", 0xff40_4040), ("minecraft:deepslate_coal_ore", 0xff40_4040),
    ("minecraft:iron_ore", 0xffd8_af93), ("minecraft:deepslate_iron_ore", 0xffd8_af93),
    ("minecraft:copper_ore", 0xffe0_7040), ("minecraft:deepslate_copper_ore", 0xffe0_7040),
    ("minecraft:gold_ore", 0xffff_d700), ("minecraft:deepslate_gold_ore", 0xffff_d700),
    ("minecraft:nether_gold_ore", 0xffff_d700),
    ("minecraft:redstone_ore", 0xffff_2020), ("minecraft:deepslate_redstone_ore", 0xffff_2020),
    ("minecraft:lapis_ore", 0xff20_40ff), ("minecraft:deepslate_lapis_ore", 0xff20_40ff),
    ("minecraft:diamond_ore", 0xff40_ffff), ("minecraft:deepslate_diamond_ore", 0xff40_ffff),
    ("minecraft:emerald_ore", 0xff20_ff40), ("minecraft:deepslate_emerald_ore", 0xff20_ff40),
    ("minecraft:nether_quartz_ore", 0xfff0_f0f0), ("minecraft:ancient_debris", 0xff8b_4513),
];
