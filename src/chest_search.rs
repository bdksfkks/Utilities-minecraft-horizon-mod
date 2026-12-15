//! Búsqueda de objetos dentro de contenedores y marcos (servidor) para el Buscador (cliente).
//! El cliente pide un objetivo por red; el servidor revisa los chunks cargados alrededor del
//! jugador y responde con el más cercano. Solo la zona cargada: el mapa sin generar no existe aún.
use crate::config::*;
use mod_api::{
    BlockKey, EntityTypeKey, IPayloadContext, ItemKey, PayloadCodec, PayloadId, PlayerRef,
    Registrar, ServerHost, ToClient, ToServer, VarInt, ITEMS,
};
use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

#[derive(PayloadCodec)]
pub struct ChestQuery {
    pub target: VarInt,
}

#[derive(PayloadCodec)]
pub struct ChestResult {
    /// 0: nada; 1: en un contenedor; 2: en un marco de objetos.
    pub kind: VarInt,
    pub x: VarInt,
    pub y: VarInt,
    pub z: VarInt,
    pub count: VarInt,
}

/// Una respuesta del servidor, para que el Buscador la recoja en su tick.
pub struct Hit {
    pub kind: i32,
    pub pos: [i32; 3],
    pub count: i32,
}
pub static LAST_RESULT: Mutex<Option<Hit>> = Mutex::new(None);

struct Keys {
    targets: Vec<ItemKey>,
    containers: Vec<BlockKey>,
    frames: Vec<EntityTypeKey>,
}
static KEYS: OnceLock<Keys> = OnceLock::new();
static QUERY: OnceLock<ToServer<ChestQuery>> = OnceLock::new();
static REPLY: OnceLock<ToClient<ChestResult>> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let keys = Keys {
        targets: CHEST_TARGETS.iter().map(|(_, id)| r.item_key(id)).collect(),
        containers: CONTAINERS.iter().map(|id| r.block_key(id)).collect(),
        frames: ITEM_FRAMES.iter().map(|id| r.entity_type_key(id)).collect(),
    };
    let _ = KEYS.set(keys);

    let mut payloads = r.payload_handlers();
    let mut view = payloads.registrar("1");
    let query = view.play_to_server_typed::<ChestQuery>(
        PayloadId("horizon_utilities:chest_query".into()),
        |value, cx| {
            let target = value.target.0;
            let player = cx.player().map_err(|e| format!("{e:?}"))?;
            let result = {
                let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
                search(host, player, target)
            };
            REPLY.get().ok_or("sin token")?.reply(cx, &result).map(drop).map_err(|e| format!("{e:?}"))
        },
    );
    let reply = view.play_to_client_typed::<ChestResult>(
        PayloadId("horizon_utilities:chest_result".into()),
        |value, _: &mut dyn IPayloadContext| {
            *LAST_RESULT.lock().unwrap() = Some(Hit {
                kind: value.kind.0,
                pos: [value.x.0, value.y.0, value.z.0],
                count: value.count.0,
            });
            Ok(())
        },
    );
    let _ = QUERY.set(query);
    let _ = REPLY.set(reply);
}

/// Cliente: pide al servidor buscar el objetivo `target` (índice de CHEST_TARGETS).
pub fn send_query(host: &mut dyn mod_api::ClientHost, target: usize) -> bool {
    *LAST_RESULT.lock().unwrap() = None;
    QUERY
        .get()
        .is_some_and(|q| q.send(host, &ChestQuery { target: VarInt(target as i32) }).is_ok())
}

/// Id del objeto que muestra un marco, leído de sus datos (`Item.id`).
fn frame_item_id(host: &mut dyn ServerHost, frame: mod_api::EntityRef) -> Option<String> {
    let nbt = frame.nbt(host)?;
    let mod_api::Tag::Compound(item) = nbt.get(&"Item".into())? else { return None };
    let mod_api::Tag::String(id) = item.get(&"id".into())? else { return None };
    Some(id.to_string_lossy())
}

