use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};
use std::fs::File;
use std::io::{BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Default)]
struct StreamChildren {
    ff: Option<Child>,
}

impl StreamChildren {
    fn kill_all(&mut self) {
        if let Some(mut c) = self.ff.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

enum StreamPhase {
    WaitingPreview,
    Preview,
    Full,
    Done,
}

struct PcmStreamSource {
    reader: Option<BufReader<ChildStdout>>,
    preview_rx: Option<Receiver<Option<ChildStdout>>>,
    full_rx: Option<Receiver<Result<PathBuf, String>>>,
    children: Arc<Mutex<StreamChildren>>,
    cancel: Arc<AtomicBool>,
    buffering: Arc<AtomicBool>,
    phase: StreamPhase,
    samples_emitted: u64,
    start_offset_secs: f64,
    buf: Vec<i16>,
    pos: usize,
    total_duration: Option<Duration>,
}

impl PcmStreamSource {
    fn new(
        preview_rx: Option<Receiver<Option<ChildStdout>>>,
        full_rx: Option<Receiver<Result<PathBuf, String>>>,
        children: Arc<Mutex<StreamChildren>>,
        cancel: Arc<AtomicBool>,
        buffering: Arc<AtomicBool>,
        start_offset_secs: f64,
        total_duration: Option<Duration>,
    ) -> Self {
        let phase = if preview_rx.is_some() {
            StreamPhase::WaitingPreview
        } else {
            StreamPhase::Preview
        };
        Self {
            reader: None,
            preview_rx,
            full_rx,
            children,
            cancel,
            buffering,
            phase,
            samples_emitted: 0,
            start_offset_secs,
            buf: Vec::with_capacity(2048),
            pos: 0,
            total_duration,
        }
    }

    fn start_full_phase(&mut self) -> bool {
        if self.cancel.load(Ordering::Relaxed) {
            return false;
        }
        let Some(rx) = self.full_rx.take() else {
            return false;
        };
        let Ok(Ok(mp3_path)) = rx.recv() else {
            return false;
        };
        if self.cancel.load(Ordering::Relaxed) {
            return false;
        }

        let seek_secs = self.start_offset_secs + (self.samples_emitted as f64 / 88200.0);
        #[cfg(target_os = "windows")]
        use std::os::windows::process::CommandExt;
        let mut ff_cmd = Command::new(crate::youtube::find_ffmpeg_exe());
        #[cfg(target_os = "windows")]
        ff_cmd.creation_flags(0x08000000);

        let mut args = Vec::new();
        if seek_secs > 0.25 {
            args.push("-ss".to_string());
            args.push(format!("{:.3}", seek_secs));
        }
        args.extend([
            "-i".to_string(),
            mp3_path.to_string_lossy().to_string(),
            "-vn".to_string(),
            "-f".to_string(),
            "s16le".to_string(),
            "-ac".to_string(),
            "2".to_string(),
            "-ar".to_string(),
            "44100".to_string(),
            "pipe:1".to_string(),
        ]);

        if let Ok(mut child) = ff_cmd
            .args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
        {
            if let Some(stdout) = child.stdout.take() {
                if let Ok(mut guard) = self.children.lock() {
                    guard.kill_all();
                    guard.ff = Some(child);
                }
                self.reader = Some(BufReader::with_capacity(16384, stdout));
                self.phase = StreamPhase::Full;
                return true;
            }
            let _ = child.kill();
        }
        false
    }
}

impl Drop for PcmStreamSource {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
        self.buffering.store(false, Ordering::Relaxed);
        if let Ok(mut guard) = self.children.lock() {
            guard.kill_all();
        }
    }
}

impl Iterator for PcmStreamSource {
    type Item = i16;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if self.cancel.load(Ordering::Relaxed) {
                self.buffering.store(false, Ordering::Relaxed);
                return None;
            }

            if self.pos < self.buf.len() {
                let sample = self.buf[self.pos];
                self.pos += 1;
                self.samples_emitted += 1;
                return Some(sample);
            }

