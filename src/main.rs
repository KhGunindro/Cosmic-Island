mod app;
mod calendar;
mod config;
mod dbus_mpris;
mod dbus_network;
mod dbus_power;
mod notes;
mod settings_view;
mod style;
mod sysmon;
mod timer;

use tracing_subscriber::EnvFilter;

fn main() -> cosmic::iced::Result {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("cosmic_applet_island=info,warn"));
    let _ = tracing_subscriber::fmt().with_env_filter(filter).try_init();
    cosmic::applet::run::<app::IslandApplet>(())
}
