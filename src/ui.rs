use std::io::{self, Stdout, Write};
use std::time::Duration;

use crossterm::cursor::{Hide, MoveTo, Show};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::style::{Attribute, Color, Print, ResetColor, SetAttribute, SetBackgroundColor, SetForegroundColor};
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen,
};
use crossterm::{execute, queue};

use sudoku_rust::game::{Game, GameStatus};
use sudoku_rust::generator::Difficulty;
use sudoku_rust::rng::Rng;

struct TerminalGuard {
    stdout: Stdout,
}

impl TerminalGuard {
    fn enter() -> io::Result<Self> {
        let mut stdout = io::stdout();
        enable_raw_mode()?;
        execute!(stdout, EnterAlternateScreen, Hide)?;
        Ok(Self { stdout })
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = execute!(self.stdout, ResetColor, Show, LeaveAlternateScreen);
        let _ = disable_raw_mode();
    }
}

fn is_quit_shortcut(key: &KeyEvent) -> bool {
    key.modifiers.contains(KeyModifiers::CONTROL) && matches!(key.code, KeyCode::Char('c') | KeyCode::Char('C'))
}

fn format_duration(d: Duration) -> String {
    let total = d.as_secs();
    format!("{:02}:{:02}", total / 60, total % 60)
}

fn draw_difficulty_menu(stdout: &mut Stdout) -> io::Result<()> {
    queue!(stdout, Clear(ClearType::All), ResetColor)?;

    let lines: [(u16, &str, Color, bool); 10] = [
        (2, "╔════════════════════════════════════════╗", Color::Cyan, true),
        (3, "║            SUDOKU EN RUST              ║", Color::Cyan, true),
        (4, "╚════════════════════════════════════════╝", Color::Cyan, true),
        (6, "Selecciona la dificultad:", Color::White, true),
        (8, "  [1]  Fácil    (42 pistas)", Color::Green, false),
        (9, "  [2]  Medio    (34 pistas)", Color::Yellow, false),
        (10, "  [3]  Difícil  (28 pistas)", Color::Magenta, false),
        (11, "  [4]  Experto  (24 pistas)", Color::Red, false),
        (13, "Pulsa 1-4 para empezar.", Color::DarkGrey, false),
        (14, "Pulsa Q o Esc para salir.", Color::DarkGrey, false),
    ];

    for (row, text, color, bold) in lines {
        queue!(stdout, MoveTo(4, row), SetForegroundColor(color))?;
        if bold {
            queue!(stdout, SetAttribute(Attribute::Bold))?;
        }
        queue!(stdout, Print(text), SetAttribute(Attribute::Reset))?;
    }

    stdout.flush()
}

