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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Track {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration_secs: u32,
    pub cover_color: [u8; 3],
    pub liked: bool,
    pub downloaded: bool,
    pub local_path: Option<PathBuf>,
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

impl Default for LibraryData {
    fn default() -> Self {
        let tracks = vec![
            Track {
                id: "t1".into(),
                title: "Mellan stationer".into(),
                artist: "Neonvik".into(),
                album: "Sen trafik".into(),
                duration_secs: 201,
                cover_color: [108, 56, 214],
                liked: true,
                downloaded: true,
                local_path: None,
            },
            Track {
                id: "t2".into(),
                title: "Midnattssol".into(),
                artist: "Sanna Vale".into(),
                album: "Röd horisont".into(),
                duration_secs: 248,
                cover_color: [196, 68, 28],
                liked: false,
                downloaded: true,
                local_path: None,
            },
            Track {
                id: "t3".into(),
                title: "Blå timmen".into(),
                artist: "Eko Park".into(),
                album: "Fönster mot kajen".into(),
                duration_secs: 222,
                cover_color: [44, 96, 158],
                liked: true,
                downloaded: false,
                local_path: None,
            },
            Track {
                id: "t4".into(),
                title: "Ljudet av regn".into(),
                artist: "Mira Linde".into(),
                album: "Grönt glas".into(),
                duration_secs: 236,
                cover_color: [54, 118, 62],
                liked: false,
                downloaded: true,
                local_path: None,
            },
            Track {
                id: "t5".into(),
                title: "Över taken".into(),
                artist: "Vinterhamn".into(),
                album: "Gamla stan".into(),
                duration_secs: 252,
                cover_color: [46, 108, 122],
                liked: true,
                downloaded: false,
                local_path: None,
            },
            Track {
                id: "t6".into(),
                title: "Där vi landar".into(),
                artist: "Alva Norr".into(),
                album: "Första ljuset".into(),
                duration_secs: 234,
                cover_color: [144, 98, 112],
                liked: false,
                downloaded: true,
                local_path: None,
            },
            Track {
                id: "t7".into(),
                title: "Andra sidan".into(),
                artist: "Neonvik".into(),
                album: "Sen trafik".into(),
                duration_secs: 213,
                cover_color: [158, 34, 48],
                liked: false,
                downloaded: false,
                local_path: None,
            },
            Track {
                id: "t8".into(),
                title: "Nattbuss".into(),
                artist: "Neonvik".into(),
                album: "Hållplats 03".into(),
                duration_secs: 228,
                cover_color: [32, 114, 118],
                liked: false,
                downloaded: false,
                local_path: None,
            },
        ];

        let playlists = vec![
            Playlist {
                id: "p1".into(),
                name: "Nattlinjen".into(),
                cover_color: [108, 56, 214],
                track_ids: vec!["t1", "t2", "t3", "t4", "t5", "t6"]
                    .into_iter()
                    .map(String::from)
                    .collect(),
            },
            Playlist {
                id: "p2".into(),
                name: "Söndag i stereo".into(),
                cover_color: [46, 108, 122],
                track_ids: vec!["t3", "t4", "t5", "t6"]
                    .into_iter()
                    .map(String::from)
                    .collect(),
            },
            Playlist {
                id: "p3".into(),
                name: "Långsam start".into(),
                cover_color: [44, 72, 112],
                track_ids: vec!["t2", "t4", "t6"]
                    .into_iter()
                    .map(String::from)
                    .collect(),
            },
        ];

        Self {
            tracks,
            playlists,
            search_history: vec![
                "Neonvik".into(),
                "Blå timmen".into(),
                "svensk drömpop".into(),
                "Mira Linde".into(),
            ],
        }
    }
}
