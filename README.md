# Sudoku en Rust — Edición Japón

Juego de Sudoku nativo de escritorio (Windows) y terminal desarrollado en Rust, con **Academia interactiva para novatos**, **Modo Tutor**, **temas tradicionales japoneses** (*Sakura* y *Kioto Noche*), guía "Cómo jugar", soporte multiidioma (`ES` / `EN` / `FR` / `PT`) y ejecutable listo para usar (`Sudoku.exe`).

## Ejecución rápida (Windows)

Descarga **`Sudoku.exe`** desde la sección de [Releases](https://github.com/wandoth1/sudoku-rust/releases) y haz doble clic para abrirlo directamente (no abre ventana de consola).

Si ya estás en la carpeta del proyecto compilado:

```powershell
.\Sudoku.exe
```

## Novedades v0.5.0 — Academia y Modo Tutor

- **★ Academia de Sudoku (`★ Aprender` / `F2`)**: 5 lecciones prácticas e interactivas pensadas para aprender desde cero jugando:
  1. Último número en una fila.
  2. Último número en una caja 3×3.
  3. Descarte cruzado (*Cross-Hatching*) con marcas visuales de bloqueo (`×`).
  4. Candidato único (*Naked Single*).
  5. Notas y reacción en cadena (2 pasos donde la nota se limpia sola).
  - Incluye explicaciones instantáneas si cometes un error, progreso guardado automáticamente en `%APPDATA%\sudoku-rust\stats.txt` y botón de graduación para empezar una partida **Fácil**.
- **✦ Modo Tutor en partida (`T`)**: analiza tu tablero real y explica *por qué* un movimiento es lógico (último en fila/columna/caja, candidato único, descarte cruzado o error por corregir), resalta la zona correspondiente en el tablero y permite **Aplicar** el paso en un clic.

## Temas y diseño (Edición Japón)

- **★ Sakura (Japón)** *(predeterminado)*: papel washi rosado, sol naciente, monte Fuji nevado, olas *Seigaiha*, puerta Torii bermellón, ramas de cerezo, marco lacado con esquinas doradas *Kintsugi* y pétalos flotando.
- **★ Kioto (Noche)**: cielo índigo crepuscular, luna llena dorada, monte Fuji, puerta Torii iluminada y pétalos sobre laca oscura.
- Selector desplegable directo de **6 temas**: *Sakura*, *Kioto*, *Noche*, *Esmeralda*, *Claro* y *Sepia*.

## Características principales

- **Guía "Cómo jugar" (`F1`)** con diagrama visual coloreado, controles y consejos.
- **Soporte multiidioma completo**: **Español (`ES`)**, **English (`EN`)**, **Français (`FR`)** y **Português (`PT`)**.
- **Selector de dificultad en partida**: **Fácil** (42 pistas), **Medio** (34), **Difícil** (28) y **Experto** (24).
- **Notas 3×3**, **Auto-notas**, **auto-limpieza**, **Deshacer / Rehacer** (`Ctrl+Z` / `Ctrl+Y`), **Pausa (`P`)**, confeti de victoria y récords locales.

## Compilar desde código fuente

```bash
cargo run
cargo build --release
cargo test
```

## Versión de terminal (`sudoku-cli`)

```bash
cargo run --bin sudoku-cli -- --difficulty facil --seed 7 --print --solve
cargo run --bin sudoku-cli
```

## Licencia

MIT
