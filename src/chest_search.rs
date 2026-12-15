//! Búsqueda de objetos dentro de contenedores y marcos (servidor) para el Buscador (cliente).
//! El cliente pide un objetivo por red; el servidor revisa los chunks cargados alrededor del
//! jugador y responde con el más cercano. Solo la zona cargada: el mapa sin generar no existe aún.
use crate::config::*;
use mod_api::{
    BlockKey, ChunkRef, ClientHost, IPayloadContext, IPayloadHandler, ItemKey, PayloadBytes,
    PayloadHandleError, PayloadId, PlayerRef, Registrar, ServerHost, ITEMS,
};
use std::collections::HashSet;
use std::sync::{Arc, Mutex, OnceLock};

const CH_QUERY: &str = "horizon_utilities:chest_query";
const CH_RESULT: &str = "horizon_utilities:chest_result";

/// Una respuesta del servidor, para que el Buscador la recoja en su tick.
/// `kind`: 0 nada, 1 en un contenedor, 2 en un marco de objetos.
pub struct Hit {
    pub kind: i32,
    pub pos: [i32; 3],
    pub count: i32,
}
pub static LAST_RESULT: Mutex<Option<Hit>> = Mutex::new(None);

struct Keys {
    targets: Vec<ItemKey>,
    containers: Vec<BlockKey>,
}
static KEYS: OnceLock<Keys> = OnceLock::new();

fn encode(values: &[i32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}
fn decode(bytes: &[u8]) -> Vec<i32> {
    bytes.chunks_exact(4).map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect()
}
fn err(e: impl std::fmt::Debug) -> PayloadHandleError {
    PayloadHandleError::Failed(format!("{e:?}"))
}

pub fn register(r: &mut dyn Registrar) {
    let keys = Keys {
        targets: CHEST_TARGETS.iter().map(|(_, id)| r.item_key(id)).collect(),
        containers: CONTAINERS.iter().map(|id| r.block_key(id)).collect(),
    };
    let _ = KEYS.set(keys);
    let mut handlers = r.payload_handlers();
    let mut view = handlers.registrar("1").optional();
    view.play_to_server(PayloadId(CH_QUERY.into()), Arc::new(QueryHandler));
    view.play_to_client(PayloadId(CH_RESULT.into()), Some(Arc::new(ResultHandler)));
}

/// Cliente: pide al servidor buscar el objetivo `target` (índice de CHEST_TARGETS).
pub fn send_query(host: &mut dyn ClientHost, target: usize) -> bool {
    *LAST_RESULT.lock().unwrap() = None;
    host.send_payload_to_server(&PayloadId(CH_QUERY.into()), PayloadBytes(encode(&[target as i32])))
        .is_ok()
}

struct QueryHandler;
impl IPayloadHandler for QueryHandler {
    fn handle(&self, payload: PayloadBytes, cx: &mut dyn IPayloadContext) -> Result<(), PayloadHandleError> {
        let Some(&target) = decode(&payload.0).first() else { return Ok(()) };
        let player = cx.player().map_err(err)?;
        let host = cx.server_host().map_err(err)?;
        let hit = search(host, player, target);
        let _ = player.send_payload(
            host,
            &PayloadId(CH_RESULT.into()),
            PayloadBytes(encode(&[hit.kind, hit.pos[0], hit.pos[1], hit.pos[2], hit.count])),
        );
        Ok(())
    }
}

struct ResultHandler;
impl IPayloadHandler for ResultHandler {
    fn handle(&self, payload: PayloadBytes, _: &mut dyn IPayloadContext) -> Result<(), PayloadHandleError> {
        if let [kind, x, y, z, count] = decode(&payload.0)[..] {
            *LAST_RESULT.lock().unwrap() = Some(Hit { kind, pos: [x, y, z], count });
        }
        Ok(())
    }
}

fn search(host: &mut dyn ServerHost, player: PlayerRef, target: i32) -> Hit {
    let none = Hit { kind: 0, pos: [0; 3], count: 0 };
    let Some(keys) = KEYS.get() else { return none };
    let Ok(index) = usize::try_from(target) else { return none };
    let (Some(&item), Some(&(_, item_id))) = (keys.targets.get(index), CHEST_TARGETS.get(index)) else {
        return none;
    };
    let (Some(level), Some(p)) = (player.level(&*host), player.entity().position(&*host)) else {
        return none;
    };
    let center = [p[0].floor() as i32 >> 4, p[2].floor() as i32 >> 4];
    let dist2 = |b: [i32; 3]| {
        let d = [b[0] as f64 + 0.5 - p[0], b[1] as f64 + 0.5 - p[1], b[2] as f64 + 0.5 - p[2]];
        d[0] * d[0] + d[1] * d[1] + d[2] * d[2]
    };
    let mut best: Option<(f64, Hit)> = None;
    let mut consider = |kind: i32, pos: [i32; 3], count: i32| {
        let d = dist2(pos);
        if best.as_ref().is_none_or(|b| d < b.0) {
            best = Some((d, Hit { kind, pos, count }));
        }
    };

    // 1. Contenedores: solo se leen las secciones (16³) que pueden contener uno.
    let r = CHEST_RADIUS_CHUNKS;
    let mut boxes = Vec::new();
    for cx in center[0] - r..=center[0] + r {
        for cz in center[1] - r..=center[1] + r {
            let chunk = ChunkRef::new(level, [cx, cz]);
            let mut sections = HashSet::new();
            for &key in &keys.containers {
                // None: chunk sin cargar.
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
    }
    for pos in boxes {
        let Some(handler) = level.capability(host, &ITEMS, pos, None) else { continue };
        let mut count = 0u32;
        for i in 0..handler.size(host) {
            if handler.resource(host, i).is_some_and(|r| r.item() == item) {
                count += handler.amount(host, i);
            }
        }
        if count > 0 {
            consider(1, pos, count as i32);
        }
    }

    // 2. Marcos de objetos (los élitros del End están en uno): se preguntan con un comando
    //    vanilla, que devuelve la posición del marco más cercano que tenga el objeto.
    let dim = crate::util::dimension_of(&*host, player);
    let range = (r * 16) as f64;
    for frame in ITEM_FRAMES {
        let line = format!(
            "execute in {dim} positioned {} {} {} run data get entity @e[type={frame},limit=1,sort=nearest,distance=..{range},nbt={{Item:{{id:\"{item_id}\"}}}}] Pos",
            p[0], p[1], p[2]
        );
        let out = host.commands().run_command_with_output(&line);
        if let Some(pos) = out.feedback.iter().find_map(|l| parse_pos(l)) {
            consider(2, pos, 1);
        }
    }

    best.map_or(none, |(_, hit)| hit)
}

/// "... has the following entity data: [1.5d, 64.0d, -3.5d]" -> [1, 64, -4]
fn parse_pos(line: &str) -> Option<[i32; 3]> {
    let inner = line.get(line.rfind('[')? + 1..line.rfind(']')?)?;
    let v: Vec<f64> = inner
        .split(',')
        .filter_map(|n| n.trim().trim_end_matches(['d', 'D']).parse().ok())
        .collect();
    let [x, y, z] = v[..] else { return None };
    Some([x.floor() as i32, y.floor() as i32, z.floor() as i32])
}
