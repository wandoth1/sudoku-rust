use crate::board::Board;
use crate::solver::candidates_mask;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HintReason {
    FixMistake,
    LastInRow { row: usize },
    LastInCol { col: usize },
    LastInBox { box_r: usize, box_c: usize },
    NakedSingle,
    HiddenSingleBox { box_r: usize, box_c: usize },
    HiddenSingleRow { row: usize },
    HiddenSingleCol { col: usize },
    AdvancedStep,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TutorSuggestion {
    pub row: usize,
    pub col: usize,
    pub digit: u8,
    pub reason: HintReason,
}

/// Analiza el tablero actual y propone el siguiente paso lógico explicable para el jugador.
pub fn suggest_next_move(
    board: &Board,
    solution: &Board,
    fixed: &[[bool; 9]; 9],
) -> Option<TutorSuggestion> {
    // 1. Primero detecta si hay un error colocado por el usuario.
    for (r, fixed_row) in fixed.iter().enumerate() {
        for (c, &is_fixed) in fixed_row.iter().enumerate() {
            let val = board.get(r, c);
            if !is_fixed && val != 0 && val != solution.get(r, c) {
                return Some(TutorSuggestion {
                    row: r,
                    col: c,
                    digit: 0,
                    reason: HintReason::FixMistake,
                });
            }
        }
    }

    // 2. Última celda vacía en una fila.
    for r in 0..9 {
        let mut empties = 0usize;
        let mut last = (0, 0);
        for c in 0..9 {
            if board.get(r, c) == 0 {
                empties += 1;
                last = (r, c);
            }
        }
        if empties == 1 {
            return Some(TutorSuggestion {
                row: last.0,
                col: last.1,
                digit: solution.get(last.0, last.1),
                reason: HintReason::LastInRow { row: r },
            });
        }
    }

    // 3. Última celda vacía en una columna.
    for c in 0..9 {
        let mut empties = 0usize;
        let mut last = (0, 0);
        for r in 0..9 {
            if board.get(r, c) == 0 {
                empties += 1;
                last = (r, c);
            }
        }
        if empties == 1 {
            return Some(TutorSuggestion {
                row: last.0,
                col: last.1,
                digit: solution.get(last.0, last.1),
                reason: HintReason::LastInCol { col: c },
            });
        }
    }

    // 4. Última celda vacía en una caja 3x3.
    for br in 0..3 {
        for bc in 0..3 {
            let mut empties = 0usize;
            let mut last = (0, 0);
            for dr in 0..3 {
                for dc in 0..3 {
                    let r = br * 3 + dr;
                    let c = bc * 3 + dc;
                    if board.get(r, c) == 0 {
                        empties += 1;
                        last = (r, c);
                    }
                }
            }
            if empties == 1 {
                return Some(TutorSuggestion {
                    row: last.0,
                    col: last.1,
                    digit: solution.get(last.0, last.1),
                    reason: HintReason::LastInBox {
                        box_r: br,
                        box_c: bc,
                    },
                });
            }
        }
    }

    // 5. Candidato único (Naked Single).
    for r in 0..9 {
        for c in 0..9 {
            if board.get(r, c) == 0 {
                let mask = candidates_mask(board, r, c);
                if mask.count_ones() == 1 {
                    let digit = mask.trailing_zeros() as u8;
                    return Some(TutorSuggestion {
                        row: r,
                        col: c,
                        digit,
                        reason: HintReason::NakedSingle,
                    });
                }
            }
        }
    }

    // 6. Único lugar posible para un dígito en una caja 3x3 (Hidden Single).
    for br in 0..3 {
        for bc in 0..3 {
            for d in 1..=9u8 {
                let bit = 1u16 << d;
                let mut count = 0usize;
                let mut pos = (0, 0);
                for dr in 0..3 {
                    for dc in 0..3 {
                        let r = br * 3 + dr;
                        let c = bc * 3 + dc;
                        if board.get(r, c) == 0 && (candidates_mask(board, r, c) & bit) != 0 {
                            count += 1;
                            pos = (r, c);
                        }
                    }
                }
                if count == 1 {
                    return Some(TutorSuggestion {
                        row: pos.0,
                        col: pos.1,
                        digit: d,
                        reason: HintReason::HiddenSingleBox {
                            box_r: br,
                            box_c: bc,
                        },
                    });
                }
            }
        }
    }

    // 7. Único lugar posible para un dígito en una fila.
    for r in 0..9 {
        for d in 1..=9u8 {
            let bit = 1u16 << d;
            let mut count = 0usize;
            let mut pos = (0, 0);
            for c in 0..9 {
                if board.get(r, c) == 0 && (candidates_mask(board, r, c) & bit) != 0 {
                    count += 1;
                    pos = (r, c);
                }
            }
            if count == 1 {
                return Some(TutorSuggestion {
                    row: pos.0,
                    col: pos.1,
                    digit: d,
                    reason: HintReason::HiddenSingleRow { row: r },
                });
            }
        }
    }

    // 8. Único lugar posible para un dígito en una columna.
    for c in 0..9 {
        for d in 1..=9u8 {
            let bit = 1u16 << d;
            let mut count = 0usize;
            let mut pos = (0, 0);
            for r in 0..9 {
                if board.get(r, c) == 0 && (candidates_mask(board, r, c) & bit) != 0 {
                    count += 1;
                    pos = (r, c);
                }
            }
            if count == 1 {
                return Some(TutorSuggestion {
                    row: pos.0,
                    col: pos.1,
                    digit: d,
                    reason: HintReason::HiddenSingleCol { col: c },
                });
            }
        }
    }

    // 9. Respaldo para tableros muy avanzados (MRV).
    let mut best: Option<((usize, usize), u32)> = None;
    for r in 0..9 {
        for c in 0..9 {
            if board.get(r, c) == 0 {
                let count = candidates_mask(board, r, c).count_ones();
                if best.is_none_or(|(_, best_count)| count < best_count) {
                    best = Some(((r, c), count));
                }
            }
        }
    }
    best.map(|((r, c), _)| TutorSuggestion {
        row: r,
        col: c,
        digit: solution.get(r, c),
        reason: HintReason::AdvancedStep,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_solution() -> Board {
        Board::from_array([
            [5, 3, 4, 6, 7, 8, 9, 1, 2],
            [6, 7, 2, 1, 9, 5, 3, 4, 8],
            [1, 9, 8, 3, 4, 2, 5, 6, 7],
            [8, 5, 9, 7, 6, 1, 4, 2, 3],
            [4, 2, 6, 8, 5, 3, 7, 9, 1],
            [7, 1, 3, 9, 2, 4, 8, 5, 6],
            [9, 6, 1, 5, 3, 7, 2, 8, 4],
            [2, 8, 7, 4, 1, 9, 6, 3, 5],
            [3, 4, 5, 2, 8, 6, 1, 7, 9],
        ])
    }

    fn fixed_from(board: &Board) -> [[bool; 9]; 9] {
        let mut fixed = [[false; 9]; 9];
        for (r, row) in fixed.iter_mut().enumerate() {
            for (c, cell) in row.iter_mut().enumerate() {
                *cell = board.get(r, c) != 0;
            }
        }
        fixed
    }

    #[test]
    fn prioritizes_mistake_fix() {
        let sol = sample_solution();
        let mut board = sol;
        board.set(0, 0, 0);
        let fixed = fixed_from(&board);
        board.set(0, 0, 9);
        let sug = suggest_next_move(&board, &sol, &fixed).unwrap();
        assert_eq!(sug.reason, HintReason::FixMistake);
        assert_eq!((sug.row, sug.col), (0, 0));
    }

    #[test]
    fn detects_last_in_row() {
        let sol = sample_solution();
        let mut board = sol;
        board.set(0, 4, 0);
        board.set(2, 0, 0);
        board.set(2, 1, 0);
        let fixed = fixed_from(&board);
        let sug = suggest_next_move(&board, &sol, &fixed).unwrap();
        assert_eq!(sug.reason, HintReason::LastInRow { row: 0 });
        assert_eq!((sug.row, sug.col, sug.digit), (0, 4, 7));
    }

    #[test]
    fn detects_last_in_box() {
        let sol = sample_solution();
        let mut board = Board::new();
        for r in 3..6 {
            for c in 3..6 {
                if (r, c) != (4, 4) {
                    board.set(r, c, sol.get(r, c));
                }
            }
        }
        let fixed = fixed_from(&board);
        let sug = suggest_next_move(&board, &sol, &fixed).unwrap();
        assert_eq!(sug.reason, HintReason::LastInBox { box_r: 1, box_c: 1 });
        assert_eq!((sug.row, sug.col, sug.digit), (4, 4, 5));
    }

    #[test]
    fn detects_naked_single() {
        let sol = sample_solution();
        let mut board = Board::new();
        for &(r, c) in &[(4, 0), (4, 1), (4, 2), (4, 8), (0, 4), (1, 4), (8, 4), (4, 5)] {
            board.set(r, c, sol.get(r, c));
        }
        let fixed = fixed_from(&board);
        let sug = suggest_next_move(&board, &sol, &fixed).unwrap();
        assert_eq!(sug.reason, HintReason::NakedSingle);
        assert_eq!((sug.row, sug.col, sug.digit), (4, 4, 5));
    }

    #[test]
    fn detects_hidden_single_in_box() {
        let sol = sample_solution();
        let mut board = Board::new();
        for &(r, c) in &[(0, 0), (0, 2), (1, 1), (1, 2), (2, 0), (2, 2), (0, 6), (1, 4), (6, 0)] {
            board.set(r, c, sol.get(r, c));
        }
        let fixed = fixed_from(&board);
        let sug = suggest_next_move(&board, &sol, &fixed).unwrap();
        assert_eq!(
            sug.reason,
            HintReason::HiddenSingleBox { box_r: 0, box_c: 0 }
        );
        assert_eq!((sug.row, sug.col, sug.digit), (2, 1, 9));
    }
}