            match self.phase {
                StreamPhase::WaitingPreview => {
                    if let Some(rx) = self.preview_rx.take() {
                        if let Ok(Some(stdout)) = rx.recv() {
                            self.reader = Some(BufReader::with_capacity(16384, stdout));
                            self.phase = StreamPhase::Preview;
                            continue;
                        }
                    }
                    if !self.start_full_phase() {
                        self.phase = StreamPhase::Done;
                        self.buffering.store(false, Ordering::Relaxed);
                        return None;
                    }
                }
                StreamPhase::Preview | StreamPhase::Full => {
                    self.buf.clear();
                    self.pos = 0;
                    let mut raw = [0u8; 4096];
                    let read_res = match &mut self.reader {
                        Some(r) => r.read(&mut raw),
                        None => Ok(0),
                    };
                    match read_res {
                        Ok(0) | Err(_) => {
                            self.reader = None;
                            if matches!(self.phase, StreamPhase::Preview) && self.start_full_phase() {
                                continue;
                            }
                            self.phase = StreamPhase::Done;
                            self.buffering.store(false, Ordering::Relaxed);
                            if let Ok(mut guard) = self.children.lock() {
                                guard.kill_all();
                            }
                            return None;
                        }
                        Ok(n) => {
                            self.buffering.store(false, Ordering::Relaxed);
                            let usable = n - (n % 2);
                            for chunk in raw[..usable].chunks_exact(2) {
                                self.buf.push(i16::from_le_bytes([chunk[0], chunk[1]]));
                            }
                            if self.buf.is_empty() {
                                continue;
                            }
                        }
                    }
                }
                StreamPhase::Done => {
                    self.buffering.store(false, Ordering::Relaxed);
                    return None;
                }
            }
        }
    }
}

impl Source for PcmStreamSource {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> u16 {
        2
    }

    fn sample_rate(&self) -> u32 {
        44100
    }

    fn total_duration(&self) -> Option<Duration> {
        self.total_duration
    }
}

/// Lättviktig ljudmotor baserad på rodio, med strömmande ffmpeg-PCM och mjuk fallback-timer.
pub struct AudioEngine {
    _stream: Option<OutputStream>,
    stream_handle: Option<OutputStreamHandle>,
    sink: Option<Sink>,
    playing: bool,
    volume: f32,
    elapsed_accum: Duration,
    last_tick: Option<Instant>,
    total_duration: Duration,
    has_real_audio: bool,
    stream_video_id: Option<String>,
    stream_cache_dir: Option<PathBuf>,
    stream_children: Option<Arc<Mutex<StreamChildren>>>,
    stream_cancel: Option<Arc<AtomicBool>>,
    buffering: Arc<AtomicBool>,
}

