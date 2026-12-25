use crate::models::Track;
use crate::youtube;
use serde_json::Value;
use std::fs;
use std::sync::mpsc::{self, Receiver};
use std::thread;

pub struct SpotifyImportResult {
    pub playlists: Vec<(String, Vec<Track>)>,
    pub error: Option<String>,
}

pub struct SpotifyImporter {
    rx: Option<Receiver<SpotifyImportResult>>,
    pub importing: bool,
    pub status: Option<String>,
}

impl SpotifyImporter {
    pub fn new() -> Self {
        Self {
            rx: None,
            importing: false,
            status: None,
        }
    }

    pub fn import(&mut self, input: &str) {
        let trimmed = input.trim().trim_matches('"').to_string();
        if trimmed.is_empty() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.importing = true;
        self.status = Some("Importerar från Spotify och matchar låtar...".to_string());

        thread::spawn(move || {
            let res = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
                import_from_url(&trimmed)
            } else {
                import_from_json_file(&trimmed)
            };

            let msg = match res {
                Ok(playlists) => SpotifyImportResult {
                    playlists,
                    error: None,
                },
                Err(e) => SpotifyImportResult {
                    playlists: Vec::new(),
                    error: Some(e),
                },
            };
            let _ = tx.send(msg);
        });
    }

    pub fn poll(&mut self) -> Option<SpotifyImportResult> {
        if let Some(rx) = &self.rx {
            if let Ok(res) = rx.try_recv() {
                self.rx = None;
                self.importing = false;
                self.status = res.error.clone();
                return Some(res);
            }
        }
        None
    }
}

fn import_from_url(url: &str) -> Result<Vec<(String, Vec<Track>)>, String> {
    let playlist_id = extract_playlist_id(url)
        .ok_or_else(|| "Kunde inte hitta ett Spotify spellist-ID i länken.".to_string())?;

    let embed_url = format!("https://open.spotify.com/embed/playlist/{playlist_id}");
    let html = ureq::get(&embed_url)
        .set("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .call()
        .map_err(|e| format!("Kunde inte hämta Spotify-spellistan: {e}"))?
        .into_string()
        .map_err(|e| format!("Kunde inte läsa svar från Spotify: {e}"))?;

    let next_data = extract_next_data(&html)
        .ok_or_else(|| "Kunde inte tolka låtlistan från Spotify-sidan.".to_string())?;
    let json: Value =
        serde_json::from_str(&next_data).map_err(|e| format!("Ogiltig Spotify-JSON: {e}"))?;

    let entity = json
        .pointer("/props/pageProps/state/data/entity")
        .ok_or_else(|| "Hittade inga spellistedata i svaret.".to_string())?;

    let name = entity
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("Spotify-spellista")
        .to_string();

    let mut raw_tracks = Vec::new();
    if let Some(list) = entity.get("trackList").and_then(|v| v.as_array()) {
        for item in list {
            let title = item.get("title").and_then(|v| v.as_str()).unwrap_or("");
            let artist = item.get("subtitle").and_then(|v| v.as_str()).unwrap_or("");
            if !title.is_empty() {
                raw_tracks.push((title.to_string(), artist.to_string()));
            }
        }
    }

    if raw_tracks.is_empty() {
        return Err("Spellistan verkar vara tom eller privat.".to_string());
    }

    let resolved = resolve_tracks_on_youtube(raw_tracks);
    Ok(vec![(name, resolved)])
}

fn import_from_json_file(path: &str) -> Result<Vec<(String, Vec<Track>)>, String> {
    let raw = fs::read_to_string(path)
        .map_err(|e| format!("Kunde inte läsa filen '{path}': {e}"))?;
    let json: Value =
        serde_json::from_str(&raw).map_err(|e| format!("Ogiltig JSON-fil: {e}"))?;

    let mut out = Vec::new();

    // Format 1: Spotify data export Playlist1.json -> { "playlists": [ { "name": "...", "items": [ { "track": { "trackName": "...", "artistName": "..." } } ] } ] }
    if let Some(playlists) = json.get("playlists").and_then(|v| v.as_array()) {
        for pl in playlists {
            let name = pl
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("Importerad spellista")
                .to_string();
            let mut raw_tracks = Vec::new();
            if let Some(items) = pl.get("items").and_then(|v| v.as_array()) {
                for item in items {
                    if let Some(t) = item.get("track") {
                        let title = t.get("trackName").and_then(|v| v.as_str()).unwrap_or("");
                        let artist = t.get("artistName").and_then(|v| v.as_str()).unwrap_or("");
                        if !title.is_empty() {
                            raw_tracks.push((title.to_string(), artist.to_string()));
                        }
                    }
                }
            }
            if !raw_tracks.is_empty() {
                out.push((name, resolve_tracks_on_youtube(raw_tracks)));
            }
        }
    } else if let Some(tracks_arr) = json.get("tracks").and_then(|v| v.as_array()) {
        // Format 2: YourLibrary.json -> { "tracks": [ { "artist": "...", "track": "..." } ] }
        let mut raw_tracks = Vec::new();
        for t in tracks_arr {
            let title = t.get("track").and_then(|v| v.as_str()).unwrap_or("");
            let artist = t.get("artist").and_then(|v| v.as_str()).unwrap_or("");
            if !title.is_empty() {
                raw_tracks.push((title.to_string(), artist.to_string()));
            }
        }
        if !raw_tracks.is_empty() {
            out.push(("Spotify-bibliotek".to_string(), resolve_tracks_on_youtube(raw_tracks)));
        }
    }

    if out.is_empty() {
        return Err("Hittade inga låtar i JSON-filen (stöder Playlist1.json och YourLibrary.json).".to_string());
    }
    Ok(out)
}

fn resolve_tracks_on_youtube(raw_tracks: Vec<(String, String)>) -> Vec<Track> {
    let mut resolved = Vec::new();
    // Begränsa till max 25 låtar per import så det går snabbt och smidigt
    for (i, (title, artist)) in raw_tracks.into_iter().take(25).enumerate() {
        let query = if artist.is_empty() {
            title.clone()
        } else {
            format!("{title} {artist}")
        };
        if let Some(yt_track) = youtube::search_first_track(&query) {
            resolved.push(yt_track);
        } else {
            resolved.push(Track {
                id: format!("sp_{i}_{}", title.len()),
                title,
                artist: if artist.is_empty() {
                    "Okänd artist".to_string()
                } else {
                    artist
                },
                album: "Spotify-import".to_string(),
                duration_secs: 200,
                cover_color: [30, 180, 110],
                cover_url: None,
                liked: false,
                downloaded: false,
                local_path: None,
            });
        }
    }
    resolved
}

fn extract_playlist_id(url: &str) -> Option<&str> {
    let idx = url.find("/playlist/")?;
    let rest = &url[idx + "/playlist/".len()..];
    let id = rest.split(&['?', '/', '&', '#'][..]).next()?;
    if id.is_empty() {
        None
    } else {
        Some(id)
    }
}

fn extract_next_data(html: &str) -> Option<String> {
    let marker = r#"<script id="__NEXT_DATA__" type="application/json">"#;
    let start = html.find(marker)? + marker.len();
    let end = html[start..].find("</script>")?;
    Some(html[start..start + end].to_string())
}
