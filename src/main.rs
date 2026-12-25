#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod icons;
mod lyrics;
mod models;
mod spotify;
mod storage;
mod theme;
mod ui;
mod youtube;

use audio::AudioEngine;
use eframe::egui;
use lyrics::{LyricsFetcher, LyricsState};
use models::{
    LibraryData, LibraryTab, NowPlayingTab, Page, Playlist, RepeatMode, SearchFilter, Settings,
    Track,
};
use spotify::SpotifyImporter;
use std::time::Duration;
use youtube::YouTubeSearcher;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 840.0])
            .with_min_inner_size([960.0, 640.0])
            .with_transparent(true)
            .with_title("Vanitas"),
        ..Default::default()
    };

    eframe::run_native(
        "Vanitas",
        options,
        Box::new(|cc| {
            let settings = storage::load_settings();
            theme::setup_fonts(&cc.egui_ctx);
            theme::apply_theme(&cc.egui_ctx, settings.theme, settings.glass_effect);
            Ok(Box::new(VanitasApp::new()))
        }),
    )
}

struct VanitasApp {
    page: Page,
    library: LibraryData,
    settings: Settings,
    audio: AudioEngine,
    lyrics_fetcher: LyricsFetcher,
    lyrics_state: LyricsState,
    youtube: YouTubeSearcher,
    spotify: SpotifyImporter,
    online_results: Vec<Track>,
    search_error: Option<String>,
    spotify_open: bool,
    spotify_input: String,

    current_track_id: Option<String>,
    queue: Vec<String>,
    history: Vec<String>,
    shuffle: bool,
    repeat: RepeatMode,

    search_query: String,
    search_filter: SearchFilter,
    focus_search: bool,

    library_tab: LibraryTab,
    now_playing_tab: NowPlayingTab,

    new_playlist_open: bool,
    new_playlist_draft: String,
    rename_active: bool,
    rename_buf: String,
    reorder_mode: bool,
}

impl VanitasApp {
    fn new() -> Self {
        let library = storage::load_library();
        let settings = storage::load_settings();
        let first_id = library.tracks.first().map(|t| t.id.clone());
        let queue = library.tracks.iter().skip(1).take(4).map(|t| t.id.clone()).collect();

        let mut app = Self {
            page: Page::Home,
            library,
            settings,
            audio: AudioEngine::new(),
            lyrics_fetcher: LyricsFetcher::new(),
            lyrics_state: LyricsState::Idle,
            youtube: YouTubeSearcher::new(),
            spotify: SpotifyImporter::new(),
            online_results: Vec::new(),
            search_error: None,
            spotify_open: false,
            spotify_input: String::new(),
            current_track_id: first_id,
            queue,
            history: Vec::new(),
            shuffle: false,
            repeat: RepeatMode::Off,
            search_query: String::new(),
            search_filter: SearchFilter::All,
            focus_search: false,
            library_tab: LibraryTab::Playlists,
            now_playing_tab: NowPlayingTab::Lyrics,
            new_playlist_open: false,
            new_playlist_draft: String::new(),
            rename_active: false,
            rename_buf: String::new(),
            reorder_mode: false,
        };

        if let Some(id) = app.current_track_id.clone() {
            if let Some(t) = app.find_track(&id).cloned() {
                app.lyrics_state = app.lyrics_fetcher.fetch_for_track(&t.id, &t.artist, &t.title);
            }
        }
        app
    }

    fn find_track(&self, id: &str) -> Option<&Track> {
        self.library
            .tracks
            .iter()
            .find(|t| t.id == id)
            .or_else(|| self.online_results.iter().find(|t| t.id == id))
    }

    fn ensure_track_in_library(&mut self, id: &str) -> Option<Track> {
        if let Some(t) = self.library.tracks.iter().find(|t| t.id == id) {
            return Some(t.clone());
        }
        if let Some(t) = self.online_results.iter().find(|t| t.id == id).cloned() {
            self.library.tracks.push(t.clone());
            storage::save_library(&self.library);
            return Some(t);
        }
        None
    }

    fn play_track(&mut self, id: &str) {
        self.play_track_internal(id, true);
    }

