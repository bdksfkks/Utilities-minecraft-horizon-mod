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
/// Cámara libre: tecla F6 por defecto (también en el menú del Buscador).
pub const FREECAM_KEY_ID: &str = "freecam";
pub const FREECAM_DEFAULT_KEY: &str = "key.keyboard.f6";
/// Bloques por tick que avanza la cámara libre.
pub const FREECAM_SPEED: f64 = 0.6;
/// FPS en segundo plano (sin foco) y minimizado.
pub const FPS_UNFOCUSED: i32 = 10;
pub const FPS_MINIMIZED: i32 = 1;
/// Aviso de durabilidad: cuando queda este porcentaje o menos.
pub const DURABILITY_WARN_PERCENT: u32 = 10;
pub const XRAY_RADIUS: i32 = 24;
pub const XRAY_LAYERS_PER_TICK: i32 = 4;
pub const XRAY_MAX_BOXES: usize = 300;
pub const LINE_WIDTH: f32 = 2.0;

// ---- Buscador ----
pub const FINDER_ITEM_ID: &str = "horizon_utilities:buscador";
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

// ---- Buscador: contenido de cofres (lo busca el servidor en la zona cargada) ----
pub const CHEST_RADIUS_CHUNKS: i32 = 12;
/// Qué buscar dentro de cofres, barriles, cajas de shulker y marcos de objetos.
pub const CHEST_TARGETS: &[(&str, &str)] = &[
    ("Élitros", "minecraft:elytra"),
    ("Diamantes", "minecraft:diamond"),
    ("Manzana de oro encantada", "minecraft:enchanted_golden_apple"),
    ("Tótem de la inmortalidad", "minecraft:totem_of_undying"),
    ("Plantilla de netherite", "minecraft:netherite_upgrade_smithing_template"),
    ("Lingote de netherite", "minecraft:netherite_ingot"),
    ("Libro encantado", "minecraft:enchanted_book"),
    ("Silla de montar", "minecraft:saddle"),
    ("Esmeraldas", "minecraft:emerald"),
];
pub const CONTAINERS: &[&str] = &[
    "minecraft:chest", "minecraft:trapped_chest", "minecraft:barrel", "minecraft:shulker_box",
    "minecraft:white_shulker_box", "minecraft:orange_shulker_box", "minecraft:magenta_shulker_box",
    "minecraft:light_blue_shulker_box", "minecraft:yellow_shulker_box", "minecraft:lime_shulker_box",
    "minecraft:pink_shulker_box", "minecraft:gray_shulker_box", "minecraft:light_gray_shulker_box",
    "minecraft:cyan_shulker_box", "minecraft:purple_shulker_box", "minecraft:blue_shulker_box",
    "minecraft:brown_shulker_box", "minecraft:green_shulker_box", "minecraft:red_shulker_box",
    "minecraft:black_shulker_box",
];
pub const ITEM_FRAMES: &[&str] = &["minecraft:item_frame", "minecraft:glow_item_frame"];
pub const CHEST_COLOR: u32 = 0xffff_b000;

// ---- X-Ray: bloques que se vuelven transparentes y bordes de las caras expuestas ----
/// Bloques "de relleno" que el X-Ray deja de dibujar (los minerales y lo demás se siguen viendo).
pub const XRAY_HIDDEN: &[&str] = &[
    "minecraft:stone", "minecraft:deepslate", "minecraft:granite", "minecraft:diorite",
    "minecraft:andesite", "minecraft:tuff", "minecraft:calcite", "minecraft:dirt",
    "minecraft:coarse_dirt", "minecraft:rooted_dirt", "minecraft:gravel", "minecraft:clay",
    "minecraft:sandstone", "minecraft:smooth_basalt", "minecraft:netherrack", "minecraft:basalt",
    "minecraft:blackstone", "minecraft:soul_soil", "minecraft:end_stone", "minecraft:dripstone_block",
];
/// Bloques "vacíos": una cara de piedra junto a uno de estos está expuesta (suelo, pared o techo de una cueva).
pub const XRAY_OPEN: &[&str] = &[
    "minecraft:air", "minecraft:cave_air", "minecraft:void_air", "minecraft:water", "minecraft:lava",
];
/// Radio en el que se marcan los bordes de la piedra expuesta (alrededor del jugador).
pub const XRAY_SURFACE_RADIUS: i32 = 10;
pub const XRAY_MAX_FACES: usize = 1500;
pub const XRAY_SURFACE_COLOR: u32 = 0xa0ff_ffff;
