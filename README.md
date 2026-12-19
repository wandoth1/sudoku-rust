# Sudoku en Rust

Juego de Sudoku nativo de escritorio (Windows) y terminal desarrollado en Rust, con generador de tableros de solución única verificada, selector de dificultad dentro del juego, temas visuales, notas 3x3, deshacer/rehacer, pausa y récords locales.

## Ejecución rápida (Windows)

Puedes descargar el ejecutable listo para usar **`Sudoku.exe`** desde la sección de [Releases](https://github.com/wandoth1/sudoku-rust/releases) y hacer doble clic para abrirlo directamente (no abre ventana de consola).

Si ya estás en la carpeta del proyecto compilado:

```powershell
.\Sudoku.exe
```

## Características de la app de escritorio (`Sudoku.exe`)

- **Selector de dificultad integrado en la partida**: cambia en cualquier momento entre **Fácil** (42 pistas), **Medio** (34), **Difícil** (28) y **Experto** (24) desde la barra superior (con confirmación si hay progreso).
- **3 temas visuales**: **Oscuro**, **Claro** y **Sepia**.
- **Tablero nítido dibujado con `egui`**: resaltado de fila, columna, caja 3x3, dígitos coincidentes, celda activa y conflictos/errores.
- **Notas en cuadrícula 3x3**: coloca candidatos manualmente o calcúlalos todos con **Auto-notas**. Incluye opción de **auto-limpiar notas** al colocar un dígito.
- **Deshacer / Rehacer por instantáneas**: restaura incluso las notas limpiadas automáticamente.
- **Validación instantánea (opcional)**, contador de errores y puntuación final.
- **Pausa real (`P`)**: oculta el tablero y detiene el cronómetro.
- **Récords locales**: guarda mejores tiempos, partidas ganadas y rachas por dificultad en `%APPDATA%\sudoku-rust\stats.txt`.
- **Soporte completo de ratón y teclado**: clic izquierdo selecciona, clic derecho borra, teclado numérico 3x3 interactivo con contador de dígitos restantes.

## Controles

| Entrada | Acción |
| --- | --- |
| Clic izquierdo / `↑↓←→` / `WASD` | Seleccionar celda |
| Clic derecho / `0` / `Backspace` / `Delete` | Borrar celda |
| `1` – `9` o teclado numérico | Colocar número o alternar nota |
| `M` | Alternar modo notas |
| `H` | Pista inteligente (MRV) |
| `Ctrl+Z` / `U` | Deshacer |
| `Ctrl+Y` | Rehacer |
| `C` | Comprobar errores |
| `P` | Pausar / reanudar |

## Compilar desde código fuente

```bash
# Ejecutar la aplicación de escritorio
cargo run

# Compilar ambos ejecutables optimizados (target/release/Sudoku.exe y sudoku-cli.exe)
cargo build --release

# Ejecutar pruebas unitarias
cargo test
```

## Versión de terminal (`sudoku-cli`)

Se mantiene la herramienta de línea de comandos y TUI interactiva:

```bash
# Imprimir un tablero y su solución en texto plano
cargo run --bin sudoku-cli -- --difficulty experto --seed 777 --print --solve

# Iniciar la interfaz interactiva en terminal
cargo run --bin sudoku-cli
```

## Licencia

MIT
