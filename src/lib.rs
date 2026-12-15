//! Horizon Utilities: utilidades sin comandos.
//! - Servidor: picar vetas / talar árboles agachado, replantado automático.
//! - Cliente: X-Ray (F4), Buscador con línea guía y marca del punto de muerte.
//! Cada módulo es independiente: activar o desactivar uno no afecta a los demás.
mod chest_search;
mod config;
mod death;
mod finder;
mod mining;
mod util;
mod xray;

use mod_api::{
    self, BlockDropsEvent, BreakBlockEvent, ClientHost, ClientLevelUnloadEvent,
    ClientTickPostEvent, Flow, Hooks, InteractionKey, LevelHost, InteractionKeyMappingTriggeredEvent,
    Registrar, RegistrationContext, RenderLevelStageEvent, ServerHost, ServerTickEvent,
    ServerTickPhase,
};

#[derive(Default)]
struct Mod {
    mining: mining::Mining,
    xray: xray::XRay,
    finder: finder::Finder,
    death: death::DeathMarker,
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        xray::register(r);
        finder::register(r);
        chest_search::register(r);
        mining::register(r);
    }

    // ---- Servidor ----
    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        self.mining.break_block(host, event)
    }

    fn block_drops(&self, _: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        self.mining.block_drops(event);
        Flow::Continue
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            self.mining.tick(host);
        }
    }

    // ---- Cliente ----
    fn interaction_key_mapping_triggered(
        &self,
        host: &mut dyn ClientHost,
        event: &mut InteractionKeyMappingTriggeredEvent,
    ) -> Flow {
        // Cancelar el clic: el Buscador no hace la acción normal del objeto.
        if event.key == InteractionKey::Use && self.finder.on_use(host) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        self.xray.tick(host);
        self.finder.tick(host);
        self.death.tick(host);
    }

    fn render_level_stage(&self, host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
        self.xray.render(event);
        self.finder.render(host, event);
        self.death.render(event);
    }

    fn client_level_unload(&self, _: &mut dyn ClientHost, _: &mut ClientLevelUnloadEvent<'_>) {
        self.xray.clear();
        self.finder.clear();
    }
}
