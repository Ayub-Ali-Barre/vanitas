use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Page {
    Home,
    Search,
    Library,
    Playlist(String),
    NowPlaying,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchFilter {
    All,
    Tracks,
    Albums,
    Artists,
    Playlists,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LibraryTab {
    Liked,
    Playlists,
    Artists,
    Downloaded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NowPlayingTab {
    Lyrics,
    Queue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepeatMode {
    Off,
    All,
    One,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Track {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration_secs: u32,
    pub cover_color: [u8; 3],
    #[serde(default)]
    pub cover_url: Option<String>,
    pub liked: bool,
    pub downloaded: bool,
    pub local_path: Option<PathBuf>,
}

impl Track {
    pub fn effective_cover_url(&self) -> Option<String> {
        if let Some(u) = &self.cover_url {
            if !u.is_empty() {
                return Some(u.clone());
            }
        }
        if let Some(vid) = self.id.strip_prefix("yt:") {
            return Some(format!("https://i.ytimg.com/vi/{vid}/hqdefault.jpg"));
        }
        None
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Playlist {
    pub id: String,
    pub name: String,
    pub cover_color: [u8; 3],
    pub track_ids: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct LyricLine {
    pub time_secs: f32,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AudioQuality {
    High,
    Medium,
    Low,
}

impl AudioQuality {
    pub fn label(&self) -> &'static str {
        match self {
            AudioQuality::High => "Hög",
            AudioQuality::Medium => "Medium",
            AudioQuality::Low => "Låg",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    Dark,
    Light,
    System,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub audio_device: String,
    pub quality: AudioQuality,
    pub normalize_volume: bool,
    pub theme: ThemeMode,
    #[serde(default = "default_true")]
    pub glass_effect: bool,
    pub discord_rpc: bool,
    pub downloads_dir: String,
    pub cache_mb: u32,
}

impl Default for Settings {
    fn default() -> Self {
        let dl = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Vanitas")
            .join("downloads")
            .to_string_lossy()
            .to_string();
        Self {
            audio_device: "Systemstandard".to_string(),
            quality: AudioQuality::High,
            normalize_volume: true,
            theme: ThemeMode::Dark,
            glass_effect: true,
            discord_rpc: false,
            downloads_dir: dl,
            cache_mb: 284,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LibraryData {
    pub tracks: Vec<Track>,
    pub playlists: Vec<Playlist>,
    pub search_history: Vec<String>,
}

impl LibraryData {
    pub fn playlist_cover_url(&self, pl: &Playlist) -> Option<String> {
        pl.track_ids
            .first()
            .and_then(|tid| self.tracks.iter().find(|t| &t.id == tid))
            .and_then(|t| t.effective_cover_url())
    }
}

impl Default for LibraryData {
    fn default() -> Self {
        Self {
            tracks: Vec::new(),
            playlists: Vec::new(),
            search_history: Vec::new(),
        }
    }
}
