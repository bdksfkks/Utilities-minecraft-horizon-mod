//! Cliente: una columna roja marca dónde moriste por última vez (en la dimensión en la que estás).
use crate::settings::{self, S};
use mod_api::{ClientHost, SubmitCustomGeometryEvent, WorldDepth, WorldLine};
use std::sync::Mutex;

#[derive(Default)]
pub struct DeathMarker(Mutex<Option<[i32; 3]>>);

impl DeathMarker {
    pub fn tick(&self, host: &mut dyn ClientHost) {
        let mut marker = self.0.lock().unwrap();
        if !settings::on(&*host, S::DeathMarker) {
            *marker = None;
            return;
        }
        let dimension = host.dimension();
        *marker = host
            .local_player()
            .and_then(|player| player.last_death_location(&*host))
            .filter(|death| death.dimension().to_string() == dimension)
            .map(|death| {
                let pos = death.pos();
                [pos.x, pos.y, pos.z]
            });
    }

    pub fn render(&self, event: &mut SubmitCustomGeometryEvent<'_>) {
        let Some(p) = *self.0.lock().unwrap() else { return };
        let (x, y, z) = (f64::from(p[0]) + 0.5, f64::from(p[1]), f64::from(p[2]) + 0.5);
        const RED: u32 = 0xffff_3030;
        let mut lines = vec![WorldLine::new([x, y, z], [x, y + 64.0, z], RED, 4.0, WorldDepth::ThroughWalls)];
        crate::xray::push_box(&mut lines, p, RED);
        let _ = event.draw.lines(&lines);
    }
}
