# Sudoku en Rust — Edición Japón

Juego de Sudoku nativo de escritorio (Windows) y terminal desarrollado en Rust, con **música ambiental generada en tiempo real (6 pistas)** y **efectos de sonido**, **Academia interactiva para novatos**, **Modo Tutor**, **temas tradicionales japoneses** (*Sakura* y *Kioto Noche*), soporte multiidioma (`ES` / `EN` / `FR` / `PT`) y ejecutable listo para usar (`Sudoku.exe`).

## Ejecución rápida (Windows)

Descarga **`Sudoku.exe`** desde la sección de [Releases](https://github.com/wandoth1/sudoku-rust/releases) y haz doble clic para abrirlo directamente (no abre ventana de consola, sin archivos de audio externos).

```powershell
.\Sudoku.exe
```

## Novedades v0.6.0 — Música Ambiental y Efectos

- **Reproductor integrado con 6 pistas originales sintetizadas en Rust (`cpal`)** (sin MP3 ni DLLs externas):
  1. **Jardín de Kioto (Japonés)** *(predeterminada)*: melodía pentatónica Hirajoshi tipo *koto*, *drone* suave y campanillas de viento.
  2. **Concentración suave**: acordes cálidos tipo Rhodes (`Cmaj9 → Fmaj7 → Am9 → G6`).
  3. **Concentración máxima**: *drone* armónico profundo con sutil modulación alfa estéreo (~10 Hz).
  4. **Bosque y animales**: brisa suave, grillos lejanos, trinos de pájaros, cucú (`cu-cú`) y búho ocasional.
  5. **Lluvia en el templo**: lluvia estéreo filtrada, gotas de agua y cuenco tibetano.
  6. **Atardecer Lo-Fi**: acordes de jazz relajados a 72 BPM con pulso suave.
- **Visualizador animado de 5 barras**, controles `◀` / `‖` / `▶`, atajo rápido **`F3`**, control de volumen y **efectos de sonido táctiles** (colocar número, nota, error, fila/caja completada y victoria).
- Preferencias de pista, volumen, silenciado y efectos guardadas automáticamente en `%APPDATA%\sudoku-rust\stats.txt`.

## Otras características

- **★ Academia de Sudoku (`F2`)**: 5 lecciones prácticas interactivas para aprender desde cero.
- **✦ Modo Tutor (`T`)**: explica el razonamiento lógico del siguiente movimiento y permite aplicarlo en un clic.
- **Temas japoneses ilustrados** (*Sakura* y *Kioto Noche*) + 4 temas clásicos (*Noche*, *Esmeralda*, *Claro*, *Sepia*).
- **Guía "Cómo jugar" (`F1`)** con diagrama visual coloreado, controles y consejos.
- **Multiidioma completo**: **Español (`ES`)**, **English (`EN`)**, **Français (`FR`)** y **Português (`PT`)**.
- **Notas 3×3**, **Auto-notas**, **auto-limpieza**, **Deshacer / Rehacer** (`Ctrl+Z` / `Ctrl+Y`), **Pausa (`P`)**, confeti de victoria y récords locales.

## Compilar desde código fuente

```bash
cargo run
cargo build --release
cargo test
```

## Licencia

MIT