fn draw_game(stdout: &mut Stdout, game: &Game) -> io::Result<()> {
    queue!(stdout, Clear(ClearType::All), ResetColor)?;

    // Título
    queue!(
        stdout,
        MoveTo(2, 1),
        SetForegroundColor(Color::Cyan),
        SetAttribute(Attribute::Bold),
        Print("SUDOKU EN RUST"),
        SetAttribute(Attribute::Reset),
        MoveTo(20, 1),
        SetForegroundColor(Color::DarkGrey),
        Print(format!(
            "Dificultad: {}  |  Semilla: {}",
            game.difficulty.label_es(),
            game.seed
        )),
        ResetColor
    )?;

    // Encabezado de columnas
    queue!(
        stdout,
        MoveTo(6, 3),
        SetForegroundColor(Color::DarkGrey),
        Print("1 2 3   4 5 6   7 8 9"),
        ResetColor
    )?;

    let conflicts = game.puzzle.conflicts();
    let (cr, cc) = game.cursor;
    let selected_val = game.puzzle.get(cr, cc);

    // Borde superior
    queue!(
        stdout,
        MoveTo(4, 4),
        SetForegroundColor(Color::White),
        Print("╔═══════╤═══════╤═══════╗"),
        ResetColor
    )?;

    let mut row_y: u16 = 5;
    for (r, conflict_row) in conflicts.iter().enumerate() {
        queue!(
            stdout,
            MoveTo(2, row_y),
            SetForegroundColor(Color::DarkGrey),
            Print(format!("{}", r + 1)),
            ResetColor,
            MoveTo(4, row_y),
            SetForegroundColor(Color::White),
            Print("║"),
            ResetColor
        )?;

        let mut col_x: u16 = 5;
        for (c, &is_conflict) in conflict_row.iter().enumerate() {
            let val = game.puzzle.get(r, c);
            let is_cursor = (r, c) == (cr, cc);
            let is_fixed = game.fixed[r][c];
            let same_digit = selected_val != 0 && val == selected_val && !is_cursor;
            let has_notes = val == 0 && game.notes[r][c] != 0;

            let bg = if is_cursor {
                Color::Blue
            } else if same_digit {
                Color::DarkCyan
            } else {
                Color::Reset
            };

            let fg = if is_conflict {
                Color::Red
            } else if is_fixed {
                if is_cursor {
                    Color::White
                } else {
                    Color::Cyan
                }
            } else if val != 0 {
                if is_cursor || same_digit {
                    Color::White
                } else {
                    Color::Green
                }
            } else if has_notes {
                Color::Yellow
            } else {
                Color::DarkGrey
            };

            let ch = if val == 0 {
                if has_notes {
                    '*'
                } else {
                    '·'
                }
            } else {
                char::from(b'0' + val)
            };

            queue!(
                stdout,
                MoveTo(col_x, row_y),
                SetBackgroundColor(bg),
                SetForegroundColor(fg)
            )?;
            if is_fixed || is_conflict || is_cursor {
                queue!(stdout, SetAttribute(Attribute::Bold))?;
            }
            queue!(stdout, Print(format!(" {ch}")), SetAttribute(Attribute::Reset))?;
            col_x += 2;

            if c == 2 || c == 5 {
                queue!(
                    stdout,
                    MoveTo(col_x, row_y),
                    SetForegroundColor(Color::White),
                    Print(" │"),
                    ResetColor
                )?;
                col_x += 2;
            }
        }

        queue!(
            stdout,
            MoveTo(col_x, row_y),
            SetForegroundColor(Color::White),
            Print(" ║"),
            ResetColor
        )?;
        row_y += 1;

        if r == 2 || r == 5 {
            queue!(
                stdout,
                MoveTo(4, row_y),
                SetForegroundColor(Color::White),
                Print("╟───────┼───────┼───────╢"),
                ResetColor
            )?;
            row_y += 1;
        }
    }

    // Borde inferior
    queue!(
        stdout,
        MoveTo(4, row_y),
        SetForegroundColor(Color::White),
        Print("╚═══════╧═══════╧═══════╝"),
        ResetColor
    )?;

    // Panel lateral de estado
    let panel_x: u16 = 34;
    let mode_label = if game.notes_mode { "NOTAS" } else { "NORMAL" };
    let mode_color = if game.notes_mode {
        Color::Yellow
    } else {
        Color::Green
    };

    let stats: [(u16, String); 6] = [
        (4, format!("Tiempo:       {}", format_duration(game.elapsed()))),
        (5, format!("Restantes:    {}", game.remaining_cells())),
        (6, format!("Movimientos:  {}", game.moves_count)),
        (7, format!("Pistas:       {}", game.hints_used)),
        (8, format!("Cursor:       F{}, C{}", cr + 1, cc + 1)),
        (9, String::new()),
    ];
    for (y, line) in stats {
        if !line.is_empty() {
            queue!(stdout, MoveTo(panel_x, y), Print(line))?;
        }
    }
    queue!(
        stdout,
        MoveTo(panel_x, 9),
        Print("Modo:         "),
        SetForegroundColor(mode_color),
        SetAttribute(Attribute::Bold),
        Print(mode_label),
        SetAttribute(Attribute::Reset)
    )?;

    let notes = game.notes_for(cr, cc);
    let notes_text = if notes.is_empty() {
        String::from("—")
    } else {
        notes
            .iter()
            .map(|n| n.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    };
    queue!(
        stdout,
        MoveTo(panel_x, 11),
        SetForegroundColor(Color::DarkGrey),
        Print(format!("Notas en (F{}, C{}): {notes_text}", cr + 1, cc + 1)),
        ResetColor
    )?;

    // Mensaje de estado / banner de victoria
    let msg_color = match game.status {
        GameStatus::Won => Color::Green,
        GameStatus::SolvedByComputer => Color::Yellow,
        GameStatus::Playing => Color::White,
    };
    queue!(
        stdout,
        MoveTo(2, 18),
        SetForegroundColor(msg_color),
        SetAttribute(Attribute::Bold),
        Print(&game.status_message),
        SetAttribute(Attribute::Reset)
    )?;

    // Leyenda de controles
    let controls: [(u16, &str); 5] = [
        (20, "↑↓←→ / WASD  Mover cursor          M        Alternar modo notas"),
        (21, "1 - 9        Colocar número/nota   H        Pista"),
        (22, "0 / Backsp.  Borrar celda          U        Deshacer"),
        (23, "C            Comprobar errores     R        Resolver tablero"),
        (24, "N            Nueva partida         Q / Esc  Salir"),
    ];
    for (y, line) in controls {
        queue!(
            stdout,
            MoveTo(2, y),
            SetForegroundColor(Color::DarkGrey),
            Print(line),
            ResetColor
        )?;
    }

    stdout.flush()
}

fn select_difficulty(stdout: &mut Stdout) -> io::Result<Option<Difficulty>> {
    loop {
        draw_difficulty_menu(stdout)?;
        if event::poll(Duration::from_millis(250))? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                if is_quit_shortcut(&key) {
                    return Ok(None);
                }
                match key.code {
                    KeyCode::Char('1') => return Ok(Some(Difficulty::Easy)),
                    KeyCode::Char('2') => return Ok(Some(Difficulty::Medium)),
                    KeyCode::Char('3') => return Ok(Some(Difficulty::Hard)),
                    KeyCode::Char('4') => return Ok(Some(Difficulty::Expert)),
                    KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc => return Ok(None),
                    _ => {}
                }
            }
        }
    }
}