    fn play_track_internal(&mut self, id: &str, push_history: bool) {
        if let Some(track) = self.ensure_track_in_library(id) {
            if push_history {
                if let Some(prev) = self.current_track_id.clone() {
                    if prev != track.id {
                        self.history.push(prev);
                        if self.history.len() > 50 {
                            self.history.remove(0);
                        }
                    }
                }
            }
            self.current_track_id = Some(track.id.clone());
            self.lyrics_state =
                self.lyrics_fetcher
                    .fetch_for_track(&track.id, &track.artist, &track.title);
            if let Some(vid) = track.id.strip_prefix("yt:") {
                let cached = track
                    .local_path
                    .as_ref()
                    .filter(|p| {
                        p.exists()
                            && !p
                                .extension()
                                .and_then(|e| e.to_str())
                                .map(|e| e.eq_ignore_ascii_case("m4a"))
                                .unwrap_or(false)
                    })
                    .cloned()
                    .or_else(|| {
                        youtube::find_cached_audio(
                            std::path::Path::new(&self.settings.downloads_dir),
                            vid,
                        )
                    });
                if let Some(path) = cached {
                    self.audio.load_and_play(Some(&path), track.duration_secs);
                } else {
                    self.audio.load_and_stream_yt(
                        vid,
                        track.duration_secs,
                        0.0,
                        Some(std::path::Path::new(&self.settings.downloads_dir)),
                    );
                }
            } else {
                self.audio
                    .load_and_play(track.local_path.as_deref(), track.duration_secs);
            }
        }
    }

    fn play_next(&mut self) {
        if self.repeat == RepeatMode::One {
            if let Some(curr) = self.current_track_id.clone() {
                self.play_track_internal(&curr, false);
            }
            return;
        }
        if !self.queue.is_empty() {
            let idx = if self.shuffle && self.queue.len() > 1 {
                pseudo_rand_usize() % self.queue.len()
            } else {
                0
            };
            let next_id = self.queue.remove(idx);
            if self.repeat == RepeatMode::All {
                if let Some(curr) = self.current_track_id.clone() {
                    self.queue.push(curr);
                }
            }
            self.play_track_internal(&next_id, true);
        } else if self.repeat == RepeatMode::All {
            if let Some(curr) = self.current_track_id.clone() {
                self.play_track_internal(&curr, false);
            }
        } else {
            self.audio.stop();
        }
    }
}

