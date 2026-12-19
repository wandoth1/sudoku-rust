use std::time::{Duration, Instant};

use crate::board::Board;
use crate::generator::{self, Difficulty};
use crate::solver::candidates_mask;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameStatus {
    Playing,
    Won,
    SolvedByComputer,
}

#[derive(Clone, Copy, Debug)]
struct BoardSnapshot {
    puzzle: Board,
    notes: [[u16; 9]; 9],
    cursor: (usize, usize),
}

pub struct Game {
    initial_puzzle: Board,
    pub puzzle: Board,
    pub solution: Board,
    pub fixed: [[bool; 9]; 9],
    pub notes: [[u16; 9]; 9],
    pub difficulty: Difficulty,
    pub seed: u64,
    pub cursor: (usize, usize),
    pub notes_mode: bool,
    pub auto_check: bool,
    pub auto_clean_notes: bool,
    pub paused: bool,
    history: Vec<BoardSnapshot>,
    redo_stack: Vec<BoardSnapshot>,
    pub moves_count: usize,
    pub mistakes_count: usize,
    pub hints_used: usize,
    pub status: GameStatus,
    pub status_message: String,
    accumulated_elapsed: Duration,
    resumed_at: Option<Instant>,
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
            initial_puzzle: generated.puzzle,
            puzzle: generated.puzzle,
            solution: generated.solution,
            fixed,
            notes: [[0; 9]; 9],
            difficulty,
            seed,
            cursor: (0, 0),
            notes_mode: false,
            auto_check: true,
            auto_clean_notes: true,
            paused: false,
            history: Vec::new(),
            redo_stack: Vec::new(),
            moves_count: 0,
            mistakes_count: 0,
            hints_used: 0,
            status: GameStatus::Playing,
            status_message: String::from("¡Buena suerte! Selecciona una celda para empezar."),
            accumulated_elapsed: Duration::ZERO,
            resumed_at: Some(Instant::now()),
            finished_elapsed: None,
        }
    }

    fn snapshot(&self) -> BoardSnapshot {
        BoardSnapshot {
            puzzle: self.puzzle,
            notes: self.notes,
            cursor: self.cursor,
        }
    }

    fn push_history(&mut self) {
        self.history.push(self.snapshot());
        self.redo_stack.clear();
    }

    fn clean_peer_notes(&mut self, r: usize, c: usize, digit: u8) {
        let bit = !(1u16 << digit);
        for i in 0..9 {
            self.notes[r][i] &= bit;
            self.notes[i][c] &= bit;
        }
        let br = (r / 3) * 3;
        let bc = (c / 3) * 3;
        for dr in 0..3 {
            for dc in 0..3 {
                self.notes[br + dr][bc + dc] &= bit;
            }
        }
    }

    pub fn can_undo(&self) -> bool {
        self.status == GameStatus::Playing && !self.paused && !self.history.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        self.status == GameStatus::Playing && !self.paused && !self.redo_stack.is_empty()
    }

    pub fn has_progress(&self) -> bool {
        self.status == GameStatus::Playing && (self.moves_count > 0 || self.hints_used > 0)
    }

    pub fn move_cursor(&mut self, dr: isize, dc: isize) {
        if self.paused {
            return;
        }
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

    pub fn set_paused(&mut self, pause: bool) {
        if self.status != GameStatus::Playing || self.paused == pause {
            return;
        }
        if pause {
            if let Some(started) = self.resumed_at.take() {
                self.accumulated_elapsed += started.elapsed();
            }
            self.paused = true;
            self.status_message = String::from("Partida en pausa.");
        } else {
            self.paused = false;
            self.resumed_at = Some(Instant::now());
            self.status_message = String::from("Partida reanudada.");
        }
    }

    pub fn toggle_pause(&mut self) {
        self.set_paused(!self.paused);
    }

    pub fn restart(&mut self) {
        self.puzzle = self.initial_puzzle;
        self.notes = [[0; 9]; 9];
        self.history.clear();
        self.redo_stack.clear();
        self.moves_count = 0;
        self.mistakes_count = 0;
        self.hints_used = 0;
        self.status = GameStatus::Playing;
        self.paused = false;
        self.accumulated_elapsed = Duration::ZERO;
        self.resumed_at = Some(Instant::now());
        self.finished_elapsed = None;
        self.status_message = String::from("Tablero reiniciado.");
    }

    pub fn place_digit(&mut self, digit: u8) {
        if self.status != GameStatus::Playing || self.paused || !(1..=9).contains(&digit) {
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
            self.push_history();
            self.notes[r][c] ^= 1u16 << digit;
            self.status_message = format!("Nota {digit} alternada en (F{}, C{}).", r + 1, c + 1);
            return;
        }

        let prev_val = self.puzzle.get(r, c);
        let prev_notes = self.notes[r][c];
        if prev_val == digit && prev_notes == 0 {
            return;
        }

        self.push_history();
        self.puzzle.set(r, c, digit);
        self.notes[r][c] = 0;
        self.moves_count += 1;

        let wrong = self.solution.get(r, c) != digit;
        if self.auto_check && wrong {
            self.mistakes_count += 1;
            self.status_message = format!(
                "El {digit} no es correcto en (F{}, C{}).",
                r + 1,
                c + 1
            );
        } else {
            if self.auto_clean_notes {
                self.clean_peer_notes(r, c, digit);
            }
            if self.puzzle.has_conflict(r, c) {
                self.status_message =
                    format!("Conflicto con el {digit} en (F{}, C{}).", r + 1, c + 1);
            } else {
                self.status_message = format!("Colocado {digit} en (F{}, C{}).", r + 1, c + 1);
            }
        }

        self.check_win();
    }

    pub fn clear_cell(&mut self) {
        if self.status != GameStatus::Playing || self.paused {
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
        self.push_history();
        self.puzzle.set(r, c, 0);
        self.notes[r][c] = 0;
        self.status_message = format!("Celda (F{}, C{}) borrada.", r + 1, c + 1);
    }

    pub fn undo(&mut self) {
        if self.status != GameStatus::Playing || self.paused {
            return;
        }
        let Some(rec) = self.history.pop() else {
            self.status_message = String::from("No hay movimientos para deshacer.");
            return;
        };
        let current = self.snapshot();
        self.redo_stack.push(current);
        self.puzzle = rec.puzzle;
        self.notes = rec.notes;
        self.cursor = rec.cursor;
        self.status_message = format!(
            "Movimiento deshecho en (F{}, C{}).",
            rec.cursor.0 + 1,
            rec.cursor.1 + 1
        );
    }

    pub fn redo(&mut self) {
        if self.status != GameStatus::Playing || self.paused {
            return;
        }
        let Some(rec) = self.redo_stack.pop() else {
            self.status_message = String::from("No hay movimientos para rehacer.");
            return;
        };
        let current = self.snapshot();
        self.history.push(current);
        self.puzzle = rec.puzzle;
        self.notes = rec.notes;
        self.cursor = rec.cursor;
        self.status_message = format!(
            "Movimiento rehecho en (F{}, C{}).",
            rec.cursor.0 + 1,
            rec.cursor.1 + 1
        );
    }

    pub fn fill_all_notes(&mut self) {
        if self.status != GameStatus::Playing || self.paused {
            return;
        }
        self.push_history();
        let mut count = 0usize;
        for r in 0..9 {
            for c in 0..9 {
                if self.puzzle.get(r, c) == 0 {
                    self.notes[r][c] = candidates_mask(&self.puzzle, r, c);
                    count += 1;
                } else {
                    self.notes[r][c] = 0;
                }
            }
        }
        self.status_message = format!("Notas automáticas calculadas en {count} celdas.");
    }

    pub fn hint(&mut self) {
        if self.status != GameStatus::Playing || self.paused {
            return;
        }
        let (cr, cc) = self.cursor;
        let target = if !self.fixed[cr][cc] && self.puzzle.get(cr, cc) != self.solution.get(cr, cc)
        {
            Some((cr, cc))
        } else {
            // Prioriza la celda vacía/incorrecta con menos candidatos válidos (MRV).
            let mut best: Option<((usize, usize), u32)> = None;
            for r in 0..9 {
                for c in 0..9 {
                    if !self.fixed[r][c] && self.puzzle.get(r, c) != self.solution.get(r, c) {
                        let score = if self.puzzle.get(r, c) == 0 {
                            candidates_mask(&self.puzzle, r, c).count_ones()
                        } else {
                            0
                        };
                        if best.is_none_or(|(_, best_score)| score < best_score) {
                            best = Some(((r, c), score));
                        }
                    }
                }
            }
            best.map(|(pos, _)| pos)
        };

        let Some((r, c)) = target else {
            return;
        };
        self.push_history();
        let val = self.solution.get(r, c);
        self.puzzle.set(r, c, val);
        self.notes[r][c] = 0;
        if self.auto_clean_notes {
            self.clean_peer_notes(r, c, val);
        }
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
        self.paused = false;
        if let Some(started) = self.resumed_at.take() {
            self.accumulated_elapsed += started.elapsed();
        }
        self.status = GameStatus::SolvedByComputer;
        self.finished_elapsed = Some(self.accumulated_elapsed);
        self.status_message = String::from("Solución revelada. Elige otra dificultad o pulsa Nueva partida.");
    }

    pub fn is_wrong_cell(&self, r: usize, c: usize) -> bool {
        let val = self.puzzle.get(r, c);
        val != 0 && !self.fixed[r][c] && val != self.solution.get(r, c)
    }

    pub fn remaining_for_digit(&self, digit: u8) -> usize {
        if !(1..=9).contains(&digit) {
            return 0;
        }
        let mut placed = 0usize;
        for r in 0..9 {
            for c in 0..9 {
                if self.puzzle.get(r, c) == digit {
                    placed += 1;
                }
            }
        }
        9usize.saturating_sub(placed)
    }

    pub fn filled_count(&self) -> usize {
        81 - self.puzzle.empty_count()
    }

    pub fn score(&self) -> u32 {
        let base: i64 = match self.difficulty {
            Difficulty::Easy => 1000,
            Difficulty::Medium => 2000,
            Difficulty::Hard => 3500,
            Difficulty::Expert => 5000,
        };
        let time_penalty = self.elapsed().as_secs() as i64;
        let mistake_penalty = (self.mistakes_count as i64) * 150;
        let hint_penalty = (self.hints_used as i64) * 250;
        (base - time_penalty - mistake_penalty - hint_penalty).max(100) as u32
    }

    pub fn elapsed(&self) -> Duration {
        if let Some(done) = self.finished_elapsed {
            return done;
        }
        self.accumulated_elapsed + self.resumed_at.map(|t| t.elapsed()).unwrap_or_default()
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
            if let Some(started) = self.resumed_at.take() {
                self.accumulated_elapsed += started.elapsed();
            }
            self.paused = false;
            self.status = GameStatus::Won;
            self.finished_elapsed = Some(self.accumulated_elapsed);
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
    fn notes_toggle_undo_and_redo() {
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
        game.redo();
        assert_eq!(game.notes_for(r, c), vec![3, 7]);
        game.undo();
        game.undo();
        assert!(game.notes_for(r, c).is_empty());
    }

    #[test]
    fn auto_clean_notes_restored_by_undo() {
        let mut game = Game::new(Difficulty::Medium, 55);
        let (r, c) = first_empty_cell(&game);
        let val = game.solution.get(r, c);

        let peer = (0..9)
            .find(|&col| col != c && !game.fixed[r][col])
            .expect("debe existir otra celda vacía en la fila");

        game.notes[r][peer] = 1u16 << val;
        game.cursor = (r, c);
        game.place_digit(val);
        assert_eq!(game.notes[r][peer] & (1u16 << val), 0);

        game.undo();
        assert_ne!(game.notes[r][peer] & (1u16 << val), 0);
        game.redo();
        assert_eq!(game.notes[r][peer] & (1u16 << val), 0);
    }

    #[test]
    fn hint_check_mistakes_and_remaining_digits() {
        let mut game = Game::new(Difficulty::Easy, 99);
        let (r, c) = first_empty_cell(&game);
        let correct = game.solution.get(r, c);
        let wrong = if correct == 9 { 1 } else { correct + 1 };
        let before_remaining = game.remaining_for_digit(correct);

        game.cursor = (r, c);
        game.place_digit(wrong);
        assert_eq!(game.mistakes_count, 1);
        assert!(game.is_wrong_cell(r, c));
        let (incorrect, _) = game.check_board();
        assert_eq!(incorrect, 1);

        game.hint();
        assert_eq!(game.puzzle.get(r, c), correct);
        assert_eq!(game.hints_used, 1);
        assert_eq!(game.remaining_for_digit(correct), before_remaining - 1);
        let (incorrect_after, _) = game.check_board();
        assert_eq!(incorrect_after, 0);
    }

    #[test]
    fn pause_blocks_edits_and_restart_resets_state() {
        let mut game = Game::new(Difficulty::Easy, 19);
        let (r, c) = first_empty_cell(&game);
        let val = game.solution.get(r, c);

        game.cursor = (r, c);
        game.toggle_pause();
        assert!(game.paused);
        game.place_digit(val);
        assert_eq!(game.puzzle.get(r, c), 0);

        game.toggle_pause();
        assert!(!game.paused);
        game.place_digit(val);
        assert_eq!(game.puzzle.get(r, c), val);
        assert_eq!(game.moves_count, 1);

        game.restart();
        assert_eq!(game.puzzle.get(r, c), 0);
        assert_eq!(game.moves_count, 0);
        assert_eq!(game.mistakes_count, 0);
        assert_eq!(game.hints_used, 0);
        assert!(!game.paused);
    }

    #[test]
    fn fill_all_notes_populates_empty_cells() {
        let mut game = Game::new(Difficulty::Easy, 31);
        game.fill_all_notes();
        let (r, c) = first_empty_cell(&game);
        let expected = candidates_mask(&game.puzzle, r, c);
        assert_eq!(game.notes[r][c], expected);
        assert_ne!(expected, 0);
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
        assert!(game.score() >= 100);
    }
}
