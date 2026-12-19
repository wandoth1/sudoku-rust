use crate::board::Board;
use crate::rng::Rng;

/// Devuelve una máscara de bits donde el bit `d` (1..=9) está activo si `d` es válido en `(r, c)`.
pub fn candidates_mask(board: &Board, r: usize, c: usize) -> u16 {
    if board.get(r, c) != 0 {
        return 0;
    }
    let mut mask = 0u16;
    for d in 1..=9u8 {
        if board.is_valid_placement(r, c, d) {
            mask |= 1u16 << d;
        }
    }
    mask
}

/// Encuentra la celda vacía con menos candidatos (heurística MRV).
/// Devuelve `None` si el tablero está completo.
/// Devuelve `Some((r, c, 0))` si existe alguna celda vacía sin candidatos.
fn find_mrv_cell(board: &Board) -> Option<(usize, usize, u16)> {
    let mut best: Option<(usize, usize, u16, u32)> = None;
    for r in 0..9 {
        for c in 0..9 {
            if board.get(r, c) == 0 {
                let mask = candidates_mask(board, r, c);
                let count = mask.count_ones();
                if count == 0 {
                    return Some((r, c, 0));
                }
                if best.is_none_or(|(_, _, _, best_count)| count < best_count) {
                    best = Some((r, c, mask, count));
                    if count == 1 {
                        return Some((r, c, mask));
                    }
                }
            }
        }
    }
    best.map(|(r, c, mask, _)| (r, c, mask))
}

fn solve_recursive(board: &mut Board, rng: Option<&mut Rng>) -> bool {
    let Some((r, c, mask)) = find_mrv_cell(board) else {
        return true;
    };
    if mask == 0 {
        return false;
    }

    let mut digits = [0u8; 9];
    let mut len = 0usize;
    for d in 1..=9u8 {
        if (mask & (1u16 << d)) != 0 {
            digits[len] = d;
            len += 1;
        }
    }

    if let Some(rng_ref) = rng {
        rng_ref.shuffle(&mut digits[..len]);
        for &d in &digits[..len] {
            board.set(r, c, d);
            if solve_recursive(board, Some(rng_ref)) {
                return true;
            }
            board.set(r, c, 0);
        }
    } else {
        for &d in &digits[..len] {
            board.set(r, c, d);
            if solve_recursive(board, None) {
                return true;
            }
            board.set(r, c, 0);
        }
    }
    false
}

/// Resuelve el tablero mediante backtracking MRV.
pub fn solve(board: &Board) -> Option<Board> {
    if board.has_any_conflict() {
        return None;
    }
    let mut working = *board;
    if solve_recursive(&mut working, None) {
        Some(working)
    } else {
        None
    }
}

/// Resuelve el tablero eligiendo candidatos en orden aleatorio.
pub fn solve_randomized(board: &Board, rng: &mut Rng) -> Option<Board> {
    if board.has_any_conflict() {
        return None;
    }
    let mut working = *board;
    if solve_recursive(&mut working, Some(rng)) {
        Some(working)
    } else {
        None
    }
}

fn count_recursive(board: &mut Board, limit: usize, count: &mut usize) {
    if *count >= limit {
        return;
    }
    let Some((r, c, mask)) = find_mrv_cell(board) else {
        *count += 1;
        return;
    };
    if mask == 0 {
        return;
    }
    for d in 1..=9u8 {
        if (mask & (1u16 << d)) != 0 {
            board.set(r, c, d);
            count_recursive(board, limit, count);
            board.set(r, c, 0);
            if *count >= limit {
                return;
            }
        }
    }
}

/// Cuenta soluciones hasta `limit` (útil con `limit = 2` para comprobar unicidad).
pub fn count_solutions(board: &Board, limit: usize) -> usize {
    if limit == 0 || board.has_any_conflict() {
        return 0;
    }
    let mut working = *board;
    let mut count = 0;
    count_recursive(&mut working, limit, &mut count);
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_known_hard_puzzle() {
        let puzzle = Board::from_array([
            [8, 0, 0, 0, 0, 0, 0, 0, 0],
            [0, 0, 3, 6, 0, 0, 0, 0, 0],
            [0, 7, 0, 0, 9, 0, 2, 0, 0],
            [0, 5, 0, 0, 0, 7, 0, 0, 0],
            [0, 0, 0, 0, 4, 5, 7, 0, 0],
            [0, 0, 0, 1, 0, 0, 0, 3, 0],
            [0, 0, 1, 0, 0, 0, 0, 6, 8],
            [0, 0, 8, 5, 0, 0, 0, 1, 0],
            [0, 9, 0, 0, 0, 0, 4, 0, 0],
        ]);
        let solved = solve(&puzzle).expect("el tablero difícil debe tener solución");
        assert!(solved.is_complete_and_valid());
        assert_eq!(count_solutions(&puzzle, 2), 1);
    }

    #[test]
    fn returns_none_for_invalid_board() {
        let mut board = Board::new();
        board.set(0, 0, 1);
        board.set(0, 1, 1);
        assert!(solve(&board).is_none());
        assert_eq!(count_solutions(&board, 2), 0);
    }

    #[test]
    fn counts_multiple_solutions_with_limit() {
        let board = Board::new();
        assert_eq!(count_solutions(&board, 2), 2);
    }
}