impl eframe::App for VanitasApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Bakgrundspollning för hämtad låttext
        if let Some((tid, result)) = self.lyrics_fetcher.poll() {
            if self.current_track_id.as_deref() == Some(tid.as_str()) {
                self.lyrics_state = match result {
                    Some(lines) if !lines.is_empty() => LyricsState::Found(lines),
                    _ => LyricsState::NotFound,
                };
            }
        }

        // Bakgrundspollning för YouTube-sökning och ljudström
        if let Some(res) = self.youtube.poll() {
            if res.query == self.search_query.trim() {
                self.online_results = res.tracks;
                self.search_error = res.error;
            }
        }
        if let Some(audio_res) = self.youtube.poll_audio() {
            if let Some(path) = audio_res.path {
                if let Some(t) = self
                    .library
                    .tracks
                    .iter_mut()
                    .find(|t| t.id == audio_res.track_id)
                {
                    t.local_path = Some(path.clone());
                    t.downloaded = true;
                    let dur = t.duration_secs;
                    storage::save_library(&self.library);
                    if self.current_track_id.as_deref() == Some(audio_res.track_id.as_str()) {
                        self.audio.load_and_play(Some(&path), dur);
                    }
                }
            }
        }

        if let Some(sp_res) = self.spotify.poll() {
            if !sp_res.playlists.is_empty() {
                for (name, tracks) in sp_res.playlists {
                    let mut track_ids = Vec::new();
                    for t in tracks {
                        let id = t.id.clone();
                        if !self.library.tracks.iter().any(|x| x.id == id) {
                            self.library.tracks.push(t);
                        }
                        if !track_ids.contains(&id) {
                            track_ids.push(id);
                        }
                    }
                    let pl_id = format!("sp_{}", self.library.playlists.len() + 1);
                    self.library.playlists.push(Playlist {
                        id: pl_id.clone(),
                        name,
                        cover_color: [30, 180, 110],
                        track_ids,
                    });
                    self.page = Page::Playlist(pl_id);
                }
                storage::save_library(&self.library);
                self.spotify_open = false;
                self.spotify_input.clear();
            }
        }

        // Gå till nästa låt när nuvarande tar slut
        if self.audio.is_playing() && self.audio.is_finished() {
            self.play_next();
        }

        // Reaktiv omritning när musik spelas eller nätverksanrop pågår
        if self.audio.is_playing()
            || self.youtube.loading
            || self.youtube.fetching_audio_id.is_some()
            || self.spotify.importing
        {
            ctx.request_repaint_after(Duration::from_millis(250));
        }

        // Tangentbordsgenvägar (Ctrl+K = Sök, Space = Spela/Pausa, Vänster/Höger = Spola 5s)
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::K)) {
            self.page = Page::Search;
            self.focus_search = true;
        }
        if !ctx.wants_keyboard_input() {
            if ctx.input(|i| i.key_pressed(egui::Key::Space)) {
                if self.audio.is_playing() {
                    self.audio.set_playing(false);
                } else if self.audio.position_secs() == 0.0 {
                    if let Some(id) = self.current_track_id.clone() {
                        self.play_track(&id);
                    }
                } else {
                    self.audio.set_playing(true);
                }
            }
            if ctx.input(|i| i.key_pressed(egui::Key::ArrowLeft)) {
                let p = (self.audio.position_secs() - 5.0).max(0.0);
                self.audio.seek(p);
            }
            if ctx.input(|i| i.key_pressed(egui::Key::ArrowRight)) {
                let p = self.audio.position_secs() + 5.0;
                self.audio.seek(p);
            }
        }

        // Nedre spelarbar (88px)
        let pal = theme::palette();
        egui::TopBottomPanel::bottom("player_bar")
            .exact_height(88.0)
            .frame(
                egui::Frame::none()
                    .fill(pal.bg_sidebar)
                    .stroke(egui::Stroke::new(1.0_f32, pal.border_subtle))
                    .inner_margin(egui::Margin::symmetric(16.0, 10.0)),
            )
            .show(ctx, |ui| {
                let pos = self.audio.position_secs();
                let current_track = self
                    .current_track_id
                    .as_deref()
                    .and_then(|id| self.find_track(id));
                let act = ui::player_bar::show(
                    ui,
                    current_track,
                    self.audio.is_playing(),
                    pos,
                    self.shuffle,
                    self.repeat,
                    self.audio.volume(),
                    &self.page,
                    self.now_playing_tab,
                );

                if act.toggle_play {
                    if self.audio.is_playing() {
                        self.audio.set_playing(false);
                    } else if pos == 0.0 {
                        if let Some(id) = self.current_track_id.clone() {
                            self.play_track(&id);
                        }
                    } else {
                        self.audio.set_playing(true);
                    }
                }
                if act.prev {
                    if pos > 3.0 {
                        self.audio.seek(0.0);
                    } else if let Some(prev_id) = self.history.pop() {
                        if let Some(curr) = self.current_track_id.clone() {
                            self.queue.insert(0, curr);
                        }
                        self.play_track_internal(&prev_id, false);
                    } else if let Some(id) = self.current_track_id.clone() {
                        self.play_track_internal(&id, false);
                    }
                }
                if act.next {
                    self.play_next();
                }
                if act.toggle_shuffle {
                    self.shuffle = !self.shuffle;
                    if self.shuffle && self.queue.len() > 1 {
                        shuffle_vec(&mut self.queue);
                    }
                }
                if act.toggle_repeat {
                    self.repeat = match self.repeat {
                        RepeatMode::Off => RepeatMode::All,
                        RepeatMode::All => RepeatMode::One,
                        RepeatMode::One => RepeatMode::Off,
                    };
                }
                if act.toggle_like {
                    if let Some(id) = &self.current_track_id {
                        if let Some(t) = self.library.tracks.iter_mut().find(|t| &t.id == id) {
                            t.liked = !t.liked;
                        }
                        storage::save_library(&self.library);
                    }
                }
                if let Some(s) = act.seek_secs {
                    self.audio.seek(s);
                }
                if let Some(v) = act.set_volume {
                    self.audio.set_volume(v);
                }
                if let Some(tab) = act.open_now_playing {
                    if self.page == Page::NowPlaying && self.now_playing_tab == tab {
                        self.page = Page::Home;
                    } else {
                        self.now_playing_tab = tab;
                        self.page = Page::NowPlaying;
                    }
                }
            });

        // Vänster sidomeny (216px)
        egui::SidePanel::left("sidebar")
            .exact_width(216.0)
            .resizable(false)
            .frame(
                egui::Frame::none()
                    .fill(pal.bg_sidebar)
                    .stroke(egui::Stroke::new(1.0_f32, pal.border_subtle))
                    .inner_margin(egui::Margin::symmetric(14.0, 18.0)),
            )
            .show(ctx, |ui| {
                let act = ui::sidebar::show(
                    ui,
                    &self.page,
                    &self.library,
                    &mut self.new_playlist_open,
                    &mut self.new_playlist_draft,
                );
                if let Some(p) = act.navigate {
                    self.page = p;
                    self.rename_active = false;
                }
                if let Some(name) = act.create_playlist_name {
                    let pl = ui::sidebar::make_playlist(name, self.library.playlists.len() + 1);
                    let id = pl.id.clone();
                    self.library.playlists.push(pl);
                    storage::save_library(&self.library);
                    self.page = Page::Playlist(id);
                }
            });

        // Huvudyta
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(pal.bg_main)
                    .inner_margin(egui::Margin::symmetric(34.0, 28.0)),
            )
            .show(ctx, |ui| {
                if let Some(status) = &self.youtube.status_message {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(status)
                                .size(12.5)
                                .color(pal.accent_orange),
                        );
                    });
                    ui.add_space(6.0);
                }
                egui::ScrollArea::vertical().show(ui, |ui| {
                    match self.page.clone() {
                        Page::Home => {
                            let act = ui::home::show(ui, &self.library);
                            if let Some(id) = act.play_track_id {
                                self.play_track(&id);
                            }
                            if let Some(p) = act.navigate {
                                self.page = p;
                            }
                        }
                        Page::Search => {
                            let act = ui::search::show(
                                ui,
                                &mut self.search_query,
                                &mut self.search_filter,
                                &self.library,
                                &self.online_results,
                                self.youtube.loading,
                                self.search_error.as_deref(),
                                &mut self.focus_search,
                                self.current_track_id.as_deref(),
                            );
                            if let Some(q) = act.submit_youtube_search {
                                self.search_error = None;
                                if !self.library.search_history.contains(&q) {
                                    self.library.search_history.insert(0, q.clone());
                                    storage::save_library(&self.library);
                                }
                                self.youtube.search(&q);
                            }
                            if let Some(id) = act.play_track_id {
                                let q = self.search_query.trim().to_string();
                                if !q.is_empty() && !self.library.search_history.contains(&q) {
                                    self.library.search_history.insert(0, q);
                                    storage::save_library(&self.library);
                                }
                                self.play_track(&id);
                            }
                            if let Some(id) = act.queue_track_id {
                                self.ensure_track_in_library(&id);
                                self.queue.push(id);
                            }
                            if let Some((tid, pid)) = act.add_to_playlist {
                                self.ensure_track_in_library(&tid);
                                if let Some(pl) =
                                    self.library.playlists.iter_mut().find(|p| p.id == pid)
                                {
                                    if !pl.track_ids.contains(&tid) {
                                        pl.track_ids.push(tid);
                                        storage::save_library(&self.library);
                                    }
                                }
                            }
                            if let Some(id) = act.toggle_download_id {
                                self.ensure_track_in_library(&id);
                                if id.starts_with("yt:") {
                                    self.youtube.fetch_audio(&id, &self.settings.downloads_dir);
                                } else if let Some(t) =
                                    self.library.tracks.iter_mut().find(|t| t.id == id)
                                {
                                    t.downloaded = !t.downloaded;
                                    storage::save_library(&self.library);
                                }
                            }
                            if let Some(idx) = act.remove_history_idx {
                                if idx < self.library.search_history.len() {
                                    self.library.search_history.remove(idx);
                                    storage::save_library(&self.library);
                                }
                            }
                            if act.clear_history {
                                self.library.search_history.clear();
                                storage::save_library(&self.library);
                            }
                        }
                        Page::Library => {
                            let act = ui::library::show_library(
                                ui,
                                &mut self.library_tab,
                                &self.library,
                                &mut self.spotify_open,
                                &mut self.spotify_input,
                                self.spotify.importing,
                                self.spotify.status.as_deref(),
                            );
                            if let Some(p) = act.navigate {
                                self.page = p;
                            }
                            if let Some(input) = act.import_spotify {
                                self.spotify.import(&input);
                            }
                            if let Some(artist) = act.search_artist {
                                self.search_query = artist;
                                self.search_filter = SearchFilter::Artists;
                                self.page = Page::Search;
                            }
                            if let Some(id) = act.play_track_id {
                                self.play_track(&id);
                            }
                            if let Some(id) = act.toggle_like_id {
                                if let Some(t) =
                                    self.library.tracks.iter_mut().find(|t| t.id == id)
                                {
                                    t.liked = !t.liked;
                                    storage::save_library(&self.library);
                                }
                            }
                            if act.open_new_playlist {
                                self.new_playlist_open = true;
                            }
                        }
                        Page::Playlist(pid) => {
                            let act = ui::library::show_playlist(
                                ui,
                                &pid,
                                &self.library,
                                &mut self.rename_active,
                                &mut self.rename_buf,
                                &mut self.reorder_mode,
                            );
                            if let Some(p) = act.navigate {
                                self.page = p;
                            }
                            if let Some(id) = act.play_track_id {
                                self.play_track(&id);
                            }
                            if let Some((pl_id, do_shuffle)) = act.play_playlist_id {
                                if let Some(pl) =
                                    self.library.playlists.iter().find(|p| p.id == pl_id).cloned()
                                {
                                    let mut ids = pl.track_ids;
                                    if do_shuffle {
                                        self.shuffle = true;
                                        shuffle_vec(&mut ids);
                                    }
                                    if let Some(first) = ids.first().cloned() {
                                        self.queue = ids.into_iter().skip(1).collect();
                                        self.play_track(&first);
                                    }
                                }
                            }
                            if let Some(id) = act.toggle_like_id {
                                if let Some(t) =
                                    self.library.tracks.iter_mut().find(|t| t.id == id)
                                {
                                    t.liked = !t.liked;
                                    storage::save_library(&self.library);
                                }
                            }
                            if let Some((pl_id, idx)) = act.remove_from_playlist {
                                if let Some(pl) =
                                    self.library.playlists.iter_mut().find(|p| p.id == pl_id)
                                {
                                    if idx < pl.track_ids.len() {
                                        pl.track_ids.remove(idx);
                                        storage::save_library(&self.library);
                                    }
                                }
                            }
                            if let Some((pl_id, new_name)) = act.rename_playlist {
                                if let Some(pl) =
                                    self.library.playlists.iter_mut().find(|p| p.id == pl_id)
                                {
                                    pl.name = new_name;
                                    storage::save_library(&self.library);
                                }
                            }
                            if let Some((pl_id, idx, delta)) = act.move_track {
                                if let Some(pl) =
                                    self.library.playlists.iter_mut().find(|p| p.id == pl_id)
                                {
                                    let target = (idx as isize + delta) as usize;
                                    if target < pl.track_ids.len() {
                                        pl.track_ids.swap(idx, target);
                                        storage::save_library(&self.library);
                                    }
                                }
                            }
                            if let Some(del_id) = act.delete_playlist_id {
                                self.library.playlists.retain(|p| p.id != del_id);
                                storage::save_library(&self.library);
                                self.page = Page::Library;
                            }
                        }
                        Page::NowPlaying => {
                            let pos = self.audio.position_secs();
                            let current_track = self
                                .current_track_id
                                .as_deref()
                                .and_then(|id| self.library.tracks.iter().find(|t| t.id == id));
                            let act = ui::now_playing::show(
                                ui,
                                &mut self.now_playing_tab,
                                current_track,
                                pos,
                                &self.lyrics_state,
                                &self.queue,
                                &self.library,
                            );
                            if let Some(s) = act.seek_secs {
                                self.audio.seek(s);
                            }
                            if let Some(id) = act.play_track_id {
                                self.play_track(&id);
                            }
                            if let Some(idx) = act.remove_queue_idx {
                                if idx < self.queue.len() {
                                    self.queue.remove(idx);
                                }
                            }
                            if let Some((idx, delta)) = act.move_queue {
                                let target = (idx as isize + delta) as usize;
                                if target < self.queue.len() {
                                    self.queue.swap(idx, target);
                                }
                            }
                            if act.clear_queue {
                                self.queue.clear();
                            }
                        }
                        Page::Settings => {
                            let act = ui::settings::show(ui, &mut self.settings);
                            if act.changed {
                                theme::apply_theme(ctx, self.settings.theme, self.settings.glass_effect);
                                storage::save_settings(&self.settings);
                            }
                            if act.clear_cache {
                                self.settings.cache_mb = 0;
                                storage::save_settings(&self.settings);
                            }
                        }
                    }
                });
            });
    }
}

fn pseudo_rand_usize() -> usize {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(1);
    let mut x = (nanos as u64) ^ ((nanos >> 64) as u64);
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    x as usize
}

fn shuffle_vec(items: &mut [String]) {
    let len = items.len();
    if len <= 1 {
        return;
    }
    let mut seed = pseudo_rand_usize() as u64;
    for i in (1..len).rev() {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let j = (seed as usize) % (i + 1);
        items.swap(i, j);
    }
}
