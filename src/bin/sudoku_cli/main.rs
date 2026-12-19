mod tui;

use std::env;
use std::process;

use sudoku_rust::generator::{self, Difficulty};
use sudoku_rust::rng::Rng;

struct CliArgs {
    difficulty: Option<Difficulty>,
    seed: Option<u64>,
    print: bool,
    solve: bool,
    help: bool,
    version: bool,
}

fn print_help() {
    println!(
        "\
Sudoku en Rust - Juego interactivo en terminal

Uso: sudoku-rust [OPCIONES]

Opciones:
  -d, --difficulty <NIVEL>  Dificultad: facil, medio, dificil, experto (o 1-4)
  -s, --seed <SEMILLA>      Semilla numérica (u64) para reproducibilidad
      --print               Imprime el tablero en texto plano y sale
      --solve               Junto con --print, muestra también la solución
  -h, --help                Muestra esta ayuda
  -V, --version             Muestra la versión"
    );
}

fn parse_args() -> Result<CliArgs, String> {
    let mut parsed = CliArgs {
        difficulty: None,
        seed: None,
        print: false,
        solve: false,
        help: false,
        version: false,
    };

    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => parsed.help = true,
            "-V" | "--version" => parsed.version = true,
            "--print" => parsed.print = true,
            "--solve" => parsed.solve = true,
            "-d" | "--difficulty" => {
                let value = args
                    .next()
                    .ok_or_else(|| String::from("Falta el valor para --difficulty."))?;
                let diff = Difficulty::parse(&value).ok_or_else(|| {
                    format!(
                        "Dificultad inválida: '{value}'. Usa: facil, medio, dificil, experto (o 1-4)."
                    )
                })?;
                parsed.difficulty = Some(diff);
            }
            "-s" | "--seed" => {
                let value = args
                    .next()
                    .ok_or_else(|| String::from("Falta el valor para --seed."))?;
                let seed = value
                    .parse::<u64>()
                    .map_err(|_| format!("Semilla inválida: '{value}'. Debe ser un entero u64."))?;
                parsed.seed = Some(seed);
            }
            other => {
                return Err(format!("Argumento desconocido: '{other}'. Usa --help para ver las opciones."));
            }
        }
    }

    Ok(parsed)
}

fn main() {
    let args = match parse_args() {
        Ok(a) => a,
        Err(msg) => {
            eprintln!("Error: {msg}");
            process::exit(2);
        }
    };

    if args.help {
        print_help();
        return;
    }

    if args.version {
        println!("sudoku-rust {}", env!("CARGO_PKG_VERSION"));
        return;
    }

    if args.print {
        let difficulty = args.difficulty.unwrap_or(Difficulty::Medium);
        let seed = args.seed.unwrap_or_else(|| Rng::from_time().next_u64());
        let generated = generator::generate(difficulty, seed);
        println!(
            "Sudoku ({}) | Semilla: {} | Pistas: {}",
            generated.difficulty.label_es(),
            generated.seed,
            81 - generated.puzzle.empty_count()
        );
        print!("{}", generated.puzzle.format_plain());
        if args.solve {
            println!("\nSolución:");
            print!("{}", generated.solution.format_plain());
        }
        return;
    }

    if let Err(err) = tui::run_app(args.difficulty, args.seed) {
        eprintln!("Error en la terminal: {err}");
        process::exit(1);
    }
}
