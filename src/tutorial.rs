use crate::board::Board;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LessonKind {
    LastInRow,
    LastInBox,
    CrossHatching,
    NakedSingle,
    NotesChain,
}

#[derive(Clone, Debug)]
pub struct TutorialStep {
    pub kind: LessonKind,
    pub board: Board,
    pub notes: [[u16; 9]; 9],
    pub targets: Vec<(usize, usize, u8)>,
    pub highlight_row: Option<usize>,
    pub highlight_col: Option<usize>,
    pub highlight_box: Option<(usize, usize)>,
    pub blocker_cells: Vec<(usize, usize)>,
    pub blocked_cells: Vec<(usize, usize)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TutorialFeedback {
    Prompt,
    WrongCellFixed,
    WrongCellEmpty,
    WrongConflict {
        digit: u8,
        conflict_r: usize,
        conflict_c: usize,
    },
    WrongNotSolution {
        digit: u8,
    },
    GoodStep {
        digit: u8,
        remaining: usize,
    },
    LessonComplete,
}

/// Solución completa válida usada como base para construir las 5 lecciones guiadas.
const BASE_SOLUTION: [[u8; 9]; 9] = [
    [5, 3, 4, 6, 7, 8, 9, 1, 2],
    [6, 7, 2, 1, 9, 5, 3, 4, 8],
    [1, 9, 8, 3, 4, 2, 5, 6, 7],
    [8, 5, 9, 7, 6, 1, 4, 2, 3],
    [4, 2, 6, 8, 5, 3, 7, 9, 1],
    [7, 1, 3, 9, 2, 4, 8, 5, 6],
    [9, 6, 1, 5, 3, 7, 2, 8, 4],
    [2, 8, 7, 4, 1, 9, 6, 3, 5],
    [3, 4, 5, 2, 8, 6, 1, 7, 9],
];

fn from_coords(coords: &[(usize, usize)]) -> Board {
    let mut b = Board::new();
    for &(r, c) in coords {
        b.set(r, c, BASE_SOLUTION[r][c]);
    }
    b
}

fn build_lessons() -> Vec<TutorialStep> {
    // Lección 1: Último número en la fila 0 (falta el 7 en F1, C5).
    let mut l1_coords: Vec<(usize, usize)> = (0..9)
        .filter(|&c| c != 4)
        .map(|c| (0, c))
        .collect();
    l1_coords.extend([(1, 1), (2, 2), (4, 4), (6, 7)]);
    let lesson1 = TutorialStep {
        kind: LessonKind::LastInRow,
        board: from_coords(&l1_coords),
        notes: [[0; 9]; 9],
        targets: vec![(0, 4, BASE_SOLUTION[0][4])],
        highlight_row: Some(0),
        highlight_col: None,
        highlight_box: None,
        blocker_cells: (0..9).filter(|&c| c != 4).map(|c| (0, c)).collect(),
        blocked_cells: Vec::new(),
    };

    // Lección 2: Último número en la caja 3x3 central (falta el 5 en F5, C5).
    let mut l2_coords: Vec<(usize, usize)> = Vec::new();
    for r in 3..6 {
        for c in 3..6 {
            if (r, c) != (4, 4) {
                l2_coords.push((r, c));
            }
        }
    }
    let l2_blockers = l2_coords.clone();
    l2_coords.extend([(0, 0), (1, 7), (7, 2), (8, 8)]);
    let lesson2 = TutorialStep {
        kind: LessonKind::LastInBox,
        board: from_coords(&l2_coords),
        notes: [[0; 9]; 9],
        targets: vec![(4, 4, BASE_SOLUTION[4][4])],
        highlight_row: None,
        highlight_col: None,
        highlight_box: Some((1, 1)),
        blocker_cells: l2_blockers,
        blocked_cells: Vec::new(),
    };

    // Lección 3: Descarte cruzado (Cross-Hatching) del 9 en la caja superior izquierda.
    let l3_coords = [
        (0, 0), // 5
        (0, 2), // 4
        (1, 1), // 7
        (1, 2), // 2
        (2, 0), // 1
        (2, 2), // 8
        // Bloqueadores del 9:
        (0, 6), // 9 bloquea fila 0 -> (0, 1)
        (1, 4), // 9 bloquea fila 1 -> (1, 0)
        (6, 0), // 9 bloquea col 0 -> (1, 0)
    ];
    let lesson3 = TutorialStep {
        kind: LessonKind::CrossHatching,
        board: from_coords(&l3_coords),
        notes: [[0; 9]; 9],
        targets: vec![(2, 1, BASE_SOLUTION[2][1])], // 9
        highlight_row: None,
        highlight_col: None,
        highlight_box: Some((0, 0)),
        blocker_cells: vec![(0, 6), (1, 4), (6, 0)],
        blocked_cells: vec![(0, 1), (1, 0)],
    };

    // Lección 4: Candidato único (Naked Single) en (4, 4) -> solo cabe el 5.
    let l4_blockers = vec![
        (4, 0), // 4
        (4, 1), // 2
        (4, 2), // 6
        (4, 8), // 1
        (0, 4), // 7
        (1, 4), // 9
        (8, 4), // 8
        (4, 5), // 3
    ];
    let lesson4 = TutorialStep {
        kind: LessonKind::NakedSingle,
        board: from_coords(&l4_blockers),
        notes: [[0; 9]; 9],
        targets: vec![(4, 4, BASE_SOLUTION[4][4])], // 5
        highlight_row: Some(4),
        highlight_col: Some(4),
        highlight_box: None,
        blocker_cells: l4_blockers,
        blocked_cells: Vec::new(),
    };

    // Lección 5: Notas y reacción en cadena en la fila 0.
    // Faltan (0, 1)=3 y (0, 5)=8. El 3 en (4, 5) bloquea el 3 en (0, 5), así que (0, 5)=8 y luego (0, 1)=3.
    let mut l5_coords: Vec<(usize, usize)> = (0..9)
        .filter(|&c| c != 1 && c != 5)
        .map(|c| (0, c))
        .collect();
    l5_coords.push((4, 5)); // 3 bloqueando col 5
    let mut l5_notes = [[0u16; 9]; 9];
    l5_notes[0][5] = 1u16 << 8;
    l5_notes[0][1] = (1u16 << 3) | (1u16 << 8);
    let lesson5 = TutorialStep {
        kind: LessonKind::NotesChain,
        board: from_coords(&l5_coords),
        notes: l5_notes,
        targets: vec![
            (0, 5, BASE_SOLUTION[0][5]), // 8
            (0, 1, BASE_SOLUTION[0][1]), // 3
        ],
        highlight_row: Some(0),
        highlight_col: None,
        highlight_box: None,
        blocker_cells: vec![(4, 5)],
        blocked_cells: Vec::new(),
    };

    vec![lesson1, lesson2, lesson3, lesson4, lesson5]
}

fn find_conflict_cell(board: &Board, r: usize, c: usize, digit: u8) -> Option<(usize, usize)> {
    for i in 0..9 {
        if i != c && board.get(r, i) == digit {
            return Some((r, i));
        }
        if i != r && board.get(i, c) == digit {
            return Some((i, c));
        }
    }
    let br = (r / 3) * 3;
    let bc = (c / 3) * 3;
    for dr in 0..3 {
        for dc in 0..3 {
            let nr = br + dr;
            let nc = bc + dc;
            if (nr != r || nc != c) && board.get(nr, nc) == digit {
                return Some((nr, nc));
            }
        }
    }
    None
}

fn clean_peer_notes(notes: &mut [[u16; 9]; 9], r: usize, c: usize, digit: u8) {
    let bit = !(1u16 << digit);
    for col in &mut notes[r] {
        *col &= bit;
    }
    for row in notes.iter_mut() {
        row[c] &= bit;
    }
    let br = (r / 3) * 3;
    let bc = (c / 3) * 3;
    for row in notes.iter_mut().skip(br).take(3) {
        for cell in row.iter_mut().skip(bc).take(3) {
            *cell &= bit;
        }
    }
}

pub struct TutorialSession {
    lessons: Vec<TutorialStep>,
    lesson_idx: usize,
    pub board: Board,
    pub notes: [[u16; 9]; 9],
    pub cursor: (usize, usize),
    pub feedback: TutorialFeedback,
    pub last_conflict_cell: Option<(usize, usize)>,
}

impl Default for TutorialSession {
    fn default() -> Self {
        Self::new()
    }
}

impl TutorialSession {
    pub fn new() -> Self {
        let lessons = build_lessons();
        let first = &lessons[0];
        let initial_cursor = first
            .targets
            .first()
            .map(|&(r, c, _)| (r, c))
            .unwrap_or((0, 0));
        Self {
            board: first.board,
            notes: first.notes,
            cursor: initial_cursor,
            feedback: TutorialFeedback::Prompt,
            last_conflict_cell: None,
            lessons,
            lesson_idx: 0,
        }
    }

