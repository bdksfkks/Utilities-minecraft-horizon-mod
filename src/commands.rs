//! Comandos estilo Essentials. Las acciones (teletransporte, efectos, hora, clima) se
//! ejecutan como comandos vanilla desde el servidor, así respetan las reglas del juego.
use crate::config::*;
use mod_api::{
    Command, CommandArgumentValue, CommandSource, ConfigPath, Flow, PlayerRef,
    RunModCommandEvent, ServerHost, Text,
};
use std::collections::HashMap;
use std::sync::Mutex;

const OP: u8 = 2;
const HOMES_FILE: &str = "homes.txt";
const SPAWN_OWNER: &str = "*spawn*";

pub fn usages() -> Vec<Command> {
    vec![
        Command::new("home"),
        Command::new("home <nombre:word>"),
        Command::new("sethome"),
        Command::new("sethome <nombre:word>"),
        Command::new("delhome <nombre:word>"),
        Command::new("homes"),
        Command::new("back"),
        Command::new("spawn"),
        Command::new("tpa <jugador:player>"),
        Command::new("tpaccept"),
        Command::new("tpdeny"),
        Command::op("setspawn", OP),
        Command::op("heal", OP),
        Command::op("feed", OP),
        Command::op("day", OP),
        Command::op("night", OP),
        Command::op("sun", OP),
    ]
}

/// Una posición guardada: dimensión + coordenadas.
#[derive(Clone)]
struct Spot {
    dim: String,
    pos: [f64; 3],
}

#[derive(Default)]
struct State {
    /// Última posición antes de un teletransporte del mod, por jugador (para /back).
    back: HashMap<String, Spot>,
    /// Solicitudes TPA: destino -> (solicitante, ticks restantes).
    tpa: HashMap<String, (String, u32)>,
}

#[derive(Default)]
pub struct Commands(Mutex<State>);

impl Commands {
    pub fn expire_tpa(&self) {
        let mut s = self.0.lock().unwrap();
        s.tpa.retain(|_, (_, ticks)| {
            *ticks = ticks.saturating_sub(1);
            *ticks > 0
        });
    }

    pub fn run(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        let Some(root) = event.command.literals.first().map(String::as_str) else {
            return Flow::Continue;
        };
        if !usages().iter().any(|c| c.usage.split(' ').next() == Some(root)) {
            return Flow::Continue; // no es nuestro
        }
        let CommandSource::Player { player, .. } = event.source else {
            say(host, "Este comando solo lo puede usar un jugador.");
            return Flow::Cancel;
        };
        let player = *player;
        let Some(name) = player.name(&*host) else { return Flow::Cancel };
        let here = Spot { dim: dimension_of(host, player), pos: event.command.position };
        let arg = match event.command.argument("nombre") {
            Some(CommandArgumentValue::String(n)) => n.clone(),
            _ => DEFAULT_HOME.to_string(),
        };

        match root {
            "sethome" => {
                let mut homes = load(host);
                let mine = homes.iter().filter(|h| h.0 == name).count();
                let exists = homes.iter().any(|h| h.0 == name && h.1 == arg);
                if !exists && mine >= MAX_HOMES {
                    say(host, &format!("Límite de {MAX_HOMES} homes alcanzado. Usa /delhome."));
                } else {
                    homes.retain(|h| !(h.0 == name && h.1 == arg));
                    homes.push((name.clone(), arg.clone(), here));
                    save(host, &homes);
                    say(host, &format!("Home '{arg}' guardado."));
                }
            }
            "home" => match load(host).into_iter().find(|h| h.0 == name && h.1 == arg) {
                Some((_, _, spot)) => self.teleport(host, &name, here, &spot),
                None => say(host, &format!("No tienes un home llamado '{arg}'.")),
            },
            "delhome" => {
                let mut homes = load(host);
                let before = homes.len();
                homes.retain(|h| !(h.0 == name && h.1 == arg));
                if homes.len() < before {
                    save(host, &homes);
                    say(host, &format!("Home '{arg}' borrado."));
                } else {
                    say(host, &format!("No tienes un home llamado '{arg}'."));
                }
            }
            "homes" => {
                let list: Vec<String> =
                    load(host).into_iter().filter(|h| h.0 == name).map(|h| h.1).collect();
                let text = if list.is_empty() { "ninguno".into() } else { list.join(", ") };
                say(host, &format!("Tus homes: {text}"));
            }
            "back" => {
                let spot = self.0.lock().unwrap().back.get(&name).cloned();
                match spot {
                    Some(spot) => self.teleport(host, &name, here, &spot),
                    None => say(host, "No hay posición anterior a la que volver."),
                }
            }
            "setspawn" => {
                let mut homes = load(host);
                homes.retain(|h| h.0 != SPAWN_OWNER);
                homes.push((SPAWN_OWNER.into(), "spawn".into(), here));
                save(host, &homes);
                say(host, "Spawn del mod establecido aquí.");
            }
            "spawn" => match load(host).into_iter().find(|h| h.0 == SPAWN_OWNER) {
                Some((_, _, spot)) => self.teleport(host, &name, here, &spot),
                None => say(host, "Aún no hay spawn: un operador debe usar /setspawn."),
            },
            "tpa" => {
                let Some(CommandArgumentValue::Player(target)) = event.command.argument("jugador")
                else {
                    return Flow::Cancel;
                };
                let Some(target_name) = target.name(&*host) else { return Flow::Cancel };
                if target_name == name {
                    say(host, "No puedes enviarte una solicitud a ti mismo.");
                } else {
                    self.0.lock().unwrap().tpa.insert(target_name.clone(), (name.clone(), TPA_TIMEOUT_TICKS));
                    tell(host, *target, &format!("{name} quiere teletransportarse a ti. /tpaccept o /tpdeny (60 s)."));
                    say(host, &format!("Solicitud enviada a {target_name}."));
                }
            }
            "tpaccept" | "tpdeny" => {
                let request = self.0.lock().unwrap().tpa.remove(&name);
                match (request, root) {
                    (None, _) => say(host, "No tienes solicitudes pendientes."),
                    (Some((from, _)), "tpdeny") => say(host, &format!("Solicitud de {from} rechazada.")),
                    (Some((from, _)), _) => {
                        // El solicitante viaja hasta este jugador.
                        run(host, &format!("tp {from} {name}"));
                        say(host, &format!("{from} se ha teletransportado a ti."));
                    }
                }
            }
            "heal" => {
                run(host, &format!("effect give {name} minecraft:instant_health 1 10 true"));
                say(host, "Curado.");
            }
            "feed" => {
                run(host, &format!("effect give {name} minecraft:saturation 1 20 true"));
                say(host, "Hambre saciada.");
            }
            "day" => { run(host, "time set day"); }
            "night" => { run(host, "time set night"); }
            "sun" => { run(host, "weather clear"); }
            _ => return Flow::Continue,
        }
        Flow::Cancel
    }

