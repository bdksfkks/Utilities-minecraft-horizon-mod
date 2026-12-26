//! Horizon Utilities para Starling (motor Sunrise): utilidades sin comandos.
//! - Servidor: picar vetas / talar árboles agachado, replantado automático.
//! - Cliente: X-Ray, Buscador con línea guía y marca del punto de muerte.
//! Cada función es independiente y se activa o desactiva en Opciones > Mods > Settings.
mod chest_search;
mod compat;
mod config;
mod death;
mod extras;
mod finder;
mod mining;
mod settings;
mod util;
mod xray;

use mod_api::client::widgets::Button;
use mod_api::{
    self, Text, CameraPositionEvent, ComputeCameraAnglesEvent, FramerateLimitEvent, HostSide,
    MovementInputUpdateEvent, PlayerTurnEvent, RenderGuiPostEvent, RightClickItemEvent, BlockDropsEvent, BreakBlockEvent, ClientHost, ClientLevelUnloadEvent,
    ClientTickPostEvent, Flow, Hooks, InputKeyEvent, KeyAction, ScreenInitPostEvent, InteractionKey, InteractionKeyMappingTriggeredEvent,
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

#[mod_api::sunrise_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        settings::register(r);
        xray::register(r);
        finder::register(r);
        chest_search::register(r);
        mining::register(r);
        extras::register(r);
    }

    // ---- Servidor ----
    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        self.mining.break_block(host, event)
    }

    fn right_click_item(&self, host: HostSide<'_>, event: &mut RightClickItemEvent<'_>) -> Flow {
        extras::bridging(host, event)
    }

    fn block_drops(&self, _: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        self.mining.block_drops(event);
        Flow::Continue
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            self.mining.tick(host);
            extras::gamma_tick(host);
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
        extras::on_key(&*host, &event.key, event.modifiers, event.action == KeyAction::Press);
    }

    fn screen_init_post(&self, host: &dyn ClientHost, event: &mut ScreenInitPostEvent<'_>) {
        // Menú del Buscador: un botón por objetivo, X-Ray y Cancelar.
        if !compat::menu_is_open(host) {
            return;
        }
        for (i, (rect, label)) in finder::Finder::menu_buttons(event.screen.rect).into_iter().enumerate() {
            let finder = self.finder.clone();
            event.widgets.add_button(Button::new(rect, Text::literal(label), move |_, host| {
                finder.menu_press(i);
                host.close_screen();
            }));
        }
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        self.xray.tick(host);
        self.finder.tick(host);
        self.death.tick(host);
        extras::durability_tick(host);
        extras::freecam_tick(host);
    }

    fn render_gui_post(&self, host: &dyn ClientHost, event: &mut RenderGuiPostEvent<'_>) {
        extras::durability_hud(host, event);
    }

    fn framerate_limit(&self, host: &dyn ClientHost, event: &mut FramerateLimitEvent) {
        extras::framerate_limit(host, event);
    }

    // Cámara libre.
    fn movement_input_update(&self, _: &dyn ClientHost, event: &mut MovementInputUpdateEvent<'_>) {
        let i = &mut *event.input;
        let [left, fwd] = i.move_vector;
        if extras::freecam_input(left, fwd, i.key_presses.jump, i.key_presses.sneak) {
            i.move_vector = [0.0, 0.0];
            i.key_presses = Default::default();
        }
    }

    fn player_turn(&self, _: &dyn ClientHost, event: &mut PlayerTurnEvent) {
        if extras::freecam_turn(event.x, event.y) {
            event.x = 0.0;
            event.y = 0.0;
        }
    }

    fn compute_camera_angles(&self, _: &dyn ClientHost, event: &mut ComputeCameraAnglesEvent) {
        if let Some((_, yaw, pitch)) = extras::freecam_pose(event.partial) {
            event.yaw = yaw;
            event.pitch = pitch;
            event.roll = 0.0;
        }
    }

    fn camera_position(&self, _: &dyn ClientHost, event: &mut CameraPositionEvent<'_>) {
        if let Some((pos, _, _)) = extras::freecam_pose(event.partial) {
            event.position.set(pos.map(Some));
        }
    }

    fn submit_custom_geometry(&self, host: &dyn ClientHost, event: &mut SubmitCustomGeometryEvent<'_>) {
        self.xray.render(event);
        self.finder.render(host, event);
        self.death.render(event);
    }

    fn client_level_unload(&self, _: &mut dyn ClientHost, _: &mut ClientLevelUnloadEvent<'_>) {
        self.xray.clear();
        self.finder.clear();
        extras::freecam_clear();
    }
}
