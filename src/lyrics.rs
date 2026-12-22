use crate::models::LyricLine;
use serde::Deserialize;
use std::sync::mpsc::{self, Receiver};
use std::thread;

#[derive(Deserialize)]
struct LrcLibResponse {
    #[serde(rename = "syncedLyrics")]
    synced_lyrics: Option<String>,
    #[serde(rename = "plainLyrics")]
    plain_lyrics: Option<String>,
}

pub enum LyricsState {
    Idle,
    Loading,
    Found(Vec<LyricLine>),
    NotFound,
}

pub struct LyricsFetcher {
    rx: Option<Receiver<(String, Option<Vec<LyricLine>>)>>,
}

impl LyricsFetcher {
    pub fn new() -> Self {
        Self { rx: None }
    }

    pub fn fetch_for_track(&mut self, track_id: &str, artist: &str, title: &str) -> LyricsState {
        // Inbyggd demotext för Figma-spåret så synkad text kan testas direkt offline
        if track_id == "t1" {
            return LyricsState::Found(vec![
                LyricLine { time_secs: 65.0, text: "Staden håller andan".into() },
                LyricLine { time_secs: 74.0, text: "Vi följer ljuset genom glas".into() },
                LyricLine { time_secs: 84.0, text: "Mellan stationer är allting stilla".into() },
                LyricLine { time_secs: 93.0, text: "Och inga klockor håller kvar oss".into() },
                LyricLine { time_secs: 104.0, text: "Vi hinner fram till nästa ljus".into() },
            ]);
        }
        if track_id == "t6" {
            return LyricsState::NotFound;
        }

        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        let id = track_id.to_string();
        let artist_q = url_encode(artist);
        let title_q = url_encode(title);

        thread::spawn(move || {
            let url = format!(
                "https://lrclib.net/api/get?artist_name={}&track_name={}",
                artist_q, title_q
            );
            let parsed = ureq::get(&url)
                .set("User-Agent", "Vanitas/0.1.0")
                .call()
                .ok()
                .and_then(|resp| resp.into_json::<LrcLibResponse>().ok())
                .and_then(|body| {
                    if let Some(synced) = body.synced_lyrics {
                        let lines = parse_lrc(&synced);
                        if !lines.is_empty() {
                            return Some(lines);
                        }
                    }
                    body.plain_lyrics.map(|plain| {
                        plain
                            .lines()
                            .filter(|l| !l.trim().is_empty())
                            .enumerate()
                            .map(|(i, l)| LyricLine {
                                time_secs: (i as f32) * 5.0,
                                text: l.trim().to_string(),
                            })
                            .collect()
                    })
                });
            let _ = tx.send((id, parsed));
        });

        LyricsState::Loading
    }

    pub fn poll(&mut self) -> Option<(String, Option<Vec<LyricLine>>)> {
        if let Some(rx) = &self.rx {
            if let Ok(res) = rx.try_recv() {
                self.rx = None;
                return Some(res);
            }
        }
        None
    }
}

fn parse_lrc(raw: &str) -> Vec<LyricLine> {
    let mut lines = Vec::new();
    for line in raw.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix('[') {
            if let Some((ts, text)) = rest.split_once(']') {
                if let Some((m, s)) = ts.split_once(':') {
                    if let (Ok(min), Ok(sec)) = (m.parse::<f32>(), s.parse::<f32>()) {
                        let clean = text.trim();
                        if !clean.is_empty() {
                            lines.push(LyricLine {
                                time_secs: min * 60.0 + sec,
                                text: clean.to_string(),
                            });
                        }
                    }
                }
            }
        }
    }
    lines
}

fn url_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}
