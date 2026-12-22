# Vanitas

> **Status:** Projektet är under aktiv utveckling (*in development*). Funktioner, design och strömning kan komma att ändras.

En lättviktig och snabb musikspelare för skrivbordet byggd i **Rust** med **egui / eframe** och **rodio**.

## Funktioner

- **Lättviktig & responsiv UI:** Byggd i `egui`/`eframe` med reaktiv omritning, `Space Grotesk`-typsnitt och genomskinligt glastema (svart, ultramarin och aqua) som kan växlas mellan glasläge och solitt läge samt mörkt/ljust tema.
- **YouTube Music-sökning & direktströmning:** Sök låtar direkt i appen (`Ctrl+K`) via YouTube Music Innertube API. Nya låtar startar snabbt via hybridströmning (`IOS` Innertube-förhandsvisning + `yt-dlp`/`ffmpeg`-fortsättning) och cachas automatiskt som `.mp3` lokalt.
- **Spotify-import:** Importera spellistor från publika Spotify-länkar (`https://open.spotify.com/playlist/...`) eller Spotifys JSON-export (`Playlist1.json` / `YourLibrary.json`) under **Bibliotek → Spellistor → Importera Spotify**.
- **Synkad låttext:** Hämtar synkade och vanliga låttexter automatiskt via `lrclib.net` med klickbara rader för att hoppa i låten.
- **Spellistor, kö & genvägar:** Skapa/byt namn på/sortera spellistor, hantera uppspelningskö och styr uppspelningen med `Space` (spela/pausa), `←`/`→` (spola ±5 s) och `Ctrl+K` (sök).

## Teknikstack

- **GUI:** `eframe` / `egui` `0.30`
- **Ljudmotor:** `rodio` `0.20` (`symphonia-all`) + `ffmpeg` PCM-strömning
- **Nätverk & data:** `ureq`, `serde`, `serde_json`, `dirs`

## Krav för bygge & körning

- [Rust](https://www.rust-lang.org/) (`cargo`)
- För YouTube-strömning och nedladdning: `yt-dlp`, `ffmpeg` och `deno` (hittas automatiskt via `PATH` eller WinGet-paket på Windows)

## Bygg & kör

```bash
cargo build --release
cargo run --release
```

Den färdiga binären byggs till `target/release/vanitas.exe`.

## Datalagring

Bibliotek, spellistor, inställningar och cachad musik sparas lokalt i `%LOCALAPPDATA%\Vanitas`.
