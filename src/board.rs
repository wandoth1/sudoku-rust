use std::fmt::Write;

/// Tablero de Sudoku de 9x9 (`0` = celda vacía, `1..=9` = dígito).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Board {
    cells: [[u8; 9]; 9],
}

impl Default for Board {
    fn default() -> Self {
        Self::new()
    }
}

impl Board {
    pub fn new() -> Self {
        Self { cells: [[0; 9]; 9] }
    }

    pub fn from_array(cells: [[u8; 9]; 9]) -> Self {
        for row in &cells {
            for &val in row {
                assert!(val <= 9, "valor de celda fuera de rango: {val}");
            }
        }
        Self { cells }
    }

    pub fn cells(&self) -> &[[u8; 9]; 9] {
        &self.cells
    }

    pub fn get(&self, r: usize, c: usize) -> u8 {
        self.cells[r][c]
    }

    pub fn set(&mut self, r: usize, c: usize, val: u8) {
        assert!(val <= 9, "valor de celda fuera de rango: {val}");
        self.cells[r][c] = val;
    }

    /// Comprueba si colocar `val` (1..=9) en `(r, c)` no genera conflicto con otra celda.
    pub fn is_valid_placement(&self, r: usize, c: usize, val: u8) -> bool {
        if !(1..=9).contains(&val) {
            return false;
        }
        for i in 0..9 {
            if i != c && self.cells[r][i] == val {
                return false;
            }
            if i != r && self.cells[i][c] == val {
                return false;
            }
        }
        let br = (r / 3) * 3;
        let bc = (c / 3) * 3;
        for dr in 0..3 {
            for dc in 0..3 {
                let nr = br + dr;
                let nc = bc + dc;
                if (nr != r || nc != c) && self.cells[nr][nc] == val {
                    return false;
                }
            }
        }
        true
    }

    /// Indica si la celda `(r, c)` contiene un dígito en conflicto con su fila, columna o caja 3x3.
    pub fn has_conflict(&self, r: usize, c: usize) -> bool {
        let val = self.cells[r][c];
        if val == 0 {
            return false;
        }
        !self.is_valid_placement(r, c, val)
    }

    pub fn conflicts(&self) -> [[bool; 9]; 9] {
        let mut out = [[false; 9]; 9];
        for (r, row) in out.iter_mut().enumerate() {
            for (c, cell) in row.iter_mut().enumerate() {
                *cell = self.has_conflict(r, c);
            }
        }
        out
    }

    pub fn has_any_conflict(&self) -> bool {
        for r in 0..9 {
            for c in 0..9 {
                if self.has_conflict(r, c) {
                    return true;
                }
            }
        }
        false
    }

    pub fn empty_count(&self) -> usize {
        self.cells
            .iter()
            .flat_map(|row| row.iter())
            .filter(|&&v| v == 0)
            .count()
    }

    pub fn is_complete_and_valid(&self) -> bool {
        for r in 0..9 {
            for c in 0..9 {
                let val = self.cells[r][c];
                if val == 0 || !self.is_valid_placement(r, c, val) {
                    return false;
                }
            }
        }
        true
    }

    /// Formatea el tablero con bordes Unicode y etiquetas de fila/columna para salida CLI.
    pub fn format_plain(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "    1 2 3   4 5 6   7 8 9");
        let _ = writeln!(out, "  ╔═══════╤═══════╤═══════╗");
        for r in 0..9 {
            let _ = write!(out, "{} ║", r + 1);
            for c in 0..9 {
                let val = self.cells[r][c];
                if val == 0 {
                    let _ = write!(out, " ·");
                } else {
                    let _ = write!(out, " {val}");
                }
                if c == 2 || c == 5 {
                    let _ = write!(out, " │");
                }
            }
            let _ = writeln!(out, " ║");
            if r == 2 || r == 5 {
                let _ = writeln!(out, "  ╟───────┼───────┼───────╢");
            }
        }
        let _ = writeln!(out, "  ╚═══════╧═══════╧═══════╝");
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_solution() -> Board {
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

    #[test]
    fn valid_complete_board() {
        let board = valid_solution();
        assert_eq!(board.empty_count(), 0);
        assert!(!board.has_any_conflict());
        assert!(board.is_complete_and_valid());
    }

    #[test]
    fn detects_row_col_box_conflicts() {
        let mut row_conflict = Board::new();
        row_conflict.set(0, 0, 5);
        row_conflict.set(0, 8, 5);
        assert!(row_conflict.has_conflict(0, 0));
        assert!(row_conflict.has_conflict(0, 8));
        assert!(!row_conflict.is_valid_placement(0, 4, 5));

        let mut col_conflict = Board::new();
        col_conflict.set(1, 3, 7);
        col_conflict.set(8, 3, 7);
        assert!(col_conflict.has_conflict(1, 3));
        assert!(col_conflict.has_conflict(8, 3));

        let mut box_conflict = Board::new();
        box_conflict.set(3, 3, 9);
        box_conflict.set(5, 5, 9);
        assert!(box_conflict.has_conflict(3, 3));
        assert!(box_conflict.has_conflict(5, 5));
        assert!(box_conflict.conflicts()[3][3]);
        assert!(!box_conflict.conflicts()[0][0]);
    }

    #[test]
    fn format_plain_includes_borders_and_digits() {
        let board = valid_solution();
        let text = board.format_plain();
        assert!(text.contains("╔═══════╤═══════╤═══════╗"));
        assert!(text.contains("5 3 4"));
        assert!(text.contains("╚═══════╧═══════╧═══════╝"));
    }
}
