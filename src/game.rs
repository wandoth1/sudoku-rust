use std::time::{Duration, Instant};

use crate::board::Board;
use crate::generator::{self, Difficulty};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameStatus {
    Playing,
    Won,
    SolvedByComputer,
}

#[derive(Clone, Copy, Debug)]
struct MoveRecord {
    row: usize,
    col: usize,
    prev_val: u8,
    prev_notes: u16,
}

pub struct Game {
    pub puzzle: Board,
    pub solution: Board,
    pub fixed: [[bool; 9]; 9],
    pub notes: [[u16; 9]; 9],
    pub difficulty: Difficulty,
    pub seed: u64,
    pub cursor: (usize, usize),
    pub notes_mode: bool,
    history: Vec<MoveRecord>,
    pub moves_count: usize,
    pub hints_used: usize,
    pub status: GameStatus,
    pub status_message: String,
    started_at: Instant,
    finished_elapsed: Option<Duration>,
}

impl Game {
    pub fn new(difficulty: Difficulty, seed: u64) -> Self {
        let generated = generator::generate(difficulty, seed);
        let mut fixed = [[false; 9]; 9];
        for (r, row) in fixed.iter_mut().enumerate() {
            for (c, cell) in row.iter_mut().enumerate() {
                *cell = generated.puzzle.get(r, c) != 0;
            }
        }
        Self {
            puzzle: generated.puzzle,
            solution: generated.solution,
            fixed,
            notes: [[0; 9]; 9],
            difficulty,
            seed,
            cursor: (0, 0),
            notes_mode: false,
            history: Vec::new(),
            moves_count: 0,
            hints_used: 0,
            status: GameStatus::Playing,
            status_message: String::from("¡Buena suerte! Completa el tablero."),
            started_at: Instant::now(),
            finished_elapsed: None,
        }
    }

    pub fn move_cursor(&mut self, dr: isize, dc: isize) {
        let nr = (self.cursor.0 as isize + dr).clamp(0, 8) as usize;
        let nc = (self.cursor.1 as isize + dc).clamp(0, 8) as usize;
        self.cursor = (nr, nc);
    }

    pub fn toggle_notes_mode(&mut self) {
        self.notes_mode = !self.notes_mode;
        self.status_message = if self.notes_mode {
            String::from("Modo notas ACTIVADO.")
        } else {
            String::from("Modo normal ACTIVADO.")
        };
    }

    pub fn place_digit(&mut self, digit: u8) {
        if self.status != GameStatus::Playing || !(1..=9).contains(&digit) {
            return;
        }
        let (r, c) = self.cursor;
        if self.fixed[r][c] {
            self.status_message = String::from("No puedes modificar una pista fija.");
            return;
        }

        if self.notes_mode {
            if self.puzzle.get(r, c) != 0 {
                self.status_message = String::from("Borra la celda antes de añadir notas.");
                return;
            }
            let prev_notes = self.notes[r][c];
            self.history.push(MoveRecord {
                row: r,
                col: c,
                prev_val: 0,
                prev_notes,
            });
            self.notes[r][c] ^= 1u16 << digit;
            self.status_message = format!("Nota {digit} alternada en (F{}, C{}).", r + 1, c + 1);
            return;
        }

        let prev_val = self.puzzle.get(r, c);
        let prev_notes = self.notes[r][c];
        if prev_val == digit && prev_notes == 0 {
            return;
        }

        self.history.push(MoveRecord {
            row: r,
            col: c,
            prev_val,
            prev_notes,
        });
        self.puzzle.set(r, c, digit);
        self.notes[r][c] = 0;
        self.moves_count += 1;

        if self.puzzle.has_conflict(r, c) {
            self.status_message = format!("Conflicto con el {digit} en (F{}, C{}).", r + 1, c + 1);
        } else {
            self.status_message = format!("Colocado {digit} en (F{}, C{}).", r + 1, c + 1);
        }

        self.check_win();
    }

    pub fn clear_cell(&mut self) {
        if self.status != GameStatus::Playing {
            return;
        }
        let (r, c) = self.cursor;
        if self.fixed[r][c] {
            self.status_message = String::from("No puedes borrar una pista fija.");
            return;
        }
        let prev_val = self.puzzle.get(r, c);
        let prev_notes = self.notes[r][c];
        if prev_val == 0 && prev_notes == 0 {
            return;
        }
        self.history.push(MoveRecord {
            row: r,
            col: c,
            prev_val,
            prev_notes,
        });
        self.puzzle.set(r, c, 0);
        self.notes[r][c] = 0;
        self.status_message = format!("Celda (F{}, C{}) borrada.", r + 1, c + 1);
    }

    pub fn undo(&mut self) {
        if self.status != GameStatus::Playing {
            return;
        }
        let Some(rec) = self.history.pop() else {
            self.status_message = String::from("No hay movimientos para deshacer.");
            return;
        };
        self.puzzle.set(rec.row, rec.col, rec.prev_val);
        self.notes[rec.row][rec.col] = rec.prev_notes;
        self.cursor = (rec.row, rec.col);
        self.status_message = format!("Movimiento deshecho en (F{}, C{}).", rec.row + 1, rec.col + 1);
    }

