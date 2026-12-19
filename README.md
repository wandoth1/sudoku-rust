# Sudoku en Rust

Juego de Sudoku interactivo para terminal desarrollado en Rust, con generador de tableros con solución única verificada, solucionador MRV, sistema de notas, deshacer, pistas y múltiples niveles de dificultad.

## Características

- **Generación determinista con solución única**: utiliza un generador SplitMix64 y verificación de unicidad mediante backtracking MRV (`Minimum Remaining Values`).
- **4 niveles de dificultad**: Fácil (42 pistas), Medio (34 pistas), Difícil (28 pistas) y Experto (24 pistas).
- **Interfaz interactiva en terminal** (`crossterm`): resaltado de cursor, dígitos coincidentes, conflictos en tiempo real, pistas fijas diferenciadas, temporizador y mensajes en español.
- **Modo notas**: apunta candidatos en celdas vacías.
- **Deshacer (`U`)**, **Pistas (`H`)**, **Comprobar errores (`C`)** y **Resolver automáticamente (`R`)**.
- **Modo CLI (`--print` / `--solve`)**: imprime un tablero en texto plano (y opcionalmente su solución) sin entrar en modo interactivo.

## Requisitos

- Rust 1.70+ (probado con `rustc 1.98.1`).
- Cargo.

## Cómo ejecutar

```bash
# Iniciar el juego interactivo (con menú de dificultad)
cargo run

# Iniciar directamente en una dificultad y semilla concretas
cargo run -- --difficulty dificil --seed 12345

# Compilar en modo release
cargo build --release
```

## Controles

| Tecla | Acción |
| --- | --- |
| `↑` `↓` `←` `→` o `W` `A` `S` `D` | Mover el cursor |
| `1` – `9` | Colocar número (o alternar nota en modo notas) |
| `0` / `Backspace` / `Delete` | Borrar celda actual (y sus notas) |
| `M` | Activar / desactivar modo notas |
| `H` | Obtener una pista |
| `U` | Deshacer el último movimiento |
| `C` | Comprobar errores respecto a la solución |
| `R` | Resolver / revelar la solución completa |
| `N` | Nueva partida (volver al menú de dificultad) |
| `Q` / `Esc` / `Ctrl+C` | Salir |

## Opciones de línea de comandos

```text
Uso: sudoku-rust [OPCIONES]

Opciones:
  -d, --difficulty <NIVEL>  Dificultad: facil, medio, dificil, experto (o 1-4)
  -s, --seed <SEMILLA>      Semilla numérica (u64) para reproducibilidad
      --print               Imprime el tablero en texto plano y sale
      --solve               Junto con --print, muestra también la solución
  -h, --help                Muestra esta ayuda
  -V, --version             Muestra la versión
```

Ejemplo:

```bash
cargo run -- --difficulty dificil --seed 12345 --print --solve
```

## Pruebas

```bash
cargo test
```

## Licencia

MIT
