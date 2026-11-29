use cosmic::iced::futures::channel::mpsc;
use cosmic::iced::futures::{SinkExt, StreamExt};
use cosmic::iced::Subscription;
use cosmic::widget::image::Handle as ImageHandle;
use image::imageops::FilterType;
use std::collections::HashMap;
use std::path::PathBuf;
use zbus::fdo::{DBusProxy, PropertiesProxy};
use zbus::names::BusName;
use zbus::zvariant::{OwnedValue, Value};
use zbus::Connection;

const MPRIS_PREFIX: &str = "org.mpris.MediaPlayer2.";
const MPRIS_PATH: &str = "/org/mpris/MediaPlayer2";
const PLAYER_IFACE: &str = "org.mpris.MediaPlayer2.Player";
const ROOT_IFACE: &str = "org.mpris.MediaPlayer2";

#[derive(Debug, Clone, Default)]
pub struct MediaState {
    pub bus_name: Option<String>,
    pub player_identity: String,
    pub title: String,
    pub artist: String,
    pub art_handle: Option<ImageHandle>,
    pub status: String,
}

impl MediaState {
    pub fn is_playing(&self) -> bool {
        self.status == "Playing"
    }
}

#[derive(Debug, Clone, Copy)]
pub enum MediaCommand {
    PlayPause,
    Next,
    Previous,
}

struct ArtCache {
    url: String,
    handle: Option<ImageHandle>,
}

impl ArtCache {
    fn new() -> Self {
        Self {
            url: String::new(),
            handle: None,
        }
    }

    async fn resolve(&mut self, url: &str) -> Option<ImageHandle> {
        if url.is_empty() {
            self.url.clear();
            self.handle = None;
            return None;
        }
        if self.url == url {
            return self.handle.clone();
        }
        let loaded = load_art_handle(url).await;
        self.url = url.to_string();
        self.handle = loaded.clone();
        loaded
    }
}

pub fn subscription() -> Subscription<MediaState> {
    Subscription::run(|| {
        cosmic::iced::stream::channel(
            16,
            move |mut output: mpsc::Sender<MediaState>| async move {
                let Ok(conn) = Connection::session().await else {
                    return;
                };
                let Ok(dbus_proxy) = DBusProxy::new(&conn).await else {
                    return;
                };

                let mut art_cache = ArtCache::new();
                let initial = fetch_active_player(&conn, &dbus_proxy, &mut art_cache).await;
                let _ = output.send(initial).await;

                let Ok(mut owner_stream) = dbus_proxy.receive_name_owner_changed().await else {
                    return;
                };

                let rule = zbus::MatchRule::builder()
                    .msg_type(zbus::message::Type::Signal)
                    .interface("org.freedesktop.DBus.Properties")
                    .and_then(|b| b.member("PropertiesChanged"))
                    .and_then(|b| b.path(MPRIS_PATH))
                    .map(|b| b.build());

                let Ok(rule) = rule else {
                    return;
                };

                let _ = dbus_proxy.add_match_rule(rule).await;
                let mut msg_stream = zbus::MessageStream::from(&conn);

                loop {
                    tokio::select! {
                        Some(changed) = owner_stream.next() => {
                            if let Ok(args) = changed.args() {
                                if args.name().as_str().starts_with(MPRIS_PREFIX) {
                                    let state = fetch_active_player(&conn, &dbus_proxy, &mut art_cache).await;
                                    if output.send(state).await.is_err() {
                                        break;
                                    }
                                }
                            }
                        }
                        Some(Ok(msg)) = msg_stream.next() => {
                            let header = msg.header();
                            let is_prop_signal = header
                                .member()
                                .map(|m| m.as_str() == "PropertiesChanged")
                                .unwrap_or(false);
                            let is_mpris_path = header
                                .path()
                                .map(|p| p.as_str() == MPRIS_PATH)
                                .unwrap_or(false);
                            if is_prop_signal && is_mpris_path {
                                let state = fetch_active_player(&conn, &dbus_proxy, &mut art_cache).await;
                                if output.send(state).await.is_err() {
                                    break;
                                }
                            }
                        }
                        else => break,
                    }
                }
            },
        )
    })
}

pub async fn send_command(bus_name: String, cmd: MediaCommand) -> zbus::Result<()> {
    let conn = Connection::session().await?;
    let proxy = zbus::Proxy::new(&conn, bus_name, MPRIS_PATH, PLAYER_IFACE).await?;
    let method = match cmd {
        MediaCommand::PlayPause => "PlayPause",
        MediaCommand::Next => "Next",
        MediaCommand::Previous => "Previous",
    };
    let _: () = proxy.call(method, &()).await?;
    Ok(())
}

struct RawPlayerState {
    bus_name: String,
    player_identity: String,
    title: String,
    artist: String,
    art_url: String,
    status: String,
}

