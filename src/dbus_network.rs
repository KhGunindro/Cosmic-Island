use cosmic::iced::futures::channel::mpsc;
use cosmic::iced::futures::{SinkExt, StreamExt};
use cosmic::iced::Subscription;
use std::collections::HashMap;
use zbus::fdo::PropertiesProxy;
use zbus::names::InterfaceName;
use zbus::zvariant::{OwnedObjectPath, OwnedValue};
use zbus::{Connection, Proxy};

const NM_DEST: &str = "org.freedesktop.NetworkManager";
const NM_PATH: &str = "/org/freedesktop/NetworkManager";
const NM_IFACE: &str = "org.freedesktop.NetworkManager";
const ACTIVE_IFACE: &str = "org.freedesktop.NetworkManager.Connection.Active";
const SETTINGS_CONN_IFACE: &str = "org.freedesktop.NetworkManager.Settings.Connection";

#[derive(Debug, Clone, Default)]
pub struct NetworkState {
    pub hotspot_active: bool,
    pub hotspot_ssid: String,
}

pub fn subscription() -> Subscription<NetworkState> {
    Subscription::run(|| {
        cosmic::iced::stream::channel(
            8,
            move |mut output: mpsc::Sender<NetworkState>| async move {
                let Ok(conn) = Connection::system().await else {
                    return;
                };
                let Ok(props) = PropertiesProxy::builder(&conn)
                    .destination(NM_DEST)
                    .and_then(|b| b.path(NM_PATH))
                    .expect("valid networkmanager path")
                    .build()
                    .await
                else {
                    return;
                };

                let state = check_hotspot(&conn, &props).await;
                let _ = output.send(state).await;

                let Ok(mut stream) = props.receive_properties_changed().await else {
                    return;
                };

                while stream.next().await.is_some() {
                    let next_state = check_hotspot(&conn, &props).await;
                    if output.send(next_state).await.is_err() {
                        break;
                    }
                }
            },
        )
    })
}

async fn check_hotspot(conn: &Connection, nm_props: &PropertiesProxy<'_>) -> NetworkState {
    let Ok(iface) = InterfaceName::try_from(NM_IFACE) else {
        return NetworkState::default();
    };
    let Ok(active_val) = nm_props.get(iface, "ActiveConnections").await else {
        return NetworkState::default();
    };
    let Ok(paths) = Vec::<OwnedObjectPath>::try_from(active_val) else {
        return NetworkState::default();
    };

    for active_path in paths {
        let Ok(active_props) = PropertiesProxy::builder(conn)
            .destination(NM_DEST)
            .and_then(|b| b.path(active_path.as_str()))
            .expect("valid active path")
            .build()
            .await
        else {
            continue;
        };

        let Ok(active_iface) = InterfaceName::try_from(ACTIVE_IFACE) else {
            continue;
        };

        let conn_type = active_props
            .get(active_iface.clone(), "Type")
            .await
            .ok()
            .and_then(|v| String::try_from(v).ok())
            .unwrap_or_default();

        if conn_type != "802-11-wireless" {
            continue;
        }

        let Ok(settings_path_val) = active_props.get(active_iface, "Connection").await else {
            continue;
        };
        let Ok(settings_path) = OwnedObjectPath::try_from(settings_path_val) else {
            continue;
        };

        let Ok(settings_proxy) =
            Proxy::new(conn, NM_DEST, settings_path.as_str(), SETTINGS_CONN_IFACE).await
        else {
            continue;
        };

        let Ok(settings) = settings_proxy
            .call::<_, _, HashMap<String, HashMap<String, OwnedValue>>>("GetSettings", &())
            .await
        else {
            continue;
        };

        if let Some(wifi) = settings.get("802-11-wireless") {
            let mode = wifi
                .get("mode")
                .and_then(|v| <&str>::try_from(v).ok())
                .unwrap_or("");
            if mode == "ap" {
                let ssid = wifi
                    .get("ssid")
                    .and_then(|v| Vec::<u8>::try_from(v.clone()).ok())
                    .and_then(|bytes| String::from_utf8(bytes).ok())
                    .unwrap_or_else(|| "Hotspot".to_string());
                return NetworkState {
                    hotspot_active: true,
                    hotspot_ssid: ssid,
                };
            }
        }
    }

    NetworkState::default()
}

pub async fn toggle_hotspot(currently_active: bool) {
    let args: &[&str] = if currently_active {
        &["connection", "down", "Hotspot"]
    } else {
        &["device", "wifi", "hotspot"]
    };
    let _ = tokio::process::Command::new("nmcli")
        .args(args)
        .output()
        .await;
}