    pub fn current_step(&self) -> &TutorialStep {
        &self.lessons[self.lesson_idx]
    }

    pub fn lesson_count(&self) -> usize {
        self.lessons.len()
    }

    pub fn lesson_index(&self) -> usize {
        self.lesson_idx
    }

    pub fn select_lesson(&mut self, idx: usize) {
        if idx >= self.lessons.len() {
            return;
        }
        self.lesson_idx = idx;
        self.reset_current();
    }

    pub fn reset_current(&mut self) {
        let step = &self.lessons[self.lesson_idx];
        self.board = step.board;
        self.notes = step.notes;
        self.cursor = step
            .targets
            .first()
            .map(|&(r, c, _)| (r, c))
            .unwrap_or((0, 0));
        self.feedback = TutorialFeedback::Prompt;
        self.last_conflict_cell = None;
    }

    pub fn select_cell(&mut self, r: usize, c: usize) {
        if r < 9 && c < 9 {
            self.cursor = (r, c);
            self.last_conflict_cell = None;
        }
    }

    pub fn is_target_cell(&self, r: usize, c: usize) -> bool {
        self.lessons[self.lesson_idx]
            .targets
            .iter()
            .any(|&(tr, tc, _)| tr == r && tc == c)
    }

    pub fn is_complete(&self) -> bool {
        self.feedback == TutorialFeedback::LessonComplete
    }