fn search(host: &mut dyn ServerHost, player: PlayerRef, target: i32) -> ChestResult {
    let none = ChestResult { kind: VarInt(0), x: VarInt(0), y: VarInt(0), z: VarInt(0), count: VarInt(0) };
    let Some(keys) = KEYS.get() else { return none };
    let Some(&item) = usize::try_from(target).ok().and_then(|i| keys.targets.get(i)) else { return none };
    let item_id = CHEST_TARGETS[target as usize].1;
    let (Some(level), Some(p)) = (player.level(&*host), player.entity().position(&*host)) else {
        return none;
    };
    let center = [p[0].floor() as i32 >> 4, p[2].floor() as i32 >> 4];
    let dist2 = |b: [i32; 3]| {
        let d = [b[0] as f64 + 0.5 - p[0], b[1] as f64 + 0.5 - p[1], b[2] as f64 + 0.5 - p[2]];
        d[0] * d[0] + d[1] * d[1] + d[2] * d[2]
    };
    // (distancia², tipo, posición, cantidad)
    let mut best: Option<(f64, i32, [i32; 3], u32)> = None;
    let mut consider = |kind: i32, pos: [i32; 3], count: u32| {
        let d = dist2(pos);
        if best.is_none_or(|b| d < b.0) {
            best = Some((d, kind, pos, count));
        }
    };

    // 1. Contenedores: solo se leen las secciones que pueden contener un contenedor.
    let chunks = level.loaded_chunks(&*host).unwrap_or_default();
    let mut boxes = Vec::new();
    for chunk in chunks {
        let [cx, cz] = chunk.pos();
        if (cx - center[0]).abs() > CHEST_RADIUS_CHUNKS || (cz - center[1]).abs() > CHEST_RADIUS_CHUNKS {
            continue;
        }
        let mut sections = HashSet::new();
        for &key in &keys.containers {
            sections.extend(chunk.sections_with_block(&*host, key).unwrap_or_default());
        }
        for sy in sections {
            for dx in 0..16 {
                for dy in 0..16 {
                    for dz in 0..16 {
                        let pos = [cx * 16 + dx, sy * 16 + dy, cz * 16 + dz];
                        if level
                            .block_state(&*host, pos)
                            .is_some_and(|s| keys.containers.contains(&s.block()))
                        {
                            boxes.push(pos);
                        }
                    }
                }
            }
        }
    }
    for pos in boxes {
        let Some(handler) = level.capability(host, &ITEMS, pos, None) else { continue };
        let mut count = 0;
        for i in 0..handler.size(host) {
            if handler.resource(host, i).is_some_and(|r| r.item() == item) {
                count += handler.amount(host, i);
            }
        }
        if count > 0 {
            consider(1, pos, count);
        }
    }

    // 2. Marcos de objetos (los élitros del End están en uno).
    for entity in level.all_entities(&*host).unwrap_or_default() {
        let is_frame = entity.kind(&*host).is_some_and(|k| keys.frames.contains(&k));
        if !is_frame || frame_item_id(host, entity).as_deref() != Some(item_id) {
            continue;
        }
        if let Some(e) = entity.position(&*host) {
            let pos = [e[0].floor() as i32, e[1].floor() as i32, e[2].floor() as i32];
            if ((pos[0] >> 4) - center[0]).abs() <= CHEST_RADIUS_CHUNKS
                && ((pos[2] >> 4) - center[1]).abs() <= CHEST_RADIUS_CHUNKS
            {
                consider(2, pos, 1);
            }
        }
    }

    match best {
        Some((_, kind, [x, y, z], count)) => ChestResult {
            kind: VarInt(kind),
            x: VarInt(x),
            y: VarInt(y),
            z: VarInt(z),
            count: VarInt(count as i32),
        },
        None => none,
    }
}
