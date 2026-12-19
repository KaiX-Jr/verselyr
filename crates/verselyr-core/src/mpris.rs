#[cfg(target_os = "windows")]
mod windows_backend;
#[cfg(target_os = "windows")]
pub use windows_backend::{MprisError, MprisMonitor, MprisSnapshot};

#[cfg(target_os = "linux")]
mod linux_backend {
    use std::collections::HashMap;
    use std::time::Duration;

    use thiserror::Error;
    use zbus::zvariant::OwnedValue;
    use zbus::{Connection, Proxy};

    use crate::model::{PlaybackStatus, TrackInfo};

    const MPRIS_PREFIX: &str = "org.mpris.MediaPlayer2.";
    const MPRIS_PATH: &str = "/org/mpris/MediaPlayer2";
    const PLAYER_IFACE: &str = "org.mpris.MediaPlayer2.Player";

    #[derive(Debug, Error)]
    pub enum MprisError {
        #[error("D-Bus error: {0}")]
        Dbus(#[from] zbus::Error),
    }

    #[derive(Debug, Clone)]
    pub struct MprisSnapshot {
        pub track: TrackInfo,
        pub status: PlaybackStatus,
        pub position_ms: u64,
        pub volume: Option<f64>,
    }

    /// Async MPRIS2 session monitor prioritizing active players (Spotify first if tied).
    pub struct MprisMonitor {
        conn: Connection,
    }

    impl MprisMonitor {
        pub async fn connect() -> Result<Self, MprisError> {
            let conn = zbus::connection::Builder::session()?
                .method_timeout(Duration::from_millis(850))
                .build()
                .await?;
            Ok(Self { conn })
        }

        pub fn connection(&self) -> &Connection {
            &self.conn
        }

        /// List all active MPRIS2 bus names on the session bus.
        pub async fn list_players(&self) -> Result<Vec<String>, MprisError> {
            let dbus = Proxy::new(
                &self.conn,
                "org.freedesktop.DBus",
                "/org/freedesktop/DBus",
                "org.freedesktop.DBus",
            )
            .await?;
            let names: Vec<String> = dbus.call("ListNames", &()).await?;
            let mut players: Vec<String> = names
                .into_iter()
                .filter(|n| n.starts_with(MPRIS_PREFIX))
                .collect();
            // Prioritize Spotify first, then direct native players, then playerctld proxy.
            players.sort_by_key(|n| {
                let low = n.to_lowercase();
                if low.contains("spotify") {
                    0
                } else if low.contains("playerctld") {
                    2
                } else {
                    1
                }
            });
            Ok(players)
        }

        /// Sample the best currently active MPRIS2 player (`Playing` preferred over `Paused`).
        pub async fn sample_active(&self) -> Result<Option<MprisSnapshot>, MprisError> {
            let players = self.list_players().await?;
            Ok(self.sample_players(&players, None).await)
        }

        /// A pinned player remains selected even while it is stopped or unavailable.
        pub async fn sample_players(
            &self,
            players: &[String],
            preferred: Option<&str>,
        ) -> Option<MprisSnapshot> {
            if let Some(bus_name) = preferred {
                if players.iter().any(|name| name == bus_name) {
                    return self.sample_player(bus_name).await.ok().flatten();
                }
                return None;
            }

            let mut paused_fallback: Option<MprisSnapshot> = None;

            for bus_name in players {
                let Ok(Some(snap)) = self.sample_player(bus_name).await else {
                    continue;
                };
                if snap.status == PlaybackStatus::Playing {
                    return Some(snap);
                }
                if snap.status == PlaybackStatus::Paused && paused_fallback.is_none() {
                    paused_fallback = Some(snap);
                }
            }
            paused_fallback
        }

        /// Invoke an MPRIS2 `Player` transport method (`PlayPause`, `Next`, `Previous`).
        pub async fn send_transport(&self, bus_name: &str, method: &str) -> Result<(), MprisError> {
            let player = Proxy::new(&self.conn, bus_name, MPRIS_PATH, PLAYER_IFACE).await?;
            player.call_noreply(method, &()).await?;
            Ok(())
        }

        /// Set the MPRIS2 player's `Volume` property in `[0.0, 1.0]`.
        pub async fn set_volume(&self, bus_name: &str, volume: f64) -> Result<(), MprisError> {
            let props = Proxy::new(
                &self.conn,
                bus_name,
                MPRIS_PATH,
                "org.freedesktop.DBus.Properties",
            )
            .await?;
            let clamped = volume.clamp(0.0, 1.0);
            props
                .call_noreply(
                    "Set",
                    &(PLAYER_IFACE, "Volume", zbus::zvariant::Value::from(clamped)),
                )
                .await?;
            Ok(())
        }

