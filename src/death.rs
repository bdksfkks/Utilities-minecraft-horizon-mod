//! Cliente: un haz rojo marca dónde moriste por última vez (en la dimensión en la que estás).
use mod_api::{ClientHost, RenderLevelStage, RenderLevelStageEvent, WorldBeam, WorldDepth};
use std::sync::Mutex;

#[derive(Default)]
pub struct DeathMarker(Mutex<Option<[i32; 3]>>);

impl DeathMarker {
    pub fn tick(&self, host: &mut dyn ClientHost) {
        let dimension = host.dimension();
        *self.0.lock().unwrap() = host
            .local_player()
            .and_then(|player| player.last_death_location(&*host))
            .filter(|death| death.dimension().to_string() == dimension)
            .map(|death| {
                let pos = death.pos();
                [pos.x, pos.y, pos.z]
            });
    }

    pub fn render(&self, event: &mut RenderLevelStageEvent<'_>) {
        if event.stage != RenderLevelStage::AfterLevel {
            return;
        }
        if let Some([x, y, z]) = *self.0.lock().unwrap() {
            let base = [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5];
            let _ = event.draw.beam(&WorldBeam::new(base, 64, 0xffff_3030, WorldDepth::ThroughWalls));
        }
    }
}
