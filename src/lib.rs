//! Horizon Utilities: comandos estilo Essentials (servidor) + X-Ray con F4 (cliente).
//! Cada módulo es independiente: activar o desactivar el X-Ray no toca los comandos.
mod commands;
mod config;
mod xray;

use mod_api::{
    self, ClientHost, ClientLevelUnloadEvent, ClientTickPostEvent, Flow, Hooks,
    RegisterCommandsEvent, Registrar, RegistrationContext, RenderLevelStageEvent,
    RunModCommandEvent, ServerHost, ServerTickEvent, ServerTickPhase,
};

#[derive(Default)]
struct Mod {
    commands: commands::Commands,
    xray: xray::XRay,
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        xray::register(r);
    }

    // ---- Servidor: comandos ----
    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.extend(commands::usages());
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        self.commands.run(host, event)
    }

    fn server_tick(&self, _: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if matches!(event.phase, ServerTickPhase::ServerTickStart { .. }) {
            self.commands.expire_tpa();
        }
    }

    // ---- Cliente: X-Ray ----
    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        self.xray.tick(host);
    }

    fn render_level_stage(&self, _: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
        self.xray.render(event);
    }

    fn client_level_unload(&self, _: &mut dyn ClientHost, _: &mut ClientLevelUnloadEvent<'_>) {
        self.xray.clear();
    }
}