    /// Intenta colocar `digit` en la celda del cursor. Devuelve `true` si la lección acaba de completarse.
    pub fn try_place(&mut self, digit: u8) -> bool {
        if self.is_complete() || !(1..=9).contains(&digit) {
            return false;
        }
        let (r, c) = self.cursor;
        let step = &self.lessons[self.lesson_idx];
        let Some(&(_, _, expected)) = step.targets.iter().find(|&&(tr, tc, _)| tr == r && tc == c)
        else {
            self.feedback = if self.board.get(r, c) != 0 {
                TutorialFeedback::WrongCellFixed
            } else {
                TutorialFeedback::WrongCellEmpty
            };
            self.last_conflict_cell = None;
            return false;
        };

        if self.board.get(r, c) == expected {
            return false;
        }

        if digit != expected {
            if let Some((cr, cc)) = find_conflict_cell(&self.board, r, c, digit) {
                self.feedback = TutorialFeedback::WrongConflict {
                    digit,
                    conflict_r: cr,
                    conflict_c: cc,
                };
                self.last_conflict_cell = Some((cr, cc));
            } else {
                self.feedback = TutorialFeedback::WrongNotSolution { digit };
                self.last_conflict_cell = None;
            }
            return false;
        }

        self.board.set(r, c, digit);
        self.notes[r][c] = 0;
        clean_peer_notes(&mut self.notes, r, c, digit);
        self.last_conflict_cell = None;

        let next_target = self.lessons[self.lesson_idx]
            .targets
            .iter()
            .find(|&&(tr, tc, exp)| self.board.get(tr, tc) != exp)
            .copied();

        if let Some((nr, nc, _)) = next_target {
            let remaining = self.lessons[self.lesson_idx]
                .targets
                .iter()
                .filter(|&&(tr, tc, exp)| self.board.get(tr, tc) != exp)
                .count();
            self.cursor = (nr, nc);
            self.feedback = TutorialFeedback::GoodStep { digit, remaining };
            false
        } else {
            self.feedback = TutorialFeedback::LessonComplete;
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solver::candidates_mask;

    #[test]
    fn all_lessons_start_valid_and_targets_are_legal() {
        let session = TutorialSession::new();
        for (idx, step) in session.lessons.iter().enumerate() {
            assert!(!step.board.has_any_conflict(), "lección {idx} tiene conflictos");
            for &(r, c, digit) in &step.targets {
                assert_eq!(step.board.get(r, c), 0, "target ocupado en lección {idx}");
                assert!(
                    step.board.is_valid_placement(r, c, digit),
                    "target inválido en lección {idx}"
                );
            }
        }
        // En la lección 4 (NakedSingle), (4, 4) solo debe admitir el 5.
        assert_eq!(candidates_mask(&session.lessons[3].board, 4, 4), 1u16 << 5);
    }

    #[test]
    fn wrong_digit_reports_conflict_or_not_solution() {
        let mut session = TutorialSession::new();
        // Lección 1: en (0, 4) ya existe el 5 en (0, 0).
        assert!(!session.try_place(5));
        assert!(matches!(
            session.feedback,
            TutorialFeedback::WrongConflict { digit: 5, conflict_r: 0, conflict_c: 0 }
        ));

        // Lección 3: en (2, 1) el 3 no choca directamente con ninguna pista pero no es el 9.
        session.select_lesson(2);
        assert!(!session.try_place(3));
        assert_eq!(
            session.feedback,
            TutorialFeedback::WrongNotSolution { digit: 3 }
        );
    }

    #[test]
    fn completing_all_five_lessons_including_notes_chain() {
        let mut session = TutorialSession::new();
        for idx in 0..session.lesson_count() {
            session.select_lesson(idx);
            let targets = session.current_step().targets.clone();
            for (step_i, &(r, c, digit)) in targets.iter().enumerate() {
                session.select_cell(r, c);
                let finished = session.try_place(digit);
                if idx == 4 && step_i == 0 {
                    assert!(!finished);
                    assert_eq!(session.notes[0][1], 1u16 << 3);
                }
                if step_i + 1 == targets.len() {
                    assert!(finished, "lección {idx} debe completarse");
                    assert!(session.is_complete());
                }
            }
        }
    }
}
