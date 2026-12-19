# Sudoku in Rust — Academia Edition

An interactive Sudoku **learning tool** and native desktop (Windows) + terminal game built in Rust. Designed to take beginners from zero to confident solver with a **5-lesson Interactive Academy**, a **Live Tutor mode**, **traditional Japanese themes** (*Sakura* and *Kyoto Night*), **6 real-time procedural ambient focus tracks**, multi-language support (`EN` / `ES` / `FR` / `PT`), and a standalone executable (`Sudoku.exe`).

## Quick Start (Windows)

Download **`Sudoku.exe`** from [Releases](https://github.com/wandoth1/sudoku-rust/releases) and double-click to play — single portable executable, no console window, no external audio files or DLLs.

```powershell
.\Sudoku.exe
```

## Highlights

- **Interactive Beginner Academy (`F2`)**: 5 hands-on playable lessons (*Last in Row*, *Last in 3×3 Box*, *Cross-Hatching* with visual `×` blockers, *Naked Single*, and *Notes & Chain Reaction*) with instant mistake feedback and saved progress.
- **Live Tutor Mode (`T`)**: analyzes your current board and explains *why* the next move is forced, highlights the relevant row/column/box, and lets you apply it in one click.
- **How to Play Guide (`F1`)**: tabbed modal with a color-coded visual diagram, controls list, and strategy tips.
- **Traditional Japanese Artwork & 6 Themes**:
  - **★ Sakura (Japan)** *(default)*: warm blush-washi backdrop, rising sun, snow-capped Mount Fuji, *Seigaiha* waves, vermilion Torii gate, cherry blossom branches, lacquer-and-gold *Kintsugi* board frame, and gently drifting sakura petals.
  - **★ Kyoto (Night)**: twilight indigo sky, glowing golden moon, Mount Fuji, illuminated Torii gate, and dark lacquer cards.
  - Plus 4 classic themes: *Midnight*, *Emerald*, *Light*, and *Sepia*.
- **Always-Visible Ambient Music Bar & SFX (`F3`)** — 100% synthesized in real time using `cpal`, with a clear **`Music: ON / OFF`** toggle and a **`No music (Turn off)`** option inside the track selector:
  1. **Kyoto Garden (Japanese)** *(default)* — Hirajoshi pentatonic koto melody, soft drone, and wind chimes.
  2. **Calm Focus** — warm Rhodes-style chord progression (`Cmaj9 → Fmaj7 → Am9 → G6`).
  3. **Maximum Focus** — deep harmonic drone with subtle ~10 Hz stereo alpha modulation.
  4. **Forest & Animals** — gentle breeze, distant crickets, singing birds, cuckoo (`cu-cú`), and occasional owl hoot.
  5. **Temple Rain** — filtered stereo rainfall, water drops, and singing bowl overtones.
  6. **Sunset Lo-Fi** — laid-back 72 BPM jazz chords with a soft pulse.
  - Includes an animated 5-bar visualizer, volume slider, previous/next controls, and tactile sound effects.
- **Multi-language UI**: switch live between **English (`EN`)**, **Español (`ES`)**, **Français (`FR`)**, and **Português (`PT`)**.
- **Complete Gameplay Features**: in-game difficulty selector (*Easy*, *Medium*, *Hard*, *Expert* with unique verified solutions), 3×3 pencil notes, Auto-notes, auto-clear peer notes, snapshot Undo/Redo (`Ctrl+Z` / `Ctrl+Y`), optional instant mistake checking, pause (`P`), victory confetti, and local records/streaks saved in `%APPDATA%\sudoku-rust\stats.txt`.

## Controls

| Input | Action |
| --- | --- |
| Left-click / Arrows / `WASD` | Select cell |
| Right-click / `0` / `Backspace` / `Delete` | Erase cell or notes |
| `1` – `9` or on-screen keypad | Place digit or toggle note |
| `M` | Toggle pencil notes mode |
| `H` | Smart hint (MRV) |
| `T` | Live Tutor explanation |
| `Ctrl+Z` / `U` | Undo |
| `Ctrl+Y` | Redo |
| `C` | Check board for errors |
| `P` | Pause / resume |
| `F1` / `F2` / `F3` | Guide / Academy / Toggle music |

## Build from Source

```bash
# Run the desktop app
cargo run

# Build optimized binaries (target/release/Sudoku.exe and sudoku-cli.exe)
cargo build --release

# Run unit tests
cargo test
```

## Terminal Version (`sudoku-cli`)

```bash
# Print a puzzle and its verified solution in plain text
cargo run --bin sudoku-cli -- --difficulty medium --seed 42 --print --solve

# Launch the interactive terminal UI
cargo run --bin sudoku-cli
```

## License

MIT
