use cosmic::iced::futures::channel::mpsc;
use cosmic::iced::futures::{SinkExt, StreamExt};
use cosmic::iced::Subscription;
use zbus::fdo::PropertiesProxy;
use zbus::names::InterfaceName;
use zbus::Connection;

const UPOWER_DEST: &str = "org.freedesktop.UPower";
const DISPLAY_PATH: &str = "/org/freedesktop/UPower/devices/DisplayDevice";
const DEVICE_IFACE: &str = "org.freedesktop.UPower.Device";

#[derive(Debug, Clone, Default)]
pub struct PowerState {
    pub percentage: f64,
    pub charging: bool,
    pub time_remaining: Option<String>,
}

pub fn subscription() -> Subscription<PowerState> {
    Subscription::run(|| {
        cosmic::iced::stream::channel(
            8,
            move |mut output: mpsc::Sender<PowerState>| async move {
                let Ok(conn) = Connection::system().await else {
                    return;
                };
                let Ok(props) = PropertiesProxy::builder(&conn)
                    .destination(UPOWER_DEST)
                    .and_then(|b| b.path(DISPLAY_PATH))
                    .expect("valid upower path")
                    .build()
                    .await
                else {
                    return;
                };

                let state = read_power_state(&props).await;
                let _ = output.send(state).await;

                let Ok(mut stream) = props.receive_properties_changed().await else {
                    return;
                };

                while stream.next().await.is_some() {
                    let next_state = read_power_state(&props).await;
                    if output.send(next_state).await.is_err() {
                        break;
                    }
                }
            },
        )
    })
}

async fn read_power_state(props: &PropertiesProxy<'_>) -> PowerState {
    let iface = InterfaceName::try_from(DEVICE_IFACE).expect("valid interface");

    let percentage = props
        .get(iface.clone(), "Percentage")
        .await
        .ok()
        .and_then(|v| f64::try_from(v).ok())
        .unwrap_or(100.0);

    let state_code = props
        .get(iface.clone(), "State")
        .await
        .ok()
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or(0);

    let charging = matches!(state_code, 1 | 5);

    let secs = if charging {
        props
            .get(iface, "TimeToFull")
            .await
            .ok()
            .and_then(|v| i64::try_from(v).ok())
            .unwrap_or(0)
    } else {
        props
            .get(iface, "TimeToEmpty")
            .await
            .ok()
            .and_then(|v| i64::try_from(v).ok())
            .unwrap_or(0)
    };

    let time_remaining = format_duration(secs);

    PowerState {
        percentage,
        charging,
        time_remaining,
    }
}

fn format_duration(secs: i64) -> Option<String> {
    if secs <= 0 {
        return None;
    }
    let hours = secs / 3600;
    let mins = (secs % 3600) / 60;
    if hours > 0 {
        Some(format!("{}h {}m", hours, mins))
    } else {
        Some(format!("{}m", mins.max(1)))
    }
}