    fn teleport(&self, host: &mut dyn ServerHost, name: &str, from: Spot, to: &Spot) {
        let [x, y, z] = to.pos;
        if run(host, &format!("execute in {} run tp {name} {x} {y} {z}", to.dim)) {
            self.0.lock().unwrap().back.insert(name.to_string(), from);
        } else {
            say(host, "No se pudo teletransportar.");
        }
    }
}

fn run(host: &mut dyn ServerHost, line: &str) -> bool {
    host.commands().run_command(line)
}

fn say(host: &mut dyn ServerHost, line: &str) {
    let _ = host.commands().feedback(Text::literal(line));
}

fn tell(host: &mut dyn ServerHost, player: PlayerRef, line: &str) {
    let _ = player.tell(host, Text::literal(line));
}

/// Nombre de la dimensión del jugador (las tres vanilla; las de mods caen en overworld).
fn dimension_of(host: &dyn ServerHost, player: PlayerRef) -> String {
    let current = player.level(host);
    ["minecraft:overworld", "minecraft:the_nether", "minecraft:the_end"]
        .into_iter()
        .find(|d| current.is_some() && host.level(d) == current)
        .unwrap_or("minecraft:overworld")
        .to_string()
}

// ---- Persistencia: horizon-mod-data/horizon_utilities/homes.txt dentro de la partida ----
// Formato por línea: jugador \t nombre \t dimensión \t x \t y \t z

type Home = (String, String, Spot);

fn load(host: &dyn ServerHost) -> Vec<Home> {
    let Ok(path) = ConfigPath::new(HOMES_FILE) else { return Vec::new() };
    let Ok(bytes) = host.world_data_files().read(&path) else { return Vec::new() };
    String::from_utf8_lossy(&bytes)
        .lines()
        .filter_map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            let [owner, name, dim, x, y, z] = f.as_slice() else { return None };
            let pos = [x.parse().ok()?, y.parse().ok()?, z.parse().ok()?];
            Some((owner.to_string(), name.to_string(), Spot { dim: dim.to_string(), pos }))
        })
        .collect()
}

fn save(host: &dyn ServerHost, homes: &[Home]) {
    let Ok(path) = ConfigPath::new(HOMES_FILE) else { return };
    let text: String = homes
        .iter()
        .map(|(o, n, s)| format!("{o}\t{n}\t{}\t{}\t{}\t{}\n", s.dim, s.pos[0], s.pos[1], s.pos[2]))
        .collect();
    let _ = host.world_data_files().write(&path, text.as_bytes());
}