    pub fn hint(&mut self) {
        if self.status != GameStatus::Playing {
            return;
        }
        let (cr, cc) = self.cursor;
        let target = if !self.fixed[cr][cc] && self.puzzle.get(cr, cc) != self.solution.get(cr, cc)
        {
            Some((cr, cc))
        } else {
            (0..81).map(|i| (i / 9, i % 9)).find(|&(r, c)| {
                !self.fixed[r][c] && self.puzzle.get(r, c) != self.solution.get(r, c)
            })
        };

        let Some((r, c)) = target else {
            return;
        };
        let prev_val = self.puzzle.get(r, c);
        let prev_notes = self.notes[r][c];
        let val = self.solution.get(r, c);
        self.history.push(MoveRecord {
            row: r,
            col: c,
            prev_val,
            prev_notes,
        });
        self.puzzle.set(r, c, val);
        self.notes[r][c] = 0;
        self.cursor = (r, c);
        self.hints_used += 1;
        self.status_message = format!("Pista: {val} en (F{}, C{}).", r + 1, c + 1);
        self.check_win();
    }

    /// Comprueba cuántas celdas de usuario son incorrectas y cuántas están vacías.
    pub fn check_board(&mut self) -> (usize, usize) {
        let mut incorrect = 0usize;
        let mut empty = 0usize;
        for r in 0..9 {
            for c in 0..9 {
                let val = self.puzzle.get(r, c);
                if val == 0 {
                    empty += 1;
                } else if !self.fixed[r][c] && val != self.solution.get(r, c) {
                    incorrect += 1;
                }
            }
        }
        self.status_message = if incorrect == 0 && empty == 0 {
            String::from("¡Todo correcto! Tablero completado.")
        } else if incorrect == 0 {
            format!("Sin errores. Faltan {empty} celdas.")
        } else {
            format!("{incorrect} error(es) encontrado(s). Faltan {empty} celdas.")
        };
        (incorrect, empty)
    }

    pub fn reveal_solution(&mut self) {
        self.puzzle = self.solution;
        self.notes = [[0; 9]; 9];
        self.status = GameStatus::SolvedByComputer;
        self.finished_elapsed = Some(self.started_at.elapsed());
        self.status_message = String::from("Solución revelada. Pulsa N para una nueva partida.");
    }

    pub fn elapsed(&self) -> Duration {
        self.finished_elapsed
            .unwrap_or_else(|| self.started_at.elapsed())
    }

    pub fn remaining_cells(&self) -> usize {
        self.puzzle.empty_count()
    }

    pub fn notes_for(&self, r: usize, c: usize) -> Vec<u8> {
        let mask = self.notes[r][c];
        (1..=9u8).filter(|&d| (mask & (1u16 << d)) != 0).collect()
    }

    fn check_win(&mut self) {
        if self.puzzle.is_complete_and_valid() {
            self.status = GameStatus::Won;
            self.finished_elapsed = Some(self.started_at.elapsed());
            self.status_message = String::from("¡Enhorabuena! Has resuelto el Sudoku.");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first_empty_cell(game: &Game) -> (usize, usize) {
        for r in 0..9 {
            for c in 0..9 {
                if !game.fixed[r][c] {
                    return (r, c);
                }
            }
        }
        panic!("debe haber al menos una celda vacía");
    }

    #[test]
    fn cannot_modify_fixed_cell() {
        let mut game = Game::new(Difficulty::Easy, 42);
        let (fr, fc) = (0..81)
            .map(|i| (i / 9, i % 9))
            .find(|&(r, c)| game.fixed[r][c])
            .unwrap();
        let original = game.puzzle.get(fr, fc);
        game.cursor = (fr, fc);
        game.place_digit(if original == 1 { 2 } else { 1 });
        assert_eq!(game.puzzle.get(fr, fc), original);
        game.clear_cell();
        assert_eq!(game.puzzle.get(fr, fc), original);
    }

    #[test]
    fn notes_toggle_and_undo() {
        let mut game = Game::new(Difficulty::Easy, 7);
        let (r, c) = first_empty_cell(&game);
        game.cursor = (r, c);
        game.toggle_notes_mode();
        assert!(game.notes_mode);
        game.place_digit(3);
        game.place_digit(7);
        assert_eq!(game.notes_for(r, c), vec![3, 7]);
        game.undo();
        assert_eq!(game.notes_for(r, c), vec![3]);
        game.undo();
        assert!(game.notes_for(r, c).is_empty());
    }

    #[test]
    fn hint_and_check_board() {
        let mut game = Game::new(Difficulty::Easy, 99);
        let (r, c) = first_empty_cell(&game);
        let correct = game.solution.get(r, c);
        let wrong = if correct == 9 { 1 } else { correct + 1 };

        game.cursor = (r, c);
        game.place_digit(wrong);
        let (incorrect, _) = game.check_board();
        assert_eq!(incorrect, 1);

        game.hint();
        assert_eq!(game.puzzle.get(r, c), correct);
        assert_eq!(game.hints_used, 1);
        let (incorrect_after, _) = game.check_board();
        assert_eq!(incorrect_after, 0);
    }

    #[test]
    fn winning_transition_on_last_cell() {
        let mut game = Game::new(Difficulty::Easy, 123);
        let empties: Vec<(usize, usize)> = (0..81)
            .map(|i| (i / 9, i % 9))
            .filter(|&(r, c)| !game.fixed[r][c])
            .collect();
        for &(r, c) in &empties {
            game.cursor = (r, c);
            game.place_digit(game.solution.get(r, c));
        }
        assert_eq!(game.status, GameStatus::Won);
        assert_eq!(game.remaining_cells(), 0);
    }
}
