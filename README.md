# Sudoku en Rust

Juego de Sudoku nativo de escritorio (Windows) y terminal desarrollado en Rust, con generador de tableros de solución única verificada, guía interactiva "Cómo jugar", soporte multiidioma (`ES` / `EN` / `FR` / `PT`), 4 temas visuales, animaciones y ejecutable listo para usar (`Sudoku.exe`).

## Ejecución rápida (Windows)

Descarga **`Sudoku.exe`** desde la sección de [Releases](https://github.com/wandoth1/sudoku-rust/releases) y haz doble clic para abrirlo directamente (no abre ventana de consola).

Si ya estás en la carpeta del proyecto compilado:

```powershell
.\Sudoku.exe
```

## Novedades v0.3.0

- **Guía interactiva "Cómo jugar" (`F1`)**: modal con 3 pestañas — **Reglas** (con diagrama visual coloreado de fila, columna y bloque 3×3), **Controles** y **Consejos**.
- **Soporte multiidioma completo**: cambia al instante entre **Español (`ES`)**, **English (`EN`)**, **Français (`FR`)** y **Português (`PT`)**. La preferencia se guarda automáticamente.
- **Rediseño visual y animaciones**:
  - **4 temas visuales**: **Noche**, **Esmeralda**, **Claro** y **Sepia** (guardados entre sesiones).
  - Logotipo geométrico en cabecera y estrellas de dificultad (`★` – `★★★★`).
  - Tablero con sombra suave, halo de acento y sombreado alterno por bloques 3×3.
  - Animación de pulso al colocar un número, destello al completar una fila/columna/caja 3×3 y **confeti de victoria**.

## Características principales

- **Selector de dificultad dentro del juego**: cambia en cualquier momento entre **Fácil** (42 pistas), **Medio** (34), **Difícil** (28) y **Experto** (24) desde la cabecera.
- **Notas en cuadrícula 3×3**, **Auto-notas** y **auto-limpieza de notas** al colocar un dígito.
- **Deshacer / Rehacer por instantáneas** (`Ctrl+Z` / `Ctrl+Y`).
- **Validación instantánea (opcional)**, contador de errores, **racha**, **puntuación** y **récords locales** en `%APPDATA%\sudoku-rust\stats.txt`.
- **Pausa real (`P`)** que detiene el cronómetro y oculta el tablero.
- **Soporte de ratón y teclado**: clic izquierdo selecciona, clic derecho borra, teclado numérico 3×3 con dígitos restantes.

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
# Imprimir un tablero y su solución en texto plano
cargo run --bin sudoku-cli -- --difficulty medio --seed 42 --print --solve

# Iniciar la interfaz interactiva en terminal
cargo run --bin sudoku-cli
```

## Licencia

MIT
