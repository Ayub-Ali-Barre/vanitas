use crate::models::Track;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{self, Receiver};
use std::thread;

pub struct SearchResult {
    pub query: String,
    pub tracks: Vec<Track>,
    pub error: Option<String>,
}

pub struct AudioFetchResult {
    pub track_id: String,
    pub path: Option<PathBuf>,
    pub stream_url: Option<String>,
    pub error: Option<String>,
}

pub struct YouTubeSearcher {
    rx: Option<Receiver<SearchResult>>,
    audio_rx: Option<Receiver<AudioFetchResult>>,
    pub loading: bool,
    pub fetching_audio_id: Option<String>,
    pub status_message: Option<String>,
}

impl YouTubeSearcher {
    pub fn new() -> Self {
        Self {
            rx: None,
            audio_rx: None,
            loading: false,
            fetching_audio_id: None,
            status_message: None,
        }
    }

    pub fn search(&mut self, query: &str) {
        let q = query.trim().to_string();
        if q.is_empty() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.loading = true;
        self.status_message = None;

        thread::spawn(move || {
            let res = fetch_ytmusic_tracks(&q);
            let msg = match res {
                Ok(tracks) => SearchResult {
                    query: q,
                    tracks,
                    error: None,
                },
                Err(e) => SearchResult {
                    query: q,
                    tracks: Vec::new(),
                    error: Some(e),
                },
            };
            let _ = tx.send(msg);
        });
    }

    pub fn fetch_audio(&mut self, track_id: &str, downloads_dir: &str) {
        let Some(video_id) = track_id.strip_prefix("yt:") else {
            return;
        };
        let dir = PathBuf::from(downloads_dir);
        let _ = std::fs::create_dir_all(&dir);

        // Kolla om filen redan finns cachad lokalt
        if let Some(existing) = find_cached_audio(&dir, video_id) {
            let (tx, rx) = mpsc::channel();
            let _ = tx.send(AudioFetchResult {
                track_id: track_id.to_string(),
                path: Some(existing),
                stream_url: None,
                error: None,
            });
            self.audio_rx = Some(rx);
            self.fetching_audio_id = Some(track_id.to_string());
            return;
        }

        let (tx, rx) = mpsc::channel();
        self.audio_rx = Some(rx);
        self.fetching_audio_id = Some(track_id.to_string());
        self.status_message = Some("Startar ljudström...".to_string());

        let tid = track_id.to_string();
        let vid = video_id.to_string();
        thread::spawn(move || {
            let res = resolve_stream_url(&vid);
            let msg = match res {
                Ok(url) => AudioFetchResult {
                    track_id: tid,
                    path: None,
                    stream_url: Some(url),
                    error: None,
                },
                Err(e) => AudioFetchResult {
                    track_id: tid,
                    path: None,
                    stream_url: None,
                    error: Some(e),
                },
            };
            let _ = tx.send(msg);
        });
    }

    pub fn poll(&mut self) -> Option<SearchResult> {
        if let Some(rx) = &self.rx {
            if let Ok(res) = rx.try_recv() {
                self.rx = None;
                self.loading = false;
                return Some(res);
            }
        }
        None
    }

    pub fn poll_audio(&mut self) -> Option<AudioFetchResult> {
        if let Some(rx) = &self.audio_rx {
            if let Ok(res) = rx.try_recv() {
                self.audio_rx = None;
                self.fetching_audio_id = None;
                if res.error.is_some() {
                    self.status_message = res.error.clone();
                } else {
                    self.status_message = None;
                }
                return Some(res);
            }
        }
        None
    }
}

pub fn find_cached_audio(dir: &Path, video_id: &str) -> Option<PathBuf> {
    for ext in ["mp3", "ogg", "flac", "wav"] {
        let p = dir.join(format!("{video_id}.{ext}"));
        if p.exists() {
            return Some(p);
        }
    }
    None
}