async fn fetch_active_player(
    conn: &Connection,
    dbus_proxy: &DBusProxy<'_>,
    art_cache: &mut ArtCache,
) -> MediaState {
    let Ok(names) = dbus_proxy.list_names().await else {
        return MediaState::default();
    };

    let mut fallback: Option<RawPlayerState> = None;
    let mut chosen: Option<RawPlayerState> = None;

    for name in names {
        let name_str = name.as_str();
        if !name_str.starts_with(MPRIS_PREFIX) {
            continue;
        }
        if let Some(candidate) = read_player_state(conn, name_str).await {
            if candidate.status == "Playing" {
                chosen = Some(candidate);
                break;
            }
            if fallback.is_none() {
                fallback = Some(candidate);
            }
        }
    }

    let Some(selected) = chosen.or(fallback) else {
        return MediaState::default();
    };

    let art_handle = art_cache.resolve(&selected.art_url).await;

    MediaState {
        bus_name: Some(selected.bus_name),
        player_identity: selected.player_identity,
        title: selected.title,
        artist: selected.artist,
        art_handle,
        status: selected.status,
    }
}

async fn read_player_state(conn: &Connection, bus_name: &str) -> Option<RawPlayerState> {
    let dest = BusName::try_from(bus_name.to_string()).ok()?;
    let props = PropertiesProxy::builder(conn)
        .destination(dest)
        .ok()?
        .path(MPRIS_PATH)
        .ok()?
        .build()
        .await
        .ok()?;

    let status_val = props
        .get(PLAYER_IFACE.try_into().ok()?, "PlaybackStatus")
        .await
        .ok()?;
    let status = String::try_from(status_val).unwrap_or_default();

    let identity = props
        .get(ROOT_IFACE.try_into().ok()?, "Identity")
        .await
        .ok()
        .and_then(|v| String::try_from(v).ok())
        .unwrap_or_else(|| bus_name.trim_start_matches(MPRIS_PREFIX).to_string());

    let meta_val = props
        .get(PLAYER_IFACE.try_into().ok()?, "Metadata")
        .await
        .ok()?;
    let (title, artist, art_url) = parse_metadata(meta_val);

    Some(RawPlayerState {
        bus_name: bus_name.to_string(),
        player_identity: identity,
        title,
        artist,
        art_url,
        status,
    })
}

fn parse_metadata(raw: OwnedValue) -> (String, String, String) {
    let Ok(map) = HashMap::<String, OwnedValue>::try_from(raw) else {
        return (String::new(), String::new(), String::new());
    };

    let title = map
        .get("xesam:title")
        .and_then(|v| <&str>::try_from(v).ok())
        .map(|s| s.to_string())
        .unwrap_or_default();

    let artist = map
        .get("xesam:artist")
        .and_then(|v| match &**v {
            Value::Array(arr) => {
                let parts: Vec<String> = arr
                    .iter()
                    .filter_map(|item| match item {
                        Value::Str(s) => Some(s.to_string()),
                        _ => None,
                    })
                    .collect();
                Some(parts.join(", "))
            }
            Value::Str(s) => Some(s.to_string()),
            _ => None,
        })
        .unwrap_or_default();

    let art_url = map
        .get("mpris:artUrl")
        .and_then(|v| <&str>::try_from(v).ok())
        .map(|s| s.to_string())
        .unwrap_or_default();

    (title, artist, art_url)
}

async fn load_art_handle(url: &str) -> Option<ImageHandle> {
    let raw_bytes = if let Some(path) = decode_file_url(url) {
        tokio::fs::read(path).await.ok()?
    } else if url.starts_with("http://") || url.starts_with("https://") {
        let output = tokio::process::Command::new("curl")
            .args(["-fsSL", "--max-time", "5", "--max-filesize", "5242880", url])
            .output()
            .await
            .ok()?;
        if !output.status.success() || output.stdout.is_empty() {
            return None;
        }
        output.stdout
    } else {
        return None;
    };

    tokio::task::spawn_blocking(move || decode_square_rgba(&raw_bytes))
        .await
        .ok()
        .flatten()
}

fn decode_square_rgba(bytes: &[u8]) -> Option<ImageHandle> {
    let img = image::load_from_memory(bytes).ok()?;
    let cropped = img.resize_to_fill(96, 96, FilterType::Triangle).to_rgba8();
    Some(ImageHandle::from_rgba(
        cropped.width(),
        cropped.height(),
        cropped.into_raw(),
    ))
}

fn decode_file_url(url: &str) -> Option<PathBuf> {
    let stripped = url.strip_prefix("file://")?;
    let bytes = stripped.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut idx = 0;
    while idx < bytes.len() {
        if bytes[idx] == b'%' && idx + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex_val(bytes[idx + 1]), hex_val(bytes[idx + 2])) {
                decoded.push((hi << 4) | lo);
                idx += 3;
                continue;
            }
        }
        decoded.push(bytes[idx]);
        idx += 1;
    }
    let path_str = String::from_utf8(decoded).ok()?;
    let path = PathBuf::from(path_str);
    if path.is_file() {
        Some(path)
    } else {
        None
    }
}

fn hex_val(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}
