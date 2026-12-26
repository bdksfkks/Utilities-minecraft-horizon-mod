//! Horizon Utilities para Horizon (PC): utilidades sin comandos.
//! El código común se copia desde ../src con ./sync.sh; este archivo y compat.rs son propios.
//! - Servidor: picar vetas / talar árboles agachado, replantado automático.
//! - Cliente: X-Ray, Buscador con línea guía y marca del punto de muerte.
//! Cada función es independiente y se activa o desactiva en Opciones > Mods > Settings.
mod chest_search;
mod compat;
mod config;
mod death;
mod finder;
mod mining;
mod settings;
mod util;
mod xray;

use std::sync::atomic::{AtomicBool, Ordering};

static CLOSE_MENU: AtomicBool = AtomicBool::new(false);

use mod_api::{
    self, Text, BlockDropsEvent, BreakBlockEvent, ClientHost, ClientLevelUnloadEvent,
    ClientTickPostEvent, Flow, Hooks, InputKeyEvent, KeyAction, ScreenWidget, ScreenWidgetClickEvent, ScreenWidgetsEvent, InteractionKey, InteractionKeyMappingTriggeredEvent,
    LevelHost, Registrar, RegistrationContext, ServerHost, ServerTickEvent, ServerTickPhase,
    SubmitCustomGeometryEvent,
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
        settings::register(r);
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
        // Clic derecho (o toque largo) con el Buscador: lo usa el Buscador, no el objeto.
        if event.key == InteractionKey::Use && self.finder.on_use(host) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn input_key(&self, host: &mut dyn ClientHost, event: &mut InputKeyEvent<'_>) {
        xray::on_key(&*host, &event.key, event.modifiers, event.action == KeyAction::Press);
    }

    // Menú del Buscador: los botones los dibuja el juego; el clic llega a `screen_widget_click`.
    fn screen_widgets(&self, host: &dyn ClientHost, event: &mut ScreenWidgetsEvent<'_>) {
        if !compat::menu_is_open(host) {
            return;
        }
        for (i, (rect, label)) in finder::Finder::menu_buttons(event.screen.rect).into_iter().enumerate() {
            event.widgets.push(ScreenWidget::button(i.to_string(), Text::literal(label), rect));
        }
    }

    fn screen_widget_click(&self, host: &dyn ClientHost, event: &mut ScreenWidgetClickEvent<'_>) -> Option<bool> {
        if !compat::menu_is_open(host) {
            return None;
        }
        let i = event.id.parse().ok()?;
        self.finder.menu_press(i);
        // La pantalla se cierra en el siguiente tick (aquí no se puede).
        CLOSE_MENU.store(true, Ordering::Relaxed);
        Some(true)
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        if CLOSE_MENU.swap(false, Ordering::Relaxed) && compat::menu_is_open(&*host) {
            host.close_screen();
        }
        self.xray.tick(host);
        self.finder.tick(host);
        self.death.tick(host);
    }

    fn submit_custom_geometry(&self, host: &dyn ClientHost, event: &mut SubmitCustomGeometryEvent<'_>) {
        self.xray.render(event);
        self.finder.render(host, event);
        self.death.render(event);
    }

    fn client_level_unload(&self, _: &mut dyn ClientHost, _: &mut ClientLevelUnloadEvent<'_>) {
        self.xray.clear();
        self.finder.clear();
    }
}