        /// Seek the active MPRIS2 player to `target_ms`, preferring `SetPosition` when `track_id` is valid.
        pub async fn seek_to(
            &self,
            bus_name: &str,
            track_id: Option<&str>,
            current_ms: u64,
            target_ms: u64,
        ) -> Result<(), MprisError> {
            let player = Proxy::new(&self.conn, bus_name, MPRIS_PATH, PLAYER_IFACE).await?;
            let target_i64 = i64::try_from(target_ms).unwrap_or(i64::MAX);
            let current_i64 = i64::try_from(current_ms).unwrap_or(i64::MAX);
            let target_us = target_i64.saturating_mul(1_000);
            if let Some(tid) = track_id.filter(|id| id.starts_with('/')) {
                if let Ok(path) = zbus::zvariant::ObjectPath::try_from(tid) {
                    if player
                        .call::<_, _, ()>("SetPosition", &(path, target_us))
                        .await
                        .is_ok()
                    {
                        return Ok(());
                    }
                }
            }
            let offset_us = target_i64.saturating_sub(current_i64).saturating_mul(1_000);
            player.call::<_, _, ()>("Seek", &(offset_us,)).await?;
            Ok(())
        }

        pub async fn sample_player(
            &self,
            bus_name: &str,
        ) -> Result<Option<MprisSnapshot>, MprisError> {
            let props = Proxy::new(
                &self.conn,
                bus_name,
                MPRIS_PATH,
                "org.freedesktop.DBus.Properties",
            )
            .await?;

            let status_val: OwnedValue = props
                .call("Get", &(PLAYER_IFACE, "PlaybackStatus"))
                .await?;
            let status_str = String::try_from(status_val).unwrap_or_default();
            let status = match status_str.as_str() {
                "Playing" => PlaybackStatus::Playing,
                "Paused" => PlaybackStatus::Paused,
                _ => PlaybackStatus::Stopped,
            };
            if status == PlaybackStatus::Stopped {
                return Ok(None);
            }

            let pos_val: OwnedValue = props.call("Get", &(PLAYER_IFACE, "Position")).await?;
            let pos_us = i64::try_from(pos_val).unwrap_or(0).max(0) as u64;

            let meta_val: OwnedValue = props.call("Get", &(PLAYER_IFACE, "Metadata")).await?;
            let meta = HashMap::<String, OwnedValue>::try_from(meta_val).unwrap_or_default();
            let volume = props
                .call::<_, _, OwnedValue>("Get", &(PLAYER_IFACE, "Volume"))
                .await
                .ok()
                .and_then(|v| f64::try_from(v).ok())
                .filter(|v| v.is_finite())
                .map(|v| v.clamp(0.0, 1.0));

            let title = get_string(&meta, "xesam:title").unwrap_or_default();
            let artist = get_artist(&meta);
            let album = get_string(&meta, "xesam:album").unwrap_or_default();
            let duration_ms = get_duration_ms(&meta);
            let artwork_url = get_string(&meta, "mpris:artUrl");
            let track_id = meta
                .get("mpris:trackid")
                .and_then(|value| value.try_clone().ok())
                .and_then(|value| zbus::zvariant::OwnedObjectPath::try_from(value).ok())
                .map(|path| path.to_string())
                .or_else(|| get_string(&meta, "mpris:trackid"));

            let player_name = bus_name
                .strip_prefix(MPRIS_PREFIX)
                .unwrap_or(bus_name)
                .split('.')
                .next()
                .unwrap_or("player")
                .to_string();

            Ok(Some(MprisSnapshot {
                track: TrackInfo {
                    player_name,
                    bus_name: bus_name.to_string(),
                    title,
                    artist,
                    album,
                    duration_ms,
                    artwork_url,
                    track_id,
                },
                status,
                position_ms: pos_us / 1_000,
                volume,
            }))
        }
    }

    fn get_string(meta: &HashMap<String, OwnedValue>, key: &str) -> Option<String> {
        let val = meta.get(key)?;
        String::try_from(val.try_clone().ok()?).ok()
    }

    fn get_artist(meta: &HashMap<String, OwnedValue>) -> String {
        if let Some(val) = meta.get("xesam:artist") {
            if let Ok(cloned) = val.try_clone() {
                if let Ok(list) = Vec::<String>::try_from(cloned) {
                    return list.join(", ");
                }
            }
            if let Ok(cloned) = val.try_clone() {
                if let Ok(single) = String::try_from(cloned) {
                    return single;
                }
            }
        }
        String::new()
    }

    fn get_duration_ms(meta: &HashMap<String, OwnedValue>) -> Option<u64> {
        let val = meta.get("mpris:length")?;
        let cloned = val.try_clone().ok()?;
        if let Ok(us) = u64::try_from(cloned) {
            return Some(us / 1_000);
        }
        let cloned = val.try_clone().ok()?;
        if let Ok(us) = i64::try_from(cloned) {
            return (us > 0).then_some(us as u64 / 1_000);
        }
        None
    }
}

#[cfg(target_os = "linux")]
pub use linux_backend::{MprisError, MprisMonitor, MprisSnapshot};