#[cfg(target_os = "windows")]
fn find_winget_exe(pkg_prefix: &str, exe_name: &str) -> Option<PathBuf> {
    let local = std::env::var("LOCALAPPDATA").ok()?;
    let pkgs = PathBuf::from(local).join("Microsoft\\WinGet\\Packages");
    for entry in std::fs::read_dir(pkgs).ok()?.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with(pkg_prefix) {
            let direct = entry.path().join(exe_name);
            if direct.exists() {
                return Some(direct);
            }
            if let Ok(sub) = std::fs::read_dir(entry.path()) {
                for s in sub.flatten() {
                    let bin = s.path().join("bin").join(exe_name);
                    if bin.exists() {
                        return Some(bin);
                    }
                    let flat = s.path().join(exe_name);
                    if flat.exists() {
                        return Some(flat);
                    }
                }
            }
        }
    }
    None
}

pub fn find_ffmpeg_exe() -> PathBuf {
    #[cfg(target_os = "windows")]
    if let Some(p) = find_winget_exe("yt-dlp.FFmpeg", "ffmpeg.exe") {
        return p;
    }
    PathBuf::from("ffmpeg")
}

pub fn find_ytdlp_exe() -> PathBuf {
    #[cfg(target_os = "windows")]
    if let Some(p) = find_winget_exe("yt-dlp.yt-dlp", "yt-dlp.exe") {
        return p;
    }
    PathBuf::from("yt-dlp")
}

pub fn find_deno_exe() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        return find_winget_exe("DenoLand.Deno", "deno.exe");
    }
    #[cfg(not(target_os = "windows"))]
    None
}

fn resolve_stream_url(video_id: &str) -> Result<String, String> {
    let url = format!("https://music.youtube.com/watch?v={video_id}");
    #[cfg(target_os = "windows")]
    use std::os::windows::process::CommandExt;
    let mut cmd = Command::new(find_ytdlp_exe());
    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000);

    let mut args = vec![
        "-g".to_string(),
        "-f".to_string(),
        "bestaudio".to_string(),
        "--no-playlist".to_string(),
        "--no-warnings".to_string(),
    ];
    #[cfg(target_os = "windows")]
    if let Some(deno) = find_winget_exe("DenoLand.Deno", "deno.exe") {
        args.push("--js-runtimes".to_string());
        args.push(format!("deno:{}", deno.to_string_lossy()));
    }
    args.push(url);

    let output = cmd
        .args(&args)
        .output()
        .map_err(|_| {
            "Kunde inte starta yt-dlp. Installera yt-dlp för att strömma YouTube-ljud.".to_string()
        })?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "yt-dlp fel: {}",
            err.lines().next().unwrap_or("okänt fel")
        ));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    stdout
        .lines()
        .find(|l| l.starts_with("http"))
        .map(|s| s.trim().to_string())
        .ok_or_else(|| "Kunde inte hitta direktlänk till ljudströmmen.".to_string())
}

pub fn find_ios_stream(video_id: &str) -> Option<(String, String)> {
    let ua = "com.google.ios.youtube/20.10.4 (iPhone16,2; U; CPU iOS 18_3_2 like Mac OS X)";
    let payload = json!({
        "videoId": video_id,
        "context": {
            "client": {
                "clientName": "IOS",
                "clientVersion": "20.10.4",
                "deviceMake": "Apple",
                "deviceModel": "iPhone16,2",
                "osName": "iPhone",
                "osVersion": "18.3.2.22D82",
                "hl": "en",
                "gl": "US"
            }
        }
    });

    let resp = ureq::post("https://www.youtube.com/youtubei/v1/player?prettyPrint=false")
        .set("Content-Type", "application/json")
        .set("User-Agent", ua)
        .timeout(std::time::Duration::from_secs(5))
        .send_json(payload)
        .ok()?;

    let json: Value = resp.into_json().ok()?;
    if json.pointer("/playabilityStatus/status").and_then(|v| v.as_str()) != Some("OK") {
        return None;
    }

    let formats = json
        .pointer("/streamingData/adaptiveFormats")
        .and_then(|v| v.as_array())?;

    // Föredra itag 251 (Opus) eller högsta bitrate audio/* med direkt-URL
    let mut best_url: Option<(u64, String)> = None;
    for fmt in formats {
        let mime = fmt.get("mimeType").and_then(|v| v.as_str()).unwrap_or("");
        if !mime.starts_with("audio/") {
            continue;
        }
        let Some(url) = fmt.get("url").and_then(|v| v.as_str()) else {
            continue;
        };
        let itag = fmt.get("itag").and_then(|v| v.as_u64()).unwrap_or(0);
        let bitrate = fmt.get("bitrate").and_then(|v| v.as_u64()).unwrap_or(0);
        let score = if itag == 251 { 10_000_000 + bitrate } else { bitrate };
        if best_url.as_ref().map(|(s, _)| score > *s).unwrap_or(true) {
            best_url = Some((score, url.to_string()));
        }
    }

    best_url.map(|(_, u)| (u, ua.to_string()))
}

