use crate::board::Board;
use crate::rng::Rng;
use crate::solver::{count_solutions, solve_randomized};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
    Expert,
}

impl Difficulty {
    pub fn label_es(&self) -> &'static str {
        match self {
            Difficulty::Easy => "Fácil",
            Difficulty::Medium => "Medio",
            Difficulty::Hard => "Difícil",
            Difficulty::Expert => "Experto",
        }
    }

    pub fn target_clues(&self) -> usize {
        match self {
            Difficulty::Easy => 42,
            Difficulty::Medium => 34,
            Difficulty::Hard => 28,
            Difficulty::Expert => 24,
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_lowercase().as_str() {
            "facil" | "fácil" | "easy" | "1" => Some(Difficulty::Easy),
            "medio" | "medium" | "2" => Some(Difficulty::Medium),
            "dificil" | "difícil" | "hard" | "3" => Some(Difficulty::Hard),
            "experto" | "expert" | "4" => Some(Difficulty::Expert),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeneratedPuzzle {
    pub puzzle: Board,
    pub solution: Board,
    pub difficulty: Difficulty,
    pub seed: u64,
}

/// Genera un Sudoku válido con solución única verificada a partir de `difficulty` y `seed`.
pub fn generate(difficulty: Difficulty, seed: u64) -> GeneratedPuzzle {
    let mut rng = Rng::from_seed(seed);
    let solution = solve_randomized(&Board::new(), &mut rng)
        .expect("un tablero vacío siempre debe tener solución");
    let mut puzzle = solution;

    let mut positions: Vec<(usize, usize)> = (0..81).map(|idx| (idx / 9, idx % 9)).collect();
    rng.shuffle(&mut positions);

    let target = difficulty.target_clues();
    for (r, c) in positions {
        if 81 - puzzle.empty_count() <= target {
            break;
        }
        let backup = puzzle.get(r, c);
        puzzle.set(r, c, 0);
        if count_solutions(&puzzle, 2) != 1 {
            puzzle.set(r, c, backup);
        }
    }

    GeneratedPuzzle {
        puzzle,
        solution,
        difficulty,
        seed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solver::solve;

    #[test]
    fn generates_unique_puzzles_for_all_difficulties() {
        let levels = [
            (Difficulty::Easy, 101),
            (Difficulty::Medium, 202),
            (Difficulty::Hard, 303),
            (Difficulty::Expert, 404),
        ];
        for (diff, seed) in levels {
            let gen = generate(diff, seed);
            assert!(gen.solution.is_complete_and_valid());
            assert_eq!(count_solutions(&gen.puzzle, 2), 1);
            assert_eq!(solve(&gen.puzzle), Some(gen.solution));
        }
    }

    #[test]
    fn generation_is_deterministic_for_same_seed() {
        let a = generate(Difficulty::Medium, 12345);
        let b = generate(Difficulty::Medium, 12345);
        assert_eq!(a, b);
    }

    #[test]
    fn difficulty_parse_supports_es_en_and_numbers() {
        assert_eq!(Difficulty::parse("facil"), Some(Difficulty::Easy));
        assert_eq!(Difficulty::parse("Fácil"), Some(Difficulty::Easy));
        assert_eq!(Difficulty::parse("easy"), Some(Difficulty::Easy));
        assert_eq!(Difficulty::parse("2"), Some(Difficulty::Medium));
        assert_eq!(Difficulty::parse("DIFICIL"), Some(Difficulty::Hard));
        assert_eq!(Difficulty::parse("expert"), Some(Difficulty::Expert));
        assert_eq!(Difficulty::parse("imposible"), None);
    }
}