impl AudioEngine {
    pub fn new() -> Self {
        let (stream, stream_handle) = match OutputStream::try_default() {
            Ok((s, h)) => (Some(s), Some(h)),
            Err(_) => (None, None),
        };
        Self {
            _stream: stream,
            stream_handle,
            sink: None,
            playing: false,
            volume: 0.75,
            elapsed_accum: Duration::ZERO,
            last_tick: None,
            total_duration: Duration::ZERO,
            has_real_audio: false,
            stream_video_id: None,
            stream_cache_dir: None,
            stream_children: None,
            stream_cancel: None,
            buffering: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn is_buffering(&self) -> bool {
        self.buffering.load(Ordering::Relaxed)
    }

    pub fn load_and_stream_yt(
        &mut self,
        video_id: &str,
        duration_secs: u32,
        start_secs: f32,
        cache_dir: Option<&Path>,
    ) {
        self.stop();
        self.total_duration = Duration::from_secs(duration_secs as u64);
        let start = Duration::from_secs_f32(start_secs.max(0.0)).min(self.total_duration);
        self.elapsed_accum = start;
        self.has_real_audio = false;
        self.stream_video_id = Some(video_id.to_string());
        self.stream_cache_dir = cache_dir.map(|p| p.to_path_buf());
        self.buffering.store(true, Ordering::Relaxed);

        let Some(handle) = &self.stream_handle else {
            self.buffering.store(false, Ordering::Relaxed);
            self.playing = true;
            self.last_tick = Some(Instant::now());
            return;
        };

        let Ok(sink) = Sink::try_new(handle) else {
            self.buffering.store(false, Ordering::Relaxed);
            self.playing = true;
            self.last_tick = Some(Instant::now());
            return;
        };
        sink.set_volume(self.volume);

        let cancel = Arc::new(AtomicBool::new(false));
        let children = Arc::new(Mutex::new(StreamChildren::default()));
        self.stream_cancel = Some(Arc::clone(&cancel));
        self.stream_children = Some(Arc::clone(&children));

        // Fas 2: ladda ner fullständig MP3 i bakgrunden för resten av låten + framtida cache
        let full_rx = if let Some(dir) = cache_dir {
            let (tx, rx) = mpsc::channel();
            let vid = video_id.to_string();
            let dir_pb = dir.to_path_buf();
            std::thread::spawn(move || {
                let _ = std::fs::create_dir_all(&dir_pb);
                if let Some(existing) = crate::youtube::find_cached_audio(&dir_pb, &vid) {
                    let _ = tx.send(Ok(existing));
                } else {
                    let res = crate::youtube::download_with_ytdlp(&vid, &dir_pb);
                    let _ = tx.send(res);
                }
            });
            Some(rx)
        } else {
            None
        };

        // Fas 1: snabb IOS-förhandsvisning (~0.6s) för de första ~60 sekunderna
        let preview_rx = if start_secs <= 0.5 {
            let (tx, rx) = mpsc::channel();
            let vid = video_id.to_string();
            let cancel_c = Arc::clone(&cancel);
            let children_c = Arc::clone(&children);
            std::thread::spawn(move || {
                if cancel_c.load(Ordering::Relaxed) {
                    let _ = tx.send(None);
                    return;
                }
                let Some((url, ua)) = crate::youtube::find_ios_stream(&vid) else {
                    let _ = tx.send(None);
                    return;
                };
                if cancel_c.load(Ordering::Relaxed) {
                    let _ = tx.send(None);
                    return;
                }
                let Some(chunk1) = crate::youtube::fetch_range_bytes(&url, &ua, 0, 524_287) else {
                    let _ = tx.send(None);
                    return;
                };
                if cancel_c.load(Ordering::Relaxed) {
                    let _ = tx.send(None);
                    return;
                }

                #[cfg(target_os = "windows")]
                use std::os::windows::process::CommandExt;
                let mut ff_cmd = Command::new(crate::youtube::find_ffmpeg_exe());
                #[cfg(target_os = "windows")]
                ff_cmd.creation_flags(0x08000000);

                let Ok(mut ff_child) = ff_cmd
                    .args([
                        "-i", "pipe:0", "-vn", "-f", "s16le", "-ac", "2", "-ar", "44100", "pipe:1",
                    ])
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::null())
                    .spawn()
                else {
                    let _ = tx.send(None);
                    return;
                };

                let stdin = ff_child.stdin.take();
                let stdout = ff_child.stdout.take();
                if let Ok(mut guard) = children_c.lock() {
                    guard.ff = Some(ff_child);
                }
                let _ = tx.send(stdout);

                if let Some(mut sin) = stdin {
                    let _ = sin.write_all(&chunk1);
                    if !cancel_c.load(Ordering::Relaxed) {
                        if let Some(chunk2) =
                            crate::youtube::fetch_range_bytes(&url, &ua, 524_288, 1_048_575)
                        {
                            if !cancel_c.load(Ordering::Relaxed) {
                                let _ = sin.write_all(&chunk2);
                            }
                        }
                    }
                    drop(sin);
                }
            });
            Some(rx)
        } else {
            None
        };

        let dur = if duration_secs > 0 {
            Some(Duration::from_secs(duration_secs as u64))
        } else {
            None
        };
        sink.append(PcmStreamSource::new(
            preview_rx,
            full_rx,
            children,
            cancel,
            Arc::clone(&self.buffering),
            start.as_secs_f64(),
            dur,
        ));
        self.sink = Some(sink);
        self.has_real_audio = true;
        self.playing = true;
        self.last_tick = Some(Instant::now());
    }

    pub fn load_and_play(&mut self, local_path: Option<&Path>, duration_secs: u32) {
        self.stop();
        self.total_duration = Duration::from_secs(duration_secs as u64);
        self.elapsed_accum = Duration::ZERO;
        self.has_real_audio = false;

        if let (Some(path), Some(handle)) = (local_path, &self.stream_handle) {
            if let Ok(file) = File::open(path) {
                let decoded = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    Decoder::new(BufReader::new(file))
                }));
                if let Ok(Ok(source)) = decoded {
                    if let Ok(sink) = Sink::try_new(handle) {
                        sink.set_volume(self.volume);
                        sink.append(source);
                        self.sink = Some(sink);
                        self.has_real_audio = true;
                    }
                }
            }
        }

        self.playing = true;
        self.last_tick = Some(Instant::now());
    }

    pub fn set_playing(&mut self, play: bool) {
        if self.playing == play {
            return;
        }
        self.sync_elapsed();
        self.playing = play;
        if let Some(sink) = &self.sink {
            if play {
                sink.play();
            } else {
                sink.pause();
            }
        }
        self.last_tick = if play { Some(Instant::now()) } else { None };
    }

    pub fn is_playing(&self) -> bool {
        self.playing
    }

    pub fn set_volume(&mut self, vol: f32) {
        self.volume = vol.clamp(0.0, 1.0);
        if let Some(sink) = &self.sink {
            sink.set_volume(self.volume);
        }
    }

    pub fn volume(&self) -> f32 {
        self.volume
    }

    pub fn seek(&mut self, secs: f32) {
        let target = Duration::from_secs_f32(secs.max(0.0)).min(self.total_duration);
        if let Some(vid) = self.stream_video_id.clone() {
            let was_playing = self.playing;
            let dur = self.total_duration.as_secs() as u32;
            let cache_dir = self.stream_cache_dir.clone();
            self.load_and_stream_yt(&vid, dur, target.as_secs_f32(), cache_dir.as_deref());
            if !was_playing {
                self.set_playing(false);
            }
            return;
        }
        self.elapsed_accum = target;
        if self.playing {
            self.last_tick = Some(Instant::now());
        }
        if let Some(sink) = &self.sink {
            let _ = sink.try_seek(target);
        }
    }

    pub fn position_secs(&mut self) -> f32 {
        self.sync_elapsed();
        self.elapsed_accum.as_secs_f32()
    }

    pub fn is_finished(&mut self) -> bool {
        if self.has_real_audio {
            if let Some(sink) = &self.sink {
                if sink.empty() {
                    return true;
                }
            }
        }
        self.sync_elapsed();
        !self.total_duration.is_zero() && self.elapsed_accum >= self.total_duration
    }

    pub fn stop(&mut self) {
        self.buffering.store(false, Ordering::Relaxed);
        if let Some(cancel) = self.stream_cancel.take() {
            cancel.store(true, Ordering::Relaxed);
        }
        if let Some(children) = self.stream_children.take() {
            if let Ok(mut guard) = children.lock() {
                guard.kill_all();
            }
        }
        if let Some(sink) = self.sink.take() {
            sink.stop();
        }
        self.stream_video_id = None;
        self.stream_cache_dir = None;
        self.playing = false;
        self.last_tick = None;
        self.elapsed_accum = Duration::ZERO;
    }

    fn sync_elapsed(&mut self) {
        if self.playing {
            let now = Instant::now();
            if self.is_buffering() {
                self.last_tick = Some(now);
                return;
            }
            if let Some(prev) = self.last_tick {
                self.elapsed_accum += now.duration_since(prev);
                if !self.total_duration.is_zero() && self.elapsed_accum > self.total_duration {
                    self.elapsed_accum = self.total_duration;
                }
                self.last_tick = Some(now);
            }
        }
    }
}
