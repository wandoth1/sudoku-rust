use crate::game::StatusEvent;
use crate::generator::Difficulty;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Es,
    En,
    Fr,
    Pt,
}

impl Language {
    pub const ALL: [Language; 4] = [Language::Es, Language::En, Language::Fr, Language::Pt];

    pub fn code(&self) -> &'static str {
        match self {
            Language::Es => "ES",
            Language::En => "EN",
            Language::Fr => "FR",
            Language::Pt => "PT",
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        match s.trim().to_uppercase().as_str() {
            "ES" => Some(Language::Es),
            "EN" => Some(Language::En),
            "FR" => Some(Language::Fr),
            "PT" => Some(Language::Pt),
            _ => None,
        }
    }

    pub fn native_name(&self) -> &'static str {
        match self {
            Language::Es => "Español",
            Language::En => "English",
            Language::Fr => "Français",
            Language::Pt => "Português",
        }
    }

    pub fn window_title(&self) -> &'static str {
        match self {
            Language::Es => "Sudoku en Rust",
            Language::En => "Sudoku in Rust",
            Language::Fr => "Sudoku en Rust",
            Language::Pt => "Sudoku em Rust",
        }
    }

    pub fn difficulty_name(&self, diff: Difficulty) -> &'static str {
        match (self, diff) {
            (Language::Es, Difficulty::Easy) => "Fácil",
            (Language::Es, Difficulty::Medium) => "Medio",
            (Language::Es, Difficulty::Hard) => "Difícil",
            (Language::Es, Difficulty::Expert) => "Experto",
            (Language::En, Difficulty::Easy) => "Easy",
            (Language::En, Difficulty::Medium) => "Medium",
            (Language::En, Difficulty::Hard) => "Hard",
            (Language::En, Difficulty::Expert) => "Expert",
            (Language::Fr, Difficulty::Easy) => "Facile",
            (Language::Fr, Difficulty::Medium) => "Moyen",
            (Language::Fr, Difficulty::Hard) => "Difficile",
            (Language::Fr, Difficulty::Expert) => "Expert",
            (Language::Pt, Difficulty::Easy) => "Fácil",
            (Language::Pt, Difficulty::Medium) => "Médio",
            (Language::Pt, Difficulty::Hard) => "Difícil",
            (Language::Pt, Difficulty::Expert) => "Especialista",
        }
    }

    pub fn theme_name(&self, theme_code: &str) -> &'static str {
        match (self, theme_code) {
            (Language::Es, "sakura") => "★ Sakura (Japón)",
            (Language::Es, "kyoto") => "★ Kioto (Noche)",
            (Language::Es, "dark") => "Noche",
            (Language::Es, "light") => "Claro",
            (Language::Es, "sepia") => "Sepia",
            (Language::Es, "emerald") => "Esmeralda",
            (Language::En, "sakura") => "★ Sakura (Japan)",
            (Language::En, "kyoto") => "★ Kyoto (Night)",
            (Language::En, "dark") => "Midnight",
            (Language::En, "light") => "Light",
            (Language::En, "sepia") => "Sepia",
            (Language::En, "emerald") => "Emerald",
            (Language::Fr, "sakura") => "★ Sakura (Japon)",
            (Language::Fr, "kyoto") => "★ Kyoto (Nuit)",
            (Language::Fr, "dark") => "Nuit",
            (Language::Fr, "light") => "Clair",
            (Language::Fr, "sepia") => "Sépia",
            (Language::Fr, "emerald") => "Émeraude",
            (Language::Pt, "sakura") => "★ Sakura (Japão)",
            (Language::Pt, "kyoto") => "★ Quioto (Noite)",
            (Language::Pt, "dark") => "Noite",
            (Language::Pt, "light") => "Claro",
            (Language::Pt, "sepia") => "Sépia",
            (Language::Pt, "emerald") => "Esmeralda",
            _ => "★ Sakura (Japón)",
        }
    }

    pub fn seed_label(&self) -> &'static str {
        match self {
            Language::Es => "Semilla",
            Language::En => "Seed",
            Language::Fr => "Graine",
            Language::Pt => "Semente",
        }
    }

    pub fn difficulty_label(&self) -> &'static str {
        match self {
            Language::Es => "Dificultad:",
            Language::En => "Difficulty:",
            Language::Fr => "Difficulté:",
            Language::Pt => "Dificuldade:",
        }
    }

    pub fn how_to_play_btn(&self) -> &'static str {
        match self {
            Language::Es => "? Cómo jugar",
            Language::En => "? How to Play",
            Language::Fr => "? Comment jouer",
            Language::Pt => "? Como jogar",
        }
    }

    pub fn theme_prefix(&self) -> &'static str {
        match self {
            Language::Es => "Tema",
            Language::En => "Theme",
            Language::Fr => "Thème",
            Language::Pt => "Tema",
        }
    }

    pub fn restart_btn(&self) -> &'static str {
        match self {
            Language::Es => "Reiniciar",
            Language::En => "Restart",
            Language::Fr => "Recommencer",
            Language::Pt => "Reiniciar",
        }
    }

    pub fn new_game_btn(&self) -> &'static str {
        match self {
            Language::Es => "Nueva partida",
            Language::En => "New Game",
            Language::Fr => "Nouvelle partie",
            Language::Pt => "Novo jogo",
        }
    }

    pub fn time_header(&self) -> &'static str {
        match self {
            Language::Es => "TIEMPO",
            Language::En => "TIME",
            Language::Fr => "TEMPS",
            Language::Pt => "TEMPO",
        }
    }

    pub fn pause_btn(&self) -> &'static str {
        match self {
            Language::Es => "‖ Pausar (P)",
            Language::En => "‖ Pause (P)",
            Language::Fr => "‖ Pause (P)",
            Language::Pt => "‖ Pausar (P)",
        }
    }

    pub fn resume_btn(&self) -> &'static str {
        match self {
            Language::Es => "▶ Reanudar (P)",
            Language::En => "▶ Resume (P)",
            Language::Fr => "▶ Reprendre (P)",
            Language::Pt => "▶ Retomar (P)",
        }
    }

    pub fn paused_overlay_title(&self) -> &'static str {
        match self {
            Language::Es => "PARTIDA EN PAUSA",
            Language::En => "GAME PAUSED",
            Language::Fr => "PARTIE EN PAUSE",
            Language::Pt => "JOGO PAUSADO",
        }
    }

    pub fn cells_progress(&self, filled: usize) -> String {
        match self {
            Language::Es => format!("{filled} / 81 celdas"),
            Language::En => format!("{filled} / 81 cells"),
            Language::Fr => format!("{filled} / 81 cases"),
            Language::Pt => format!("{filled} / 81 células"),
        }
    }

    pub fn stat_moves(&self) -> &'static str {
        match self {
            Language::Es => "Movs.",
            Language::En => "Moves",
            Language::Fr => "Coups",
            Language::Pt => "Movs.",
        }
    }

    pub fn stat_errors(&self) -> &'static str {
        match self {
            Language::Es => "Errores",
            Language::En => "Errors",
            Language::Fr => "Erreurs",
            Language::Pt => "Erros",
        }
    }

    pub fn stat_hints(&self) -> &'static str {
        match self {
            Language::Es => "Pistas",
            Language::En => "Hints",
            Language::Fr => "Indices",
            Language::Pt => "Dicas",
        }
    }

    pub fn stat_best(&self) -> &'static str {
        match self {
            Language::Es => "Récord",
            Language::En => "Best",
            Language::Fr => "Record",
            Language::Pt => "Recorde",
        }
    }

    pub fn stat_streak(&self) -> &'static str {
        match self {
            Language::Es => "Racha",
            Language::En => "Streak",
            Language::Fr => "Série",
            Language::Pt => "Seq.",
        }
    }

    pub fn undo_btn(&self) -> &'static str {
        match self {
            Language::Es => "↺ Deshacer",
            Language::En => "↺ Undo",
            Language::Fr => "↺ Annuler",
            Language::Pt => "↺ Desfazer",
        }
    }

    pub fn redo_btn(&self) -> &'static str {
        match self {
            Language::Es => "↻ Rehacer",
            Language::En => "↻ Redo",
            Language::Fr => "↻ Rétablir",
            Language::Pt => "↻ Refazer",
        }
    }

    pub fn clear_btn(&self) -> &'static str {
        match self {
            Language::Es => "✕ Borrar (Del)",
            Language::En => "✕ Erase (Del)",
            Language::Fr => "✕ Effacer (Del)",
            Language::Pt => "✕ Apagar (Del)",
        }
    }

    pub fn notes_btn(&self, on: bool) -> &'static str {
        match (self, on) {
            (Language::Es, true) => "Notas: ON (M)",
            (Language::Es, false) => "Notas: OFF (M)",
            (Language::En, true) => "Notes: ON (M)",
            (Language::En, false) => "Notes: OFF (M)",
            (Language::Fr, true) => "Notes: ON (M)",
            (Language::Fr, false) => "Notes: OFF (M)",
            (Language::Pt, true) => "Notas: ON (M)",
            (Language::Pt, false) => "Notas: OFF (M)",
        }
    }

    pub fn hint_btn(&self) -> &'static str {
        match self {
            Language::Es => "✦ Pista (H)",
            Language::En => "✦ Hint (H)",
            Language::Fr => "✦ Indice (H)",
            Language::Pt => "✦ Dica (H)",
        }
    }

    pub fn auto_notes_btn(&self) -> &'static str {
        match self {
            Language::Es => "Auto-notas",
            Language::En => "Auto-notes",
            Language::Fr => "Auto-notes",
            Language::Pt => "Auto-notas",
        }
    }

    pub fn check_btn(&self) -> &'static str {
        match self {
            Language::Es => "✓ Comprobar (C)",
            Language::En => "✓ Check (C)",
            Language::Fr => "✓ Vérifier (C)",
            Language::Pt => "✓ Verificar (C)",
        }
    }

    pub fn solve_btn(&self) -> &'static str {
        match self {
            Language::Es => "Resolver",
            Language::En => "Solve",
            Language::Fr => "Résoudre",
            Language::Pt => "Resolver",
        }
    }

    pub fn opt_auto_check(&self) -> &'static str {
        match self {
            Language::Es => "Validación instantánea",
            Language::En => "Instant mistake check",
            Language::Fr => "Vérification instantanée",
            Language::Pt => "Validação instantânea",
        }
    }

    pub fn opt_auto_clean(&self) -> &'static str {
        match self {
            Language::Es => "Auto-limpiar notas al colocar",
            Language::En => "Auto-clear peer notes",
            Language::Fr => "Effacer les notes associées",
            Language::Pt => "Auto-limpar notas ao colocar",
        }
    }

    pub fn shortcuts_bar(&self) -> &'static str {
        match self {
            Language::Es => "Flechas/WASD mover  ·  1-9 número  ·  M notas  ·  H pista  ·  Ctrl+Z/Y  ·  P pausa  ·  F1 guía",
            Language::En => "Arrows/WASD move  ·  1-9 digit  ·  M notes  ·  H hint  ·  Ctrl+Z/Y  ·  P pause  ·  F1 guide",
            Language::Fr => "Flèches/WASD bouger  ·  1-9 chiffre  ·  M notes  ·  H indice  ·  Ctrl+Z/Y  ·  P pause  ·  F1 guide",
            Language::Pt => "Setas/WASD mover  ·  1-9 número  ·  M notas  ·  H dica  ·  Ctrl+Z/Y  ·  P pausa  ·  F1 guia",
        }
    }

    pub fn cancel_btn(&self) -> &'static str {
        match self {
            Language::Es => "Cancelar",
            Language::En => "Cancel",
            Language::Fr => "Annuler",
            Language::Pt => "Cancelar",
        }
    }

    pub fn confirm_new_difficulty(&self, diff: Difficulty) -> (&'static str, String, &'static str) {
        let name = self.difficulty_name(diff);
        match self {
            Language::Es => (
                "Cambiar dificultad",
                format!("Tienes una partida en curso. ¿Seguro que quieres empezar una nueva en nivel {name}?"),
                "Sí, cambiar",
            ),
            Language::En => (
                "Change difficulty",
                format!("You have a game in progress. Start a new game on {name}?"),
                "Yes, switch",
            ),
            Language::Fr => (
                "Changer de difficulté",
                format!("Une partie est en cours. Commencer une nouvelle partie en {name} ?"),
                "Oui, changer",
            ),
            Language::Pt => (
                "Mudar dificuldade",
                format!("Há uma partida em andamento. Começar um novo jogo em {name}?"),
                "Sim, mudar",
            ),
        }
    }

    pub fn confirm_new_game(&self) -> (&'static str, &'static str, &'static str) {
        match self {
            Language::Es => (
                "Nueva partida",
                "¿Seguro que quieres abandonar la partida actual y generar un tablero nuevo?",
                "Sí, nueva partida",
            ),
            Language::En => (
                "New Game",
                "Abandon the current game and generate a brand new board?",
                "Yes, new game",
            ),
            Language::Fr => (
                "Nouvelle partie",
                "Abandonner la partie en cours et générer une nouvelle grille ?",
                "Oui, nouvelle",
            ),
            Language::Pt => (
                "Novo jogo",
                "Abandonar a partida atual e gerar um novo tabuleiro?",
                "Sim, novo jogo",
            ),
        }
    }

    pub fn confirm_restart(&self) -> (&'static str, &'static str, &'static str) {
        match self {
            Language::Es => (
                "Reiniciar tablero",
                "Se borrarán tus movimientos y notas en este tablero. ¿Continuar?",
                "Sí, reiniciar",
            ),
            Language::En => (
                "Restart board",
                "All your moves and notes on this board will be cleared. Continue?",
                "Yes, restart",
            ),
            Language::Fr => (
                "Recommencer la grille",
                "Tous vos coups et notes sur cette grille seront effacés. Continuer ?",
                "Oui, recommencer",
            ),
            Language::Pt => (
                "Reiniciar tabuleiro",
                "Seus movimentos e notas neste tabuleiro serão apagados. Continuar?",
                "Sim, reiniciar",
            ),
        }
    }

    pub fn confirm_reveal(&self) -> (&'static str, &'static str, &'static str) {
        match self {
            Language::Es => (
                "Revelar solución",
                "Se mostrará la solución completa y terminará la partida actual. ¿Continuar?",
                "Sí, revelar",
            ),
            Language::En => (
                "Reveal solution",
                "This will show the full solution and end the current game. Continue?",
                "Yes, reveal",
            ),
            Language::Fr => (
                "Révéler la solution",
                "Cela affichera la solution complète et terminera la partie. Continuer ?",
                "Oui, révéler",
            ),
            Language::Pt => (
                "Revelar solução",
                "Isso mostrará a solução completa e encerrará a partida atual. Continuar?",
                "Sim, revelar",
            ),
        }
    }

    pub fn victory_title(&self) -> &'static str {
        match self {
            Language::Es => "¡Sudoku completado!",
            Language::En => "Sudoku Completed!",
            Language::Fr => "Sudoku terminé !",
            Language::Pt => "Sudoku concluído!",
        }
    }

    pub fn victory_heading(&self) -> &'static str {
        match self {
            Language::Es => "¡Enhorabuena!",
            Language::En => "Congratulations!",
            Language::Fr => "Félicitations !",
            Language::Pt => "Parabéns!",
        }
    }

    pub fn victory_new_best(&self) -> &'static str {
        match self {
            Language::Es => "★ ¡Nuevo récord personal!",
            Language::En => "★ New personal best!",
            Language::Fr => "★ Nouveau record personnel !",
            Language::Pt => "★ Novo recorde pessoal!",
        }
    }

    pub fn victory_score(&self) -> &'static str {
        match self {
            Language::Es => "Puntuación:",
            Language::En => "Score:",
            Language::Fr => "Score :",
            Language::Pt => "Pontuação:",
        }
    }

    pub fn victory_play_again(&self) -> &'static str {
        match self {
            Language::Es => "Jugar otra partida:",
            Language::En => "Play another game:",
            Language::Fr => "Jouer une autre partie :",
            Language::Pt => "Jogar outra partida:",
        }
    }

    pub fn victory_view_board(&self) -> &'static str {
        match self {
            Language::Es => "Ver tablero",
            Language::En => "View board",
            Language::Fr => "Voir la grille",
            Language::Pt => "Ver tabuleiro",
        }
    }

    // --- Guía "Cómo jugar" ---

    pub fn help_modal_title(&self) -> &'static str {
        match self {
            Language::Es => "Guía: Cómo jugar al Sudoku",
            Language::En => "Guide: How to Play Sudoku",
            Language::Fr => "Guide : Comment jouer au Sudoku",
            Language::Pt => "Guia: Como jogar Sudoku",
        }
    }

    pub fn help_tab_rules(&self) -> &'static str {
        match self {
            Language::Es => "Reglas",
            Language::En => "Rules",
            Language::Fr => "Règles",
            Language::Pt => "Regras",
        }
    }

    pub fn help_tab_controls(&self) -> &'static str {
        match self {
            Language::Es => "Controles",
            Language::En => "Controls",
            Language::Fr => "Contrôles",
            Language::Pt => "Controles",
        }
    }

    pub fn help_tab_tips(&self) -> &'static str {
        match self {
            Language::Es => "Consejos",
            Language::En => "Tips",
            Language::Fr => "Astuces",
            Language::Pt => "Dicas",
        }
    }

    pub fn help_close_btn(&self) -> &'static str {
        match self {
            Language::Es => "Entendido, ¡a jugar!",
            Language::En => "Got it, let's play!",
            Language::Fr => "Compris, jouons !",
            Language::Pt => "Entendi, vamos jogar!",
        }
    }

    pub fn help_rules_intro(&self) -> &'static str {
        match self {
            Language::Es => "El objetivo es rellenar la cuadrícula 9×9 con los números del 1 al 9 sin repetir ninguno en:",
            Language::En => "The goal is to fill the 9×9 grid with digits 1 through 9 without repeating any in:",
            Language::Fr => "Le but est de remplir la grille 9×9 avec les chiffres de 1 à 9 sans répétition dans :",
            Language::Pt => "O objetivo é preencher a grade 9×9 com os números de 1 a 9 sem repetir nenhum em:",
        }
    }

    pub fn help_rule_row(&self) -> &'static str {
        match self {
            Language::Es => "Cada fila horizontal (9 celdas)",
            Language::En => "Each horizontal row (9 cells)",
            Language::Fr => "Chaque ligne horizontale (9 cases)",
            Language::Pt => "Cada linha horizontal (9 células)",
        }
    }

    pub fn help_rule_col(&self) -> &'static str {
        match self {
            Language::Es => "Cada columna vertical (9 celdas)",
            Language::En => "Each vertical column (9 cells)",
            Language::Fr => "Chaque colonne verticale (9 cases)",
            Language::Pt => "Cada coluna vertical (9 células)",
            }
    }

    pub fn help_rule_box(&self) -> &'static str {
        match self {
            Language::Es => "Cada bloque / caja 3×3 (9 celdas)",
            Language::En => "Each 3×3 box / region (9 cells)",
            Language::Fr => "Chaque bloc / région 3×3 (9 cases)",
            Language::Pt => "Cada bloco / caixa 3×3 (9 células)",
        }
    }

    pub fn help_rules_footer(&self) -> &'static str {
        match self {
            Language::Es => "Las pistas iniciales están fijas. Cada tablero tiene una única solución lógica.",
            Language::En => "Starting clues are fixed. Every puzzle is verified to have one unique logical solution.",
            Language::Fr => "Les indices de départ sont fixes. Chaque grille possède une solution logique unique.",
            Language::Pt => "As pistas iniciais são fixas. Cada tabuleiro tem uma única solução lógica.",
        }
    }

    pub fn help_controls_rows(&self) -> [(&'static str, &'static str); 9] {
        match self {
            Language::Es => [
                ("Clic izq. / ↑↓←→ / WASD", "Seleccionar celda"),
                ("Clic der. / 0 / Backsp. / Del", "Borrar celda o notas"),
                ("1 – 9 o teclado numérico", "Colocar número o nota"),
                ("M", "Activar / desactivar modo notas"),
                ("H", "Pedir una pista inteligente"),
                ("Ctrl+Z / U", "Deshacer el último cambio"),
                ("Ctrl+Y", "Rehacer cambio deshecho"),
                ("C", "Comprobar errores en el tablero"),
                ("P  /  F1", "Pausar partida  /  Abrir esta guía"),
            ],
            Language::En => [
                ("Left-click / ↑↓←→ / WASD", "Select cell"),
                ("Right-click / 0 / Backsp. / Del", "Erase cell or notes"),
                ("1 – 9 or number pad", "Place digit or toggle note"),
                ("M", "Toggle pencil notes mode"),
                ("H", "Get a smart hint"),
                ("Ctrl+Z / U", "Undo last move"),
                ("Ctrl+Y", "Redo undone move"),
                ("C", "Check board for errors"),
                ("P  /  F1", "Pause game  /  Open this guide"),
            ],
            Language::Fr => [
                ("Clic gauche / ↑↓←→ / WASD", "Sélectionner une case"),
                ("Clic droit / 0 / Retour / Suppr", "Effacer la case ou notes"),
                ("1 – 9 ou pavé numérique", "Placer un chiffre ou une note"),
                ("M", "Activer / désactiver le mode notes"),
                ("H", "Demander un indice intelligent"),
                ("Ctrl+Z / U", "Annuler le dernier coup"),
                ("Ctrl+Y", "Rétablir le coup annulé"),
                ("C", "Vérifier les erreurs"),
                ("P  /  F1", "Pause  /  Ouvrir ce guide"),
            ],
            Language::Pt => [
                ("Clique esq. / ↑↓←→ / WASD", "Selecionar célula"),
                ("Clique dir. / 0 / Backsp. / Del", "Apagar célula ou notas"),
                ("1 – 9 ou teclado numérico", "Colocar número ou nota"),
                ("M", "Alternar modo de notas"),
                ("H", "Pedir uma dica inteligente"),
                ("Ctrl+Z / U", "Desfazer último movimento"),
                ("Ctrl+Y", "Refazer movimento desfeito"),
                ("C", "Verificar erros no tabuleiro"),
                ("P  /  F1", "Pausar jogo  /  Abrir este guia"),
            ],
        }
    }

    pub fn help_tips(&self) -> [(&'static str, &'static str); 4] {
        match self {
            Language::Es => [
                (
                    "1. Empieza por los números frecuentes",
                    "Haz clic en un dígito que ya aparezca varias veces para resaltarlo y ver dónde falta en otras cajas 3×3.",
                ),
                (
                    "2. Usa las notas (M) y Auto-notas",
                    "Apunta los candidatos posibles en celdas vacías. Al colocar un número, las notas de su fila, columna y caja se limpian solas.",
                ),
                (
                    "3. Busca celdas con un solo candidato",
                    "Si una casilla solo admite un número válido, puedes colocarlo con total seguridad.",
                ),
                (
                    "4. Escanea filas y columnas casi llenas",
                    "Completar una fila, columna o caja te dará pistas inmediatas para el resto del tablero.",
                ),
            ],
            Language::En => [
                (
                    "1. Start with frequent digits",
                    "Click a digit that appears often to highlight all matches and spot where it belongs in other 3×3 boxes.",
                ),
                (
                    "2. Use pencil notes (M) & Auto-notes",
                    "Track possible candidates in empty cells. Placing a digit automatically clears matching peer notes.",
                ),
                (
                    "3. Look for single candidates",
                    "Whenever a cell has only one legal digit remaining, you can place it with certainty.",
                ),
                (
                    "4. Scan nearly full units",
                    "Finishing a row, column, or 3×3 box quickly unlocks deductions across neighboring cells.",
                ),
            ],
            Language::Fr => [
                (
                    "1. Commencez par les chiffres fréquents",
                    "Cliquez sur un chiffre très présent pour surligner toutes ses occurrences et repérer les places restantes.",
                ),
                (
                    "2. Utilisez les notes (M) et Auto-notes",
                    "Notez les candidats dans les cases vides. Poser un chiffre nettoie automatiquement les notes voisines.",
                ),
                (
                    "3. Cherchez les candidats uniques",
                    "Si une case n'accepte qu'un seul chiffre valide, vous pouvez le placer sans hésiter.",
                ),
                (
                    "4. Observez les zones presque pleines",
                    "Compléter une ligne, colonne ou région 3×3 débloque immédiatement la suite de la grille.",
                ),
            ],
            Language::Pt => [
                (
                    "1. Comece pelos números frequentes",
                    "Clique em um dígito repetido várias vezes para destacá-lo e ver onde ele falta nas outras caixas 3×3.",
                ),
                (
                    "2. Use notas (M) e Auto-notas",
                    "Anote candidatos nas células vazias. Ao colocar um número, as notas da mesma linha, coluna e caixa são limpas.",
                ),
                (
                    "3. Procure candidatos únicos",
                    "Se uma célula só aceita um número válido, você pode preenchê-la com total segurança.",
                ),
                (
                    "4. Foque em áreas quase cheias",
                    "Completar uma linha, coluna ou caixa 3×3 revela rapidamente novas jogadas.",
                ),
            ],
        }
    }
}

