//! Servidor: picar vetas y talar árboles enteros (agachado con la herramienta adecuada) y
//! replantado automático de cultivos maduros. Sin comandos: todo ocurre al romper bloques.
use crate::config::*;
use mod_api::{BlockDropsEvent, BreakBlockEvent, Flow, ItemDrop, ItemKey, PlayerRef, Registrar, ServerHost};
use std::collections::{HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

struct Keys {
    pickaxes: Vec<ItemKey>,
    axes: Vec<ItemKey>,
    seeds: Vec<ItemKey>, // en el mismo orden que CROPS
}
static KEYS: OnceLock<Keys> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let mut keys = |ids: &mut dyn Iterator<Item = &str>| ids.map(|id| r.item_key(id)).collect();
    let k = Keys {
        pickaxes: keys(&mut PICKAXES.iter().copied()),
        axes: keys(&mut AXES.iter().copied()),
        seeds: keys(&mut CROPS.iter().map(|c| c.2)),
    };
    let _ = KEYS.set(k);
}

#[derive(Default)]
pub struct Mining {
    /// Evita que nuestras propias roturas vuelvan a disparar la veta.
    busy: AtomicBool,
    /// Replantados pendientes: (posición, índice en CROPS, jugador).
    replant: Mutex<Vec<([i32; 3], usize, PlayerRef)>>,
}

/// Nombre del bloque sin propiedades: "minecraft:oak_log".
fn block_name(host: &dyn ServerHost, state: mod_api::BlockState) -> Option<(String, String)> {
    let full = host.block_state_string(state)?;
    let name = full.split('[').next().unwrap_or(&full).to_string();
    Some((name, full))
}

fn held_item(host: &dyn ServerHost, player: PlayerRef) -> Option<ItemKey> {
    crate::util::hands(host, player)[0]
}

/// Las menas profundas cuentan como la misma veta: "deepslate_iron_ore" == "iron_ore".
fn ore_family(name: &str) -> String {
    name.replace("deepslate_", "")
}

impl Mining {
    pub fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        if self.busy.load(Ordering::Relaxed) {
            return Flow::Continue;
        }
        let Some(player) = host.players().acting_player() else { return Flow::Continue };
        let Some((name, full)) = block_name(&*host, event.state) else { return Flow::Continue };

        // Replantado: cultivo maduro -> se replanta en el siguiente tick.
        let replant_on = crate::settings::on(&*host, crate::settings::S::Replant);
        if !replant_on {
        } else if let Some(i) = CROPS.iter().position(|(c, age, _)| name == *c && full.contains(age)) {
            self.replant.lock().unwrap().push((event.pos, i, player));
            return Flow::Continue;
        }

        let sneaking = player.entity().is_shift_key_down(&*host).unwrap_or(false);
        let (Some(keys), Some(tool)) = (KEYS.get(), held_item(&*host, player)) else {
            return Flow::Continue;
        };
        if !sneaking {
            return Flow::Continue;
        }
        let is_ore = name.ends_with("_ore") || name == "minecraft:ancient_debris";
        let is_log = name.ends_with("_log") || name.ends_with("_stem");
        let veins = crate::settings::on(&*host, crate::settings::S::VeinMiner);
        let trees = crate::settings::on(&*host, crate::settings::S::TreeFeller);
        let (max, family) = if veins && is_ore && keys.pickaxes.contains(&tool) {
            (VEIN_MAX, ore_family(&name))
        } else if trees && is_log && keys.axes.contains(&tool) {
            (TREE_MAX, name.clone())
        } else {
            return Flow::Continue;
        };
        let Some(level) = player.level(&*host) else { return Flow::Continue };

        // Búsqueda en anchura por los 26 vecinos (incluye diagonales).
        let mut seen = HashSet::from([event.pos]);
        let mut queue = VecDeque::from([event.pos]);
        let mut found = Vec::new();
        while let Some(p) = queue.pop_front() {
            for dx in -1..=1 {
                for dy in -1..=1 {
                    for dz in -1..=1 {
                        let n = [p[0] + dx, p[1] + dy, p[2] + dz];
                        if found.len() >= max || !seen.insert(n) {
                            continue;
                        }
                        let same = level
                            .block_state(&*host, n)
                            .and_then(|s| block_name(&*host, s))
                            .is_some_and(|(n2, _)| {
                                if is_ore { ore_family(&n2) == family } else { n2 == family }
                            });
                        if same {
                            found.push(n);
                            queue.push_back(n);
                        }
                    }
                }
            }
        }
        // Se rompen como si las rompiera el jugador: herramienta, encantamientos y desgaste vanilla.
        self.busy.store(true, Ordering::Relaxed);
        for pos in found {
            if !player.destroy_block(host, pos, false) {
                break; // herramienta rota o sin permiso
            }
        }
        self.busy.store(false, Ordering::Relaxed);
        Flow::Continue
    }

    /// Quita una semilla de lo que suelta un cultivo que se va a replantar.
    pub fn block_drops(&self, event: &mut BlockDropsEvent<'_>) {
        let pending = self.replant.lock().unwrap();
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let Some(&(_, i, _)) = pending.iter().find(|(p, _, _)| *p == pos) else { return };
        let Some(seed) = KEYS.get().map(|k| k.seeds[i]) else { return };
        let found = event.drops.iter().enumerate().find_map(|(i, d)| {
            let stack = d.stack()?.project()?;
            (stack.item() == seed).then(|| (i, stack, d.position(), d.delta_movement()))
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

    /// En el siguiente tick: vuelve a plantar el cultivo recién cosechado.
    pub fn tick(&self, host: &mut dyn ServerHost) {
        let jobs = std::mem::take(&mut *self.replant.lock().unwrap());
        for ([x, y, z], i, player) in jobs {
            let dim = crate::util::dimension_of(&*host, player);
            let crop = CROPS[i].0;
            host.commands()
                .run_command(&format!("execute in {dim} if block {x} {y} {z} minecraft:air run setblock {x} {y} {z} {crop}"));
        }
    }
}
