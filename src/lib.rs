use mod_api::{ClientHost, Hooks, KeyConflictContext, KeyRegistration, Registrar, RegistrationContext, SettingSpec};
use std::sync::atomic::{AtomicU8, Ordering};

pub mod runtime;

const ID: &str = "not_enough_animations";
const SETTINGS: [&str; 5] = ["enabled", "eating", "maps", "climbing", "boats"];
static FLAGS: AtomicU8 = AtomicU8::new(0b11111);

pub fn settings() -> runtime::Settings {
    runtime::Settings::from_bits(FLAGS.load(Ordering::Relaxed))
}

fn read_settings(host: &dyn ClientHost) {
    let mut flags = 0;
    for (i, key) in SETTINGS.iter().enumerate() {
        if host.setting_bool(key).unwrap_or(true) {
            flags |= 1 << i;
        }
    }
    FLAGS.store(flags, Ordering::Relaxed);
}

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        for key in SETTINGS {
            let _ = registrar.register_setting(SettingSpec::toggle(key, format!("{ID}.{key}"), true));
        }
        registrar.register_key_mapping(
            KeyRegistration::new("toggle", "key.keyboard.unknown")
                .label("key.not_enough_animations.toggle")
                .context(KeyConflictContext::InGame),
        );
    }

    fn setting_changed(&self, host: &mut dyn ClientHost, _: &mut mod_api::SettingChangedEvent<'_>) {
        read_settings(host);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut mod_api::ClientTickPostEvent) {
        let mut toggle = false;
        while host.consume_click(ID, "toggle") {
            toggle = !toggle;
        }
        if toggle {
            let on = host.setting_bool("enabled").unwrap_or(true);
            host.set_setting(ID, "enabled", if on { "false" } else { "true" });
        }
        read_settings(host);
    }
}