pub fn run_app(initial_difficulty: Option<Difficulty>, initial_seed: Option<u64>) -> io::Result<()> {
    let mut guard = TerminalGuard::enter()?;
    let mut next_difficulty = initial_difficulty;
    let mut next_seed = initial_seed;

    loop {
        let difficulty = match next_difficulty.take() {
            Some(d) => d,
            None => match select_difficulty(&mut guard.stdout)? {
                Some(d) => d,
                None => break,
            },
        };

        let seed = next_seed
            .take()
            .unwrap_or_else(|| Rng::from_time().next_u64());
        let mut game = Game::new(difficulty, seed);

        loop {
            draw_game(&mut guard.stdout, &game)?;

            if event::poll(Duration::from_millis(250))? {
                if let Event::Key(key) = event::read()? {
                    if key.kind != KeyEventKind::Press {
                        continue;
                    }
                    if is_quit_shortcut(&key) {
                        return Ok(());
                    }
                    match key.code {
                        KeyCode::Up | KeyCode::Char('w') | KeyCode::Char('W') => {
                            game.move_cursor(-1, 0)
                        }
                        KeyCode::Down | KeyCode::Char('s') | KeyCode::Char('S') => {
                            game.move_cursor(1, 0)
                        }
                        KeyCode::Left | KeyCode::Char('a') | KeyCode::Char('A') => {
                            game.move_cursor(0, -1)
                        }
                        KeyCode::Right | KeyCode::Char('d') | KeyCode::Char('D') => {
                            game.move_cursor(0, 1)
                        }
                        KeyCode::Char(ch @ '1'..='9') => {
                            game.place_digit(ch as u8 - b'0');
                        }
                        KeyCode::Char('0') | KeyCode::Backspace | KeyCode::Delete => {
                            game.clear_cell();
                        }
                        KeyCode::Char('m') | KeyCode::Char('M') => {
                            game.toggle_notes_mode();
                        }
                        KeyCode::Char('u') | KeyCode::Char('U') => {
                            game.undo();
                        }
                        KeyCode::Char('h') | KeyCode::Char('H') => {
                            game.hint();
                        }
                        KeyCode::Char('c') | KeyCode::Char('C') => {
                            game.check_board();
                        }
                        KeyCode::Char('r') | KeyCode::Char('R') => {
                            game.reveal_solution();
                        }
                        KeyCode::Char('n') | KeyCode::Char('N') => {
                            break;
                        }
                        KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc => {
                            return Ok(());
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    Ok(())
}
