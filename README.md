# Sudoku en Rust — Edición Japón

Juego de Sudoku nativo de escritorio (Windows) y terminal desarrollado en Rust, con **temas tradicionales japoneses** (*Sakura* y *Kioto Noche*), ilustración vectorial del monte Fuji, puerta Torii y pétalos flotando, guía interactiva "Cómo jugar", soporte multiidioma (`ES` / `EN` / `FR` / `PT`) y ejecutable listo para usar (`Sudoku.exe`).

## Ejecución rápida (Windows)

Descarga **`Sudoku.exe`** desde la sección de [Releases](https://github.com/wandoth1/sudoku-rust/releases) y haz doble clic para abrirlo directamente (no abre ventana de consola).

Si ya estás en la carpeta del proyecto compilado:

```powershell
.\Sudoku.exe
```

## Novedades v0.4.0 — Edición Japón

- **2 temas tradicionales japoneses ilustrados** (seleccionables desde el menú desplegable de temas en la cabecera):
  - **★ Sakura (Japón)** *(predeterminado)*: papel washi rosado, sol naciente, monte Fuji nevado, olas *Seigaiha*, puerta Torii bermellón, ramas de cerezo en flor, marco lacado bermellón con esquinas doradas *Kintsugi* y pétalos de sakura flotando suavemente.
  - **★ Kioto (Noche)**: cielo índigo crepuscular, luna llena dorada, monte Fuji, puerta Torii y pétalos iluminados sobre tarjetas de laca oscura.
- **Selector directo de 6 temas**: *Sakura*, *Kioto*, *Noche*, *Esmeralda*, *Claro* y *Sepia* (guardado automáticamente).
- **Emblema estilo sello *Hanko*** en la cabecera e **icono de ventana japonés**.

## Características principales

- **Guía interactiva "Cómo jugar" (`F1`)**: **Reglas** (con diagrama visual coloreado de fila, columna y caja 3×3), **Controles** y **Consejos**.
- **Soporte multiidioma completo**: **Español (`ES`)**, **English (`EN`)**, **Français (`FR`)** y **Português (`PT`)**.
- **Selector de dificultad dentro del juego**: **Fácil** (42 pistas), **Medio** (34), **Difícil** (28) y **Experto** (24) con estrellas (`★`–`★★★★`).
- **Notas 3×3**, **Auto-notas** y **auto-limpieza de notas** al colocar un dígito.
- **Deshacer / Rehacer** por instantáneas (`Ctrl+Z` / `Ctrl+Y`), **Pista inteligente (MRV)** y **Pausa real (`P`)**.
- **Animaciones**: pulso al colocar un número, destello al completar una fila/columna/caja 3×3 y confeti de victoria.
- **Récords locales y racha**: guardados en `%APPDATA%\sudoku-rust\stats.txt`.

## Compilar desde código fuente

```bash
# Ejecutar la aplicación de escritorio
cargo run

# Compilar ejecutables optimizados (target/release/Sudoku.exe y sudoku-cli.exe)
cargo build --release

# Ejecutar pruebas unitarias
cargo test
```

## Versión de terminal (`sudoku-cli`)

```bash
cargo run --bin sudoku-cli -- --difficulty facil --seed 7 --print --solve
cargo run --bin sudoku-cli
```

## Licencia

MIT