pub fn format_status(lang: Language, event: &StatusEvent) -> String {
    match (lang, *event) {
        (Language::Es, StatusEvent::Welcome) => "¡Buena suerte! Selecciona una celda para empezar.".into(),
        (Language::En, StatusEvent::Welcome) => "Good luck! Select a cell to begin.".into(),
        (Language::Fr, StatusEvent::Welcome) => "Bonne chance ! Sélectionnez une case pour commencer.".into(),
        (Language::Pt, StatusEvent::Welcome) => "Boa sorte! Selecione uma célula para começar.".into(),

        (Language::Es, StatusEvent::FixedCellLocked) => "No puedes modificar una pista fija.".into(),
        (Language::En, StatusEvent::FixedCellLocked) => "You cannot modify a fixed clue.".into(),
        (Language::Fr, StatusEvent::FixedCellLocked) => "Impossible de modifier un indice fixe.".into(),
        (Language::Pt, StatusEvent::FixedCellLocked) => "Você não pode alterar uma pista fixa.".into(),

        (Language::Es, StatusEvent::ClearBeforeNotes) => "Borra la celda antes de añadir notas.".into(),
        (Language::En, StatusEvent::ClearBeforeNotes) => "Clear the cell before adding notes.".into(),
        (Language::Fr, StatusEvent::ClearBeforeNotes) => "Effacez la case avant d'ajouter des notes.".into(),
        (Language::Pt, StatusEvent::ClearBeforeNotes) => "Apague a célula antes de adicionar notas.".into(),

        (Language::Es, StatusEvent::NoteToggled { digit, row, col }) => format!("Nota {digit} alternada en (F{}, C{}).", row + 1, col + 1),
        (Language::En, StatusEvent::NoteToggled { digit, row, col }) => format!("Note {digit} toggled at (R{}, C{}).", row + 1, col + 1),
        (Language::Fr, StatusEvent::NoteToggled { digit, row, col }) => format!("Note {digit} basculée en (L{}, C{}).", row + 1, col + 1),
        (Language::Pt, StatusEvent::NoteToggled { digit, row, col }) => format!("Nota {digit} alternada em (L{}, C{}).", row + 1, col + 1),

        (Language::Es, StatusEvent::WrongDigit { digit, row, col }) => format!("El {digit} no es correcto en (F{}, C{}).", row + 1, col + 1),
        (Language::En, StatusEvent::WrongDigit { digit, row, col }) => format!("{digit} is not correct at (R{}, C{}).", row + 1, col + 1),
        (Language::Fr, StatusEvent::WrongDigit { digit, row, col }) => format!("{digit} n'est pas correct en (L{}, C{}).", row + 1, col + 1),
        (Language::Pt, StatusEvent::WrongDigit { digit, row, col }) => format!("{digit} não está correto em (L{}, C{}).", row + 1, col + 1),

        (Language::Es, StatusEvent::ConflictDigit { digit, row, col }) => format!("Conflicto con el {digit} en (F{}, C{}).", row + 1, col + 1),
        (Language::En, StatusEvent::ConflictDigit { digit, row, col }) => format!("Conflict with {digit} at (R{}, C{}).", row + 1, col + 1),
        (Language::Fr, StatusEvent::ConflictDigit { digit, row, col }) => format!("Conflit avec {digit} en (L{}, C{}).", row + 1, col + 1),
        (Language::Pt, StatusEvent::ConflictDigit { digit, row, col }) => format!("Conflito com {digit} em (L{}, C{}).", row + 1, col + 1),

        (Language::Es, StatusEvent::PlacedDigit { digit, row, col }) => format!("Colocado {digit} en (F{}, C{}).", row + 1, col + 1),
        (Language::En, StatusEvent::PlacedDigit { digit, row, col }) => format!("Placed {digit} at (R{}, C{}).", row + 1, col + 1),
        (Language::Fr, StatusEvent::PlacedDigit { digit, row, col }) => format!("Chiffre {digit} placé en (L{}, C{}).", row + 1, col + 1),
        (Language::Pt, StatusEvent::PlacedDigit { digit, row, col }) => format!("Colocado {digit} em (L{}, C{}).", row + 1, col + 1),

        (lang, StatusEvent::UnitCompleted { row, col, box_done }) => {
            let mut parts: Vec<&str> = Vec::new();
            if row {
                parts.push(match lang {
                    Language::Es => "fila",
                    Language::En => "row",
                    Language::Fr => "ligne",
                    Language::Pt => "linha",
                });
            }
            if col {
                parts.push(match lang {
                    Language::Es => "columna",
                    Language::En => "column",
                    Language::Fr => "colonne",
                    Language::Pt => "coluna",
                });
            }
            if box_done {
                parts.push(match lang {
                    Language::Es => "caja 3×3",
                    Language::En => "3×3 box",
                    Language::Fr => "région 3×3",
                    Language::Pt => "caixa 3×3",
                });
            }
            let joined = parts.join(" + ");
            match lang {
                Language::Es => format!("★ ¡Completado: {joined}!"),
                Language::En => format!("★ Completed: {joined}!"),
                Language::Fr => format!("★ Terminé : {joined} !"),
                Language::Pt => format!("★ Concluído: {joined}!"),
            }
        }

        (Language::Es, StatusEvent::CellCleared { row, col }) => format!("Celda (F{}, C{}) borrada.", row + 1, col + 1),
        (Language::En, StatusEvent::CellCleared { row, col }) => format!("Cell (R{}, C{}) cleared.", row + 1, col + 1),
        (Language::Fr, StatusEvent::CellCleared { row, col }) => format!("Case (L{}, C{}) effacée.", row + 1, col + 1),
        (Language::Pt, StatusEvent::CellCleared { row, col }) => format!("Célula (L{}, C{}) apagada.", row + 1, col + 1),

        (Language::Es, StatusEvent::NothingToUndo) => "No hay movimientos para deshacer.".into(),
        (Language::En, StatusEvent::NothingToUndo) => "Nothing to undo.".into(),
        (Language::Fr, StatusEvent::NothingToUndo) => "Rien à annuler.".into(),
        (Language::Pt, StatusEvent::NothingToUndo) => "Nada para desfazer.".into(),

        (Language::Es, StatusEvent::Undone { row, col }) => format!("Movimiento deshecho en (F{}, C{}).", row + 1, col + 1),
        (Language::En, StatusEvent::Undone { row, col }) => format!("Move undone at (R{}, C{}).", row + 1, col + 1),
        (Language::Fr, StatusEvent::Undone { row, col }) => format!("Coup annulé en (L{}, C{}).", row + 1, col + 1),
        (Language::Pt, StatusEvent::Undone { row, col }) => format!("Movimento desfeito em (L{}, C{}).", row + 1, col + 1),

        (Language::Es, StatusEvent::NothingToRedo) => "No hay movimientos para rehacer.".into(),
        (Language::En, StatusEvent::NothingToRedo) => "Nothing to redo.".into(),
        (Language::Fr, StatusEvent::NothingToRedo) => "Rien à rétablir.".into(),
        (Language::Pt, StatusEvent::NothingToRedo) => "Nada para refazer.".into(),

        (Language::Es, StatusEvent::Redone { row, col }) => format!("Movimiento rehecho en (F{}, C{}).", row + 1, col + 1),
        (Language::En, StatusEvent::Redone { row, col }) => format!("Move redone at (R{}, C{}).", row + 1, col + 1),
        (Language::Fr, StatusEvent::Redone { row, col }) => format!("Coup rétabli en (L{}, C{}).", row + 1, col + 1),
        (Language::Pt, StatusEvent::Redone { row, col }) => format!("Movimento refeito em (L{}, C{}).", row + 1, col + 1),

        (Language::Es, StatusEvent::AutoNotesFilled { count }) => format!("Notas automáticas calculadas en {count} celdas."),
        (Language::En, StatusEvent::AutoNotesFilled { count }) => format!("Auto-notes filled for {count} cells."),
        (Language::Fr, StatusEvent::AutoNotesFilled { count }) => format!("Notes automatiques calculées pour {count} cases."),
        (Language::Pt, StatusEvent::AutoNotesFilled { count }) => format!("Auto-notas calculadas em {count} células."),

        (Language::Es, StatusEvent::HintPlaced { digit, row, col }) => format!("Pista: {digit} en (F{}, C{}).", row + 1, col + 1),
        (Language::En, StatusEvent::HintPlaced { digit, row, col }) => format!("Hint: {digit} at (R{}, C{}).", row + 1, col + 1),
        (Language::Fr, StatusEvent::HintPlaced { digit, row, col }) => format!("Indice : {digit} en (L{}, C{}).", row + 1, col + 1),
        (Language::Pt, StatusEvent::HintPlaced { digit, row, col }) => format!("Dica: {digit} em (L{}, C{}).", row + 1, col + 1),

        (Language::Es, StatusEvent::CheckAllGood) => "¡Todo correcto! Tablero completado.".into(),
        (Language::En, StatusEvent::CheckAllGood) => "All correct! Board completed.".into(),
        (Language::Fr, StatusEvent::CheckAllGood) => "Tout est correct ! Grille terminée.".into(),
        (Language::Pt, StatusEvent::CheckAllGood) => "Tudo correto! Tabuleiro concluído.".into(),

        (Language::Es, StatusEvent::CheckNoErrors { empty }) => format!("Sin errores. Faltan {empty} celdas."),
        (Language::En, StatusEvent::CheckNoErrors { empty }) => format!("No errors found. {empty} cells left."),
        (Language::Fr, StatusEvent::CheckNoErrors { empty }) => format!("Aucune erreur. {empty} cases restantes."),
        (Language::Pt, StatusEvent::CheckNoErrors { empty }) => format!("Sem erros. Faltam {empty} células."),

        (Language::Es, StatusEvent::CheckErrors { incorrect, empty }) => format!("{incorrect} error(es) encontrado(s). Faltan {empty} celdas."),
        (Language::En, StatusEvent::CheckErrors { incorrect, empty }) => format!("{incorrect} error(s) found. {empty} cells left."),
        (Language::Fr, StatusEvent::CheckErrors { incorrect, empty }) => format!("{incorrect} erreur(s) trouvée(s). {empty} cases restantes."),
        (Language::Pt, StatusEvent::CheckErrors { incorrect, empty }) => format!("{incorrect} erro(s) encontrado(s). Faltam {empty} células."),

        (Language::Es, StatusEvent::SolutionRevealed) => "Solución revelada. Elige otra dificultad o pulsa Nueva partida.".into(),
        (Language::En, StatusEvent::SolutionRevealed) => "Solution revealed. Choose a difficulty or press New Game.".into(),
        (Language::Fr, StatusEvent::SolutionRevealed) => "Solution révélée. Choisissez une difficulté ou Nouvelle partie.".into(),
        (Language::Pt, StatusEvent::SolutionRevealed) => "Solução revelada. Escolha uma dificuldade ou Novo jogo.".into(),

        (Language::Es, StatusEvent::Paused) => "Partida en pausa.".into(),
        (Language::En, StatusEvent::Paused) => "Game paused.".into(),
        (Language::Fr, StatusEvent::Paused) => "Partie en pause.".into(),
        (Language::Pt, StatusEvent::Paused) => "Jogo pausado.".into(),

        (Language::Es, StatusEvent::Resumed) => "Partida reanudada.".into(),
        (Language::En, StatusEvent::Resumed) => "Game resumed.".into(),
        (Language::Fr, StatusEvent::Resumed) => "Partie reprise.".into(),
        (Language::Pt, StatusEvent::Resumed) => "Jogo retomado.".into(),

        (Language::Es, StatusEvent::Restarted) => "Tablero reiniciado.".into(),
        (Language::En, StatusEvent::Restarted) => "Board restarted.".into(),
        (Language::Fr, StatusEvent::Restarted) => "Grille réinitialisée.".into(),
        (Language::Pt, StatusEvent::Restarted) => "Tabuleiro reiniciado.".into(),

        (Language::Es, StatusEvent::NotesModeChanged { enabled: true }) => "Modo notas ACTIVADO.".into(),
        (Language::Es, StatusEvent::NotesModeChanged { enabled: false }) => "Modo normal ACTIVADO.".into(),
        (Language::En, StatusEvent::NotesModeChanged { enabled: true }) => "Notes mode ON.".into(),
        (Language::En, StatusEvent::NotesModeChanged { enabled: false }) => "Normal mode ON.".into(),
        (Language::Fr, StatusEvent::NotesModeChanged { enabled: true }) => "Mode notes ACTIVÉ.".into(),
        (Language::Fr, StatusEvent::NotesModeChanged { enabled: false }) => "Mode normal ACTIVÉ.".into(),
        (Language::Pt, StatusEvent::NotesModeChanged { enabled: true }) => "Modo notas ATIVADO.".into(),
        (Language::Pt, StatusEvent::NotesModeChanged { enabled: false }) => "Modo normal ATIVADO.".into(),

        (Language::Es, StatusEvent::Won) => "¡Enhorabuena! Has resuelto el Sudoku.".into(),
        (Language::En, StatusEvent::Won) => "Congratulations! You solved the Sudoku.".into(),
        (Language::Fr, StatusEvent::Won) => "Félicitations ! Vous avez résolu le Sudoku.".into(),
        (Language::Pt, StatusEvent::Won) => "Parabéns! Você resolveu o Sudoku.".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_codes_round_trip() {
        for lang in Language::ALL {
            assert_eq!(Language::from_code(lang.code()), Some(lang));
        }
        assert_eq!(Language::from_code("zz"), None);
    }

    #[test]
    fn all_languages_have_non_empty_core_strings() {
        let events = [
            StatusEvent::Welcome,
            StatusEvent::PlacedDigit { digit: 5, row: 0, col: 0 },
            StatusEvent::UnitCompleted { row: true, col: false, box_done: true },
            StatusEvent::Won,
        ];
        for lang in Language::ALL {
            for diff in [Difficulty::Easy, Difficulty::Medium, Difficulty::Hard, Difficulty::Expert] {
                assert!(!lang.difficulty_name(diff).is_empty());
            }
            for code in ["sakura", "kyoto", "dark", "light", "sepia", "emerald"] {
                assert!(!lang.theme_name(code).is_empty());
            }
            for ev in &events {
                assert!(!format_status(lang, ev).is_empty());
            }
        }
    }
}