pub fn fetch_range_bytes(url: &str, ua: &str, start: u64, end: u64) -> Option<Vec<u8>> {
    use std::io::Read;
    let range = format!("bytes={start}-{end}");
    let resp = ureq::get(url)
        .set("User-Agent", ua)
        .set("Range", &range)
        .timeout(std::time::Duration::from_secs(5))
        .call()
        .ok()?;
    let status = resp.status();
    if status != 200 && status != 206 {
        return None;
    }
    let mut buf = Vec::with_capacity((end - start + 1) as usize);
    resp.into_reader().read_to_end(&mut buf).ok()?;
    if buf.is_empty() {
        None
    } else {
        Some(buf)
    }
}

pub fn download_with_ytdlp(video_id: &str, dir: &Path) -> Result<PathBuf, String> {
    let out_tmpl = dir.join(format!("{video_id}.%(ext)s"));
    let url = format!("https://music.youtube.com/watch?v={video_id}");

    #[cfg(target_os = "windows")]
    use std::os::windows::process::CommandExt;
    let mut cmd = Command::new(find_ytdlp_exe());
    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW

    let mut args = vec![
        "-x".to_string(),
        "--audio-format".to_string(),
        "mp3".to_string(),
        "--audio-quality".to_string(),
        "4".to_string(),
        "--no-playlist".to_string(),
        "--no-warnings".to_string(),
        "-o".to_string(),
        out_tmpl.to_string_lossy().to_string(),
    ];
    #[cfg(target_os = "windows")]
    if let Some(ffmpeg_dir) = find_winget_exe("yt-dlp.FFmpeg", "ffmpeg.exe").and_then(|p| p.parent().map(|d| d.to_path_buf())) {
        args.push("--ffmpeg-location".to_string());
        args.push(ffmpeg_dir.to_string_lossy().to_string());
    }
    #[cfg(target_os = "windows")]
    if let Some(deno) = find_winget_exe("DenoLand.Deno", "deno.exe") {
        args.push("--js-runtimes".to_string());
        args.push(format!("deno:{}", deno.to_string_lossy()));
    }
    args.push(url);

    let output = cmd
        .args(&args)
        .output()
        .map_err(|_| {
            "Kunde inte starta yt-dlp. Installera yt-dlp för att strömma YouTube-ljud.".to_string()
        })?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        return Err(format!("yt-dlp fel: {}", err.lines().next().unwrap_or("okänt fel")));
    }

    find_cached_audio(dir, video_id)
        .ok_or_else(|| "Ljudfilen hittades inte efter hämtning (formatet kan behöva ffmpeg).".to_string())
}

pub fn search_first_track(query: &str) -> Option<Track> {
    fetch_ytmusic_tracks(query).ok().and_then(|mut v| {
        if v.is_empty() {
            None
        } else {
            Some(v.remove(0))
        }
    })
}

fn fetch_ytmusic_tracks(query: &str) -> Result<Vec<Track>, String> {
    let body = json!({
        "context": {
            "client": {
                "clientName": "WEB_REMIX",
                "clientVersion": "1.20241120.01.00",
                "hl": "sv",
                "gl": "SE"
            }
        },
        "query": query,
        "params": "EgWKAQIIAWoKEAMQBBAJEAoQBQ%3D%3D"
    });

    let resp = ureq::post("https://music.youtube.com/youtubei/v1/search?prettyPrint=false")
        .set("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .set("Content-Type", "application/json")
        .set("Origin", "https://music.youtube.com")
        .send_json(body)
        .map_err(|e| format!("Nätverksfel: {e}"))?;

    let json: Value = resp
        .into_json()
        .map_err(|e| format!("Kunde inte tolka svar: {e}"))?;

    let mut tracks = Vec::new();
    collect_tracks(&json, &mut tracks);
    Ok(tracks)
}

fn collect_tracks(val: &Value, out: &mut Vec<Track>) {
    if out.len() >= 20 {
        return;
    }
    if let Some(obj) = val.as_object() {
        if let Some(renderer) = obj.get("musicResponsiveListItemRenderer") {
            if let Some(track) = parse_renderer(renderer) {
                if !out.iter().any(|t| t.id == track.id) {
                    out.push(track);
                }
            }
        }
        for v in obj.values() {
            collect_tracks(v, out);
        }
    } else if let Some(arr) = val.as_array() {
        for v in arr {
            collect_tracks(v, out);
        }
    }
}

fn parse_renderer(r: &Value) -> Option<Track> {
    let video_id = r
        .pointer("/playlistItemData/videoId")
        .and_then(|v| v.as_str())
        .or_else(|| {
            r.pointer("/overlay/musicItemThumbnailOverlayRenderer/content/musicPlayButtonRenderer/playNavigationEndpoint/watchEndpoint/videoId")
                .and_then(|v| v.as_str())
        })?;

    let cols = r.get("flexColumns")?.as_array()?;
    let title = cols
        .first()
        .and_then(|c| c.pointer("/musicResponsiveListItemFlexColumnRenderer/text/runs/0/text"))
        .and_then(|v| v.as_str())?
        .to_string();

    let mut artist = String::from("Okänd artist");
    let mut album = String::from("YouTube Music");
    let mut duration_secs = 210_u32;

    if let Some(runs) = cols
        .get(1)
        .and_then(|c| c.pointer("/musicResponsiveListItemFlexColumnRenderer/text/runs"))
        .and_then(|v| v.as_array())
    {
        let parts: Vec<&str> = runs
            .iter()
            .filter_map(|run| run.get("text").and_then(|t| t.as_str()))
            .filter(|s| *s != " • " && *s != " · " && !s.trim().is_empty())
            .collect();

        if let Some(first) = parts.first() {
            artist = (*first).to_string();
        }
        for part in &parts {
            if let Some(secs) = parse_duration(part) {
                duration_secs = secs;
            }
        }
        if parts.len() >= 3 && parse_duration(parts[1]).is_none() {
            album = parts[1].to_string();
        }
    }

    let thumb_url = r
        .pointer("/thumbnail/musicThumbnailRenderer/thumbnail/thumbnails")
        .and_then(|v| v.as_array())
        .and_then(|arr| arr.last())
        .and_then(|t| t.get("url"))
        .and_then(|u| u.as_str())
        .map(|s| s.to_string())
        .or_else(|| Some(format!("https://i.ytimg.com/vi/{video_id}/hqdefault.jpg")));

    let color = color_from_id(video_id);
    Some(Track {
        id: format!("yt:{video_id}"),
        title,
        artist,
        album,
        duration_secs,
        cover_color: color,
        cover_url: thumb_url,
        liked: false,
        downloaded: false,
        local_path: None,
    })
}

fn parse_duration(s: &str) -> Option<u32> {
    let parts: Vec<&str> = s.trim().split(':').collect();
    match parts.len() {
        2 => {
            let m = parts[0].parse::<u32>().ok()?;
            let sec = parts[1].parse::<u32>().ok()?;
            Some(m * 60 + sec)
        }
        3 => {
            let h = parts[0].parse::<u32>().ok()?;
            let m = parts[1].parse::<u32>().ok()?;
            let sec = parts[2].parse::<u32>().ok()?;
            Some(h * 3600 + m * 60 + sec)
        }
        _ => None,
    }
}

fn color_from_id(id: &str) -> [u8; 3] {
    let bytes = id.as_bytes();
    let h1 = bytes.first().copied().unwrap_or(60);
    let h2 = bytes.get(1).copied().unwrap_or(90);
    let h3 = bytes.get(2).copied().unwrap_or(140);
    [
        40 + (h1 % 140),
        45 + (h2 % 130),
        70 + (h3 % 150),
    ]
}
