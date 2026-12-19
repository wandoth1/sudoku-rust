use crate::audio::MusicTrack;
use crate::game::StatusEvent;
use crate::generator::Difficulty;
use crate::tutor::{HintReason, TutorSuggestion};
use crate::tutorial::{LessonKind, TutorialFeedback};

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
            Language::Es => "⏸ Pausar (P)",
            Language::En => "⏸ Pause (P)",
            Language::Fr => "⏸ Pause (P)",
            Language::Pt => "⏸ Pausar (P)",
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
            Language::Es => "✖ Borrar (Del)",
            Language::En => "✖ Erase (Del)",
            Language::Fr => "✖ Effacer (Del)",
            Language::Pt => "✖ Apagar (Del)",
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
            Language::Es => "✨ Pista (H)",
            Language::En => "✨ Hint (H)",
            Language::Fr => "✨ Indice (H)",
            Language::Pt => "✨ Dica (H)",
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
            Language::Es => "✔ Comprobar (C)",
            Language::En => "✔ Check (C)",
            Language::Fr => "✔ Vérifier (C)",
            Language::Pt => "✔ Verificar (C)",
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
            Language::Es => "Flechas/WASD mover  ·  1-9 número  ·  M notas  ·  H pista  ·  T tutor  ·  P pausa  ·  F1 guía  ·  F2 aprender  ·  F3 música",
            Language::En => "Arrows/WASD move  ·  1-9 digit  ·  M notes  ·  H hint  ·  T tutor  ·  P pause  ·  F1 guide  ·  F2 learn  ·  F3 music",
            Language::Fr => "Flèches/WASD bouger  ·  1-9 chiffre  ·  M notes  ·  H indice  ·  T tuteur  ·  P pause  ·  F1 guide  ·  F2 apprendre  ·  F3 musique",
            Language::Pt => "Setas/WASD mover  ·  1-9 número  ·  M notas  ·  H dica  ·  T tutor  ·  P pausa  ·  F1 guia  ·  F2 aprender  ·  F3 música",
        }
    }

    pub fn music_title(&self) -> &'static str {
        match self {
            Language::Es => "Música",
            Language::En => "Music",
            Language::Fr => "Musique",
            Language::Pt => "Música",
        }
    }

    pub fn sfx_label(&self) -> &'static str {
        match self {
            Language::Es => "Efectos",
            Language::En => "SFX",
            Language::Fr => "Effets",
            Language::Pt => "Efeitos",
        }
    }

    pub fn volume_label(&self) -> &'static str {
        "Vol."
    }

    pub fn music_status_btn(&self, enabled: bool) -> &'static str {
        match (self, enabled) {
            (Language::Es, true) => "Música: ON",
            (Language::Es, false) => "Música: OFF",
            (Language::En, true) => "Music: ON",
            (Language::En, false) => "Music: OFF",
            (Language::Fr, true) => "Musique : ON",
            (Language::Fr, false) => "Musique : OFF",
            (Language::Pt, true) => "Música: ON",
            (Language::Pt, false) => "Música: OFF",
        }
    }

    pub fn music_off_option(&self) -> &'static str {
        match self {
            Language::Es => "✖ Sin música (Desactivar)",
            Language::En => "✖ No music (Turn off)",
            Language::Fr => "✖ Sans musique (Désactiver)",
            Language::Pt => "✖ Sem música (Desativar)",
        }
    }

    pub fn victory_assisted_note(&self) -> &'static str {
        match self {
            Language::Es => "Partida con ayudas — no cuenta para récord ni racha.",
            Language::En => "Assisted game — unranked (does not count for records).",
            Language::Fr => "Partie avec aides — non classée (hors records).",
            Language::Pt => "Partida com ajudas — não conta para recorde.",
        }
    }

    pub fn victory_already_counted(&self) -> &'static str {
        match self {
            Language::Es => "Tablero ya resuelto o revelado previamente.",
            Language::En => "Board was already completed or revealed.",
            Language::Fr => "Grille déjà résolue ou révélée précédemment.",
            Language::Pt => "Tabuleiro já concluído ou revelado antes.",
        }
    }

    pub fn stats_warning_banner(&self) -> &'static str {
        match self {
            Language::Es => "Aviso: no se pudo leer stats.txt; guardado desactivado para proteger tus récords.",
            Language::En => "Warning: could not read stats.txt; saving paused to protect your records.",
            Language::Fr => "Attention : impossible de lire stats.txt ; sauvegarde suspendue.",
            Language::Pt => "Aviso: falha ao ler stats.txt; salvamento pausado para proteger seus recordes.",
        }
    }

    pub fn track_name(&self, track: MusicTrack) -> &'static str {
        match (self, track) {
            (Language::Es, MusicTrack::SakuraKoto) => "Jardín de Kioto (Japonés)",
            (Language::Es, MusicTrack::CalmFocus) => "Concentración suave",
            (Language::Es, MusicTrack::DeepFocus) => "Concentración máxima",
            (Language::Es, MusicTrack::ForestAnimals) => "Bosque y animales",
            (Language::Es, MusicTrack::ZenRain) => "Lluvia en el templo",
            (Language::Es, MusicTrack::LoFiChill) => "Atardecer Lo-Fi",

            (Language::En, MusicTrack::SakuraKoto) => "Kyoto Garden (Japanese)",
            (Language::En, MusicTrack::CalmFocus) => "Calm Focus",
            (Language::En, MusicTrack::DeepFocus) => "Maximum Focus",
            (Language::En, MusicTrack::ForestAnimals) => "Forest & Animals",
            (Language::En, MusicTrack::ZenRain) => "Temple Rain",
            (Language::En, MusicTrack::LoFiChill) => "Sunset Lo-Fi",

            (Language::Fr, MusicTrack::SakuraKoto) => "Jardin de Kyoto (Japonais)",
            (Language::Fr, MusicTrack::CalmFocus) => "Concentration douce",
            (Language::Fr, MusicTrack::DeepFocus) => "Concentration maximale",
            (Language::Fr, MusicTrack::ForestAnimals) => "Forêt et animaux",
            (Language::Fr, MusicTrack::ZenRain) => "Pluie au temple",
            (Language::Fr, MusicTrack::LoFiChill) => "Coucher de soleil Lo-Fi",

            (Language::Pt, MusicTrack::SakuraKoto) => "Jardim de Quioto (Japonês)",
            (Language::Pt, MusicTrack::CalmFocus) => "Concentração suave",
            (Language::Pt, MusicTrack::DeepFocus) => "Concentração máxima",
            (Language::Pt, MusicTrack::ForestAnimals) => "Floresta e animais",
            (Language::Pt, MusicTrack::ZenRain) => "Chuva no templo",
            (Language::Pt, MusicTrack::LoFiChill) => "Pôr do sol Lo-Fi",
        }
    }

    pub fn learn_btn(&self) -> &'static str {
        match self {
            Language::Es => "★ Aprender",
            Language::En => "★ Learn",
            Language::Fr => "★ Apprendre",
            Language::Pt => "★ Aprender",
        }
    }

    pub fn tutor_btn(&self) -> &'static str {
        match self {
            Language::Es => "✨ Tutor (T)",
            Language::En => "✨ Tutor (T)",
            Language::Fr => "✨ Tuteur (T)",
            Language::Pt => "✨ Tutor (T)",
        }
    }

    pub fn tutor_card_title(&self) -> &'static str {
        match self {
            Language::Es => "✨ Modo Tutor",
            Language::En => "✨ Tutor Mode",
            Language::Fr => "✨ Mode Tuteur",
            Language::Pt => "✨ Modo Tutor",
        }
    }

    pub fn tutor_apply_btn(&self) -> &'static str {
        match self {
            Language::Es => "Aplicar",
            Language::En => "Apply",
            Language::Fr => "Appliquer",
            Language::Pt => "Aplicar",
        }
    }

    pub fn academy_title(&self) -> &'static str {
        match self {
            Language::Es => "Academia de Sudoku — Aprende paso a paso",
            Language::En => "Sudoku Academy — Learn Step by Step",
            Language::Fr => "Académie de Sudoku — Apprendre pas à pas",
            Language::Pt => "Academia de Sudoku — Aprenda passo a passo",
        }
    }

    pub fn academy_progress(&self, idx: usize, total: usize) -> String {
        match self {
            Language::Es => format!("Lección {} de {}", idx + 1, total),
            Language::En => format!("Lesson {} of {}", idx + 1, total),
            Language::Fr => format!("Leçon {} sur {}", idx + 1, total),
            Language::Pt => format!("Lição {} de {}", idx + 1, total),
        }
    }

    pub fn academy_prev_btn(&self) -> &'static str {
        match self {
            Language::Es => "◀ Anterior",
            Language::En => "◀ Previous",
            Language::Fr => "◀ Précédent",
            Language::Pt => "◀ Anterior",
        }
    }

    pub fn academy_next_btn(&self) -> &'static str {
        match self {
            Language::Es => "Siguiente ▶",
            Language::En => "Next ▶",
            Language::Fr => "Suivant ▶",
            Language::Pt => "Próximo ▶",
        }
    }

    pub fn academy_reset_btn(&self) -> &'static str {
        match self {
            Language::Es => "↺ Reiniciar",
            Language::En => "↺ Reset",
            Language::Fr => "↺ Réinitialiser",
            Language::Pt => "↺ Reiniciar",
        }
    }

    pub fn academy_close_btn(&self) -> &'static str {
        match self {
            Language::Es => "Cerrar",
            Language::En => "Close",
            Language::Fr => "Fermer",
            Language::Pt => "Fechar",
        }
    }

    pub fn academy_start_easy_btn(&self) -> &'static str {
        match self {
            Language::Es => "★ ¡Empezar partida Fácil!",
            Language::En => "★ Start Easy Game!",
            Language::Fr => "★ Lancer une partie Facile !",
            Language::Pt => "★ Começar jogo Fácil!",
        }
    }

    pub fn academy_graduated_banner(&self) -> &'static str {
        match self {
            Language::Es => "★ ¡Completaste las 5 lecciones! Ya sabes jugar al Sudoku.",
            Language::En => "★ You completed all 5 lessons! You are ready to play.",
            Language::Fr => "★ Les 5 leçons sont terminées ! Vous êtes prêt à jouer.",
            Language::Pt => "★ Você concluiu as 5 lições! Já pode jogar Sudoku.",
        }
    }

    pub fn academy_lesson_copy(&self, kind: LessonKind) -> (&'static str, &'static str, &'static str) {
        match (self, kind) {
            (Language::Es, LessonKind::LastInRow) => (
                "1. Último número en una fila",
                "En cada fila deben aparecer los números del 1 al 9 sin repetir. La fila 1 ya tiene 8 números distintos.",
                "Mira qué número falta y colócalo en la casilla marcada.",
            ),
            (Language::En, LessonKind::LastInRow) => (
                "1. Last Number in a Row",
                "Every row must contain digits 1 through 9 with no duplicates. Row 1 already has 8 distinct digits.",
                "Find the missing digit and place it in the highlighted cell.",
            ),
            (Language::Fr, LessonKind::LastInRow) => (
                "1. Dernier chiffre d'une ligne",
                "Chaque ligne doit contenir les chiffres de 1 à 9 sans doublon. La ligne 1 possède déjà 8 chiffres.",
                "Trouvez le chiffre manquant et placez-le dans la case surlignée.",
            ),
            (Language::Pt, LessonKind::LastInRow) => (
                "1. Último número em uma linha",
                "Cada linha deve conter os números de 1 a 9 sem repetir. A linha 1 já tem 8 dígitos diferentes.",
                "Descubra qual número falta e coloque-o na célula destacada.",
            ),

            (Language::Es, LessonKind::LastInBox) => (
                "2. Último número en una caja 3×3",
                "La misma regla se aplica a cada bloque 3×3. El bloque central ya contiene 8 números del 1 al 9.",
                "Encuentra el único dígito que falta y completa la caja.",
            ),
            (Language::En, LessonKind::LastInBox) => (
                "2. Last Number in a 3×3 Box",
                "The same rule applies to each 3×3 box. The center box already contains 8 digits from 1 to 9.",
                "Find the single missing digit to complete the box.",
            ),
            (Language::Fr, LessonKind::LastInBox) => (
                "2. Dernier chiffre d'une région 3×3",
                "La même règle s'applique à chaque bloc 3×3. La région centrale contient déjà 8 chiffres.",
                "Trouvez l'unique chiffre manquant pour compléter le bloc.",
            ),
            (Language::Pt, LessonKind::LastInBox) => (
                "2. Último número em uma caixa 3×3",
                "A mesma regra vale para cada bloco 3×3. O bloco central já tem 8 números de 1 a 9.",
                "Encontre o único dígito que falta para completar a caixa.",
            ),

            (Language::Es, LessonKind::CrossHatching) => (
                "3. Descarte cruzado (Cross-Hatching)",
                "Queremos colocar el 9 en la caja superior izquierda. Los 9 de afuera (resaltados) bloquean las casillas marcadas con ×.",
                "Solo queda una casilla libre sin bloquear. ¡Coloca el 9 ahí!",
            ),
            (Language::En, LessonKind::CrossHatching) => (
                "3. Cross-Hatching",
                "We want to place 9 in the top-left 3×3 box. The highlighted 9s outside block the cells marked with ×.",
                "Only one unblocked cell remains. Place 9 there!",
            ),
            (Language::Fr, LessonKind::CrossHatching) => (
                "3. Élimination croisée",
                "Nous voulons placer le 9 dans la région en haut à gauche. Les 9 extérieurs bloquent les cases marquées ×.",
                "Une seule case reste disponible. Placez-y le 9 !",
            ),
            (Language::Pt, LessonKind::CrossHatching) => (
                "3. Eliminação cruzada",
                "Queremos colocar o 9 na caixa superior esquerda. Os 9 externos bloqueiam as células marcadas com ×.",
                "Só resta uma célula livre. Coloque o 9 ali!",
            ),

            (Language::Es, LessonKind::NakedSingle) => (
                "4. Candidato único",
                "Mira la casilla central: entre su fila y su columna ya aparecen los dígitos 1, 2, 3, 4, 6, 7, 8 y 9.",
                "Solo hay un número posible en todo el 1–9. ¿Cuál es?",
            ),
            (Language::En, LessonKind::NakedSingle) => (
                "4. Naked Single",
                "Look at the center cell: its row and column already contain 1, 2, 3, 4, 6, 7, 8, and 9.",
                "Only one digit from 1–9 is still legal here. Which one?",
            ),
            (Language::Fr, LessonKind::NakedSingle) => (
                "4. Candidat unique",
                "Observez la case centrale : sa ligne et sa colonne contiennent déjà 1, 2, 3, 4, 6, 7, 8 et 9.",
                "Un seul chiffre de 1 à 9 est encore possible. Lequel ?",
            ),
            (Language::Pt, LessonKind::NakedSingle) => (
                "4. Candidato único",
                "Observe a célula central: sua linha e coluna já contêm 1, 2, 3, 4, 6, 7, 8 e 9.",
                "Apenas um número de 1 a 9 é permitido aqui. Qual é?",
            ),

            (Language::Es, LessonKind::NotesChain) => (
                "5. Notas y reacción en cadena",
                "En la fila 1 faltan el 3 y el 8. El 3 de la columna 6 impide poner un 3 en (F1, C6), así que allí solo va el 8.",
                "Coloca primero el 8 y observa cómo se limpia la nota para resolver la siguiente casilla.",
            ),
            (Language::En, LessonKind::NotesChain) => (
                "5. Notes & Chain Reaction",
                "Row 1 only needs 3 and 8. The 3 in column 6 blocks 3 at (R1, C6), forcing 8 there.",
                "Place 8 first and watch the pencil notes clear to unlock the next cell.",
            ),
            (Language::Fr, LessonKind::NotesChain) => (
                "5. Notes et réaction en chaîne",
                "La ligne 1 n'a plus besoin que du 3 et du 8. Le 3 en colonne 6 bloque le 3 en (L1, C6), donc c'est un 8.",
                "Placez d'abord le 8 et voyez la note s'effacer pour débloquer la case suivante.",
            ),
            (Language::Pt, LessonKind::NotesChain) => (
                "5. Notas e reação em cadeia",
                "A linha 1 só precisa do 3 e do 8. O 3 na coluna 6 impede o 3 em (L1, C6), forçando o 8 lá.",
                "Coloque o 8 primeiro e veja as notas limparem para liberar a próxima célula.",
            ),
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
                ("Clic izq. / ⬆⬇⬅➡ / WASD", "Seleccionar celda"),
                ("Clic der. / 0 / Backsp. / Del", "Borrar celda o notas"),
                ("1 – 9 o teclado numérico", "Colocar número o nota"),
                ("M", "Activar / desactivar modo notas"),
                ("H  /  T", "Pista rápida  /  Modo Tutor explicado"),
                ("Ctrl+Z / Ctrl+Y", "Deshacer / Rehacer cambio"),
                ("C", "Comprobar errores en el tablero"),
                ("P", "Pausar o reanudar partida"),
                ("F1 / F2 / F3", "Guía / Academia / Música ON-OFF"),
            ],
            Language::En => [
                ("Left-click / ⬆⬇⬅➡ / WASD", "Select cell"),
                ("Right-click / 0 / Backsp. / Del", "Erase cell or notes"),
                ("1 – 9 or number pad", "Place digit or toggle note"),
                ("M", "Toggle pencil notes mode"),
                ("H  /  T", "Quick hint  /  Explained Tutor mode"),
                ("Ctrl+Z / Ctrl+Y", "Undo / Redo move"),
                ("C", "Check board for errors"),
                ("P", "Pause or resume game"),
                ("F1 / F2 / F3", "Guide / Academy / Music ON-OFF"),
            ],
            Language::Fr => [
                ("Clic gauche / ⬆⬇⬅➡ / WASD", "Sélectionner une case"),
                ("Clic droit / 0 / Retour / Suppr", "Effacer la case ou notes"),
                ("1 – 9 ou pavé numérique", "Placer un chiffre ou une note"),
                ("M", "Activer / désactiver le mode notes"),
                ("H  /  T", "Indice rapide  /  Mode Tuteur expliqué"),
                ("Ctrl+Z / Ctrl+Y", "Annuler / Rétablir le coup"),
                ("C", "Vérifier les erreurs"),
                ("P", "Mettre en pause ou reprendre"),
                ("F1 / F2 / F3", "Guide / Académie / Musique ON-OFF"),
            ],
            Language::Pt => [
                ("Clique esq. / ⬆⬇⬅➡ / WASD", "Selecionar célula"),
                ("Clique dir. / 0 / Backsp. / Del", "Apagar célula ou notas"),
                ("1 – 9 ou teclado numérico", "Colocar número ou nota"),
                ("M", "Alternar modo de notas"),
                ("H  /  T", "Dica rápida  /  Modo Tutor explicado"),
                ("Ctrl+Z / Ctrl+Y", "Desfazer / Refazer movimento"),
                ("C", "Verificar erros no tabuleiro"),
                ("P", "Pausar ou retomar jogo"),
                ("F1 / F2 / F3", "Guia / Academia / Música ON-OFF"),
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

        (Language::Es, StatusEvent::ConflictDetailed { digit, conflict_r, conflict_c, in_row, in_col, in_box, .. }) => {
            let reason = if in_row {
                "ya está en esta fila"
            } else if in_col {
                "ya está en esta columna"
            } else if in_box {
                "ya está en esta caja 3×3"
            } else {
                "repite un dígito"
            };
            format!("✖ El {digit} {reason} (choca con F{}, C{}).", conflict_r + 1, conflict_c + 1)
        }
        (Language::En, StatusEvent::ConflictDetailed { digit, conflict_r, conflict_c, in_row, in_col, in_box, .. }) => {
            let reason = if in_row {
                "is already in this row"
            } else if in_col {
                "is already in this column"
            } else if in_box {
                "is already in this 3×3 box"
            } else {
                "duplicates a digit"
            };
            format!("✖ {digit} {reason} (conflicts with R{}, C{}).", conflict_r + 1, conflict_c + 1)
        }
        (Language::Fr, StatusEvent::ConflictDetailed { digit, conflict_r, conflict_c, in_row, in_col, in_box, .. }) => {
            let reason = if in_row {
                "est déjà sur cette ligne"
            } else if in_col {
                "est déjà dans cette colonne"
            } else if in_box {
                "est déjà dans ce bloc 3×3"
            } else {
                "répète un chiffre"
            };
            format!("✖ {digit} {reason} (conflit avec L{}, C{}).", conflict_r + 1, conflict_c + 1)
        }
        (Language::Pt, StatusEvent::ConflictDetailed { digit, conflict_r, conflict_c, in_row, in_col, in_box, .. }) => {
            let reason = if in_row {
                "já está nesta linha"
            } else if in_col {
                "já está nesta coluna"
            } else if in_box {
                "já está nesta caixa 3×3"
            } else {
                "repete um dígito"
            };
            format!("✖ O {digit} {reason} (conflito com L{}, C{}).", conflict_r + 1, conflict_c + 1)
        }

        (Language::Es, StatusEvent::WrongDeadEnd { digit, dead_r, dead_c, .. }) => {
            format!("✖ El {digit} deja sin opciones a (F{}, C{}). Pulsa Ctrl+Z o T.", dead_r + 1, dead_c + 1)
        }
        (Language::En, StatusEvent::WrongDeadEnd { digit, dead_r, dead_c, .. }) => {
            format!("✖ {digit} leaves (R{}, C{}) with no candidates. Press Ctrl+Z or T.", dead_r + 1, dead_c + 1)
        }
        (Language::Fr, StatusEvent::WrongDeadEnd { digit, dead_r, dead_c, .. }) => {
            format!("✖ {digit} laisse (L{}, C{}) sans candidat. Appuyez sur Ctrl+Z ou T.", dead_r + 1, dead_c + 1)
        }
        (Language::Pt, StatusEvent::WrongDeadEnd { digit, dead_r, dead_c, .. }) => {
            format!("✖ O {digit} deixa (L{}, C{}) sem opções. Use Ctrl+Z ou T.", dead_r + 1, dead_c + 1)
        }

        (Language::Es, StatusEvent::WrongBreaksSolution { digit, row, col }) => {
            format!("✖ El {digit} en (F{}, C{}) no repite ahora, pero rompe la solución única.", row + 1, col + 1)
        }
        (Language::En, StatusEvent::WrongBreaksSolution { digit, row, col }) => {
            format!("✖ {digit} at (R{}, C{}) has no direct clash, but breaks the unique solution.", row + 1, col + 1)
        }
        (Language::Fr, StatusEvent::WrongBreaksSolution { digit, row, col }) => {
            format!("✖ {digit} en (L{}, C{}) ne crée pas de conflit direct, mais empêche la solution unique.", row + 1, col + 1)
        }
        (Language::Pt, StatusEvent::WrongBreaksSolution { digit, row, col }) => {
            format!("✖ O {digit} em (L{}, C{}) não repete agora, mas quebra a solução única.", row + 1, col + 1)
        }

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

pub fn format_tutorial_feedback(lang: Language, fb: &TutorialFeedback) -> String {
    match (lang, *fb) {
        (Language::Es, TutorialFeedback::Prompt) => "Selecciona la casilla objetivo y pulsa el número correcto (1–9).".into(),
        (Language::En, TutorialFeedback::Prompt) => "Select the target cell and press the right digit (1–9).".into(),
        (Language::Fr, TutorialFeedback::Prompt) => "Sélectionnez la case cible et choisissez le bon chiffre (1–9).".into(),
        (Language::Pt, TutorialFeedback::Prompt) => "Selecione a célula alvo e escolha o número correto (1–9).".into(),

        (Language::Es, TutorialFeedback::WrongCellFixed) => "Esa casilla ya es fija. Elige la casilla resaltada con borde dorado.".into(),
        (Language::En, TutorialFeedback::WrongCellFixed) => "That cell is a fixed clue. Pick the highlighted target cell.".into(),
        (Language::Fr, TutorialFeedback::WrongCellFixed) => "Cette case est fixe. Choisissez la case cible surlignée.".into(),
        (Language::Pt, TutorialFeedback::WrongCellFixed) => "Essa célula é fixa. Escolha a célula alvo destacada.".into(),

        (Language::Es, TutorialFeedback::WrongCellEmpty) => "Esa casilla está vacía, pero todavía no toca rellenarla. Elige la de borde dorado.".into(),
        (Language::En, TutorialFeedback::WrongCellEmpty) => "That cell is empty, but it's not the target step yet. Pick the gold-bordered cell.".into(),
        (Language::Fr, TutorialFeedback::WrongCellEmpty) => "Cette case est vide, mais ce n'est pas la cible. Choisissez la case dorée.".into(),
        (Language::Pt, TutorialFeedback::WrongCellEmpty) => "Essa célula está vazia, mas ainda não é o alvo. Escolha a de borda dourada.".into(),

        (Language::Es, TutorialFeedback::WrongConflict { digit, conflict_r, conflict_c }) => {
            format!("El {digit} no vale: choca con el {digit} en (F{}, C{}).", conflict_r + 1, conflict_c + 1)
        }
        (Language::En, TutorialFeedback::WrongConflict { digit, conflict_r, conflict_c }) => {
            format!("{digit} conflicts with the existing {digit} at (R{}, C{}).", conflict_r + 1, conflict_c + 1)
        }
        (Language::Fr, TutorialFeedback::WrongConflict { digit, conflict_r, conflict_c }) => {
            format!("Le {digit} est en conflit avec celui en (L{}, C{}).", conflict_r + 1, conflict_c + 1)
        }
        (Language::Pt, TutorialFeedback::WrongConflict { digit, conflict_r, conflict_c }) => {
            format!("O {digit} entra em conflito com o {digit} em (L{}, C{}).", conflict_r + 1, conflict_c + 1)
        }

        (Language::Es, TutorialFeedback::WrongNotSolution { digit }) => {
            format!("El {digit} no choca ahora, pero no es el número lógico para esta lección. ¡Observa las pistas!")
        }
        (Language::En, TutorialFeedback::WrongNotSolution { digit }) => {
            format!("{digit} doesn't clash right now, but it's not the forced logical choice. Check the clues!")
        }
        (Language::Fr, TutorialFeedback::WrongNotSolution { digit }) => {
            format!("Le {digit} n'est pas en conflit direct, mais ce n'est pas le choix logique. Regardez les indices !")
        }
        (Language::Pt, TutorialFeedback::WrongNotSolution { digit }) => {
            format!("O {digit} não conflita agora, mas não é a escolha lógica desta lição. Observe as pistas!")
        }

        (Language::Es, TutorialFeedback::GoodStep { digit, remaining }) => {
            format!("✔ ¡Bien hecho! Colocado el {digit}. Faltan {remaining} paso(s): mira las notas actualizadas.")
        }
        (Language::En, TutorialFeedback::GoodStep { digit, remaining }) => {
            format!("✔ Nice! Placed {digit}. {remaining} step(s) left: check the updated notes.")
        }
        (Language::Fr, TutorialFeedback::GoodStep { digit, remaining }) => {
            format!("✔ Bien joué ! {digit} placé. Encore {remaining} étape(s) : regardez les notes.")
        }
        (Language::Pt, TutorialFeedback::GoodStep { digit, remaining }) => {
            format!("✔ Muito bem! Colocado {digit}. Falta(m) {remaining} passo(s): veja as notas.")
        }

        (Language::Es, TutorialFeedback::LessonComplete) => "★ ¡Lección completada! Excelente trabajo.".into(),
        (Language::En, TutorialFeedback::LessonComplete) => "★ Lesson complete! Great job.".into(),
        (Language::Fr, TutorialFeedback::LessonComplete) => "★ Leçon terminée ! Excellent travail.".into(),
        (Language::Pt, TutorialFeedback::LessonComplete) => "★ Lição concluída! Excelente trabalho.".into(),
    }
}

pub fn format_tutor_suggestion(lang: Language, sug: &TutorSuggestion) -> String {
    let r = sug.row + 1;
    let c = sug.col + 1;
    let d = sug.digit;
    match (lang, sug.reason) {
        (Language::Es, HintReason::FixMistake) => format!("Primero corrige (F{r}, C{c}): ese número no coincide con la solución."),
        (Language::En, HintReason::FixMistake) => format!("Fix (R{r}, C{c}) first: that digit does not match the solution."),
        (Language::Fr, HintReason::FixMistake) => format!("Corrigez d'abord (L{r}, C{c}) : ce chiffre ne correspond pas."),
        (Language::Pt, HintReason::FixMistake) => format!("Corrija primeiro (L{r}, C{c}): esse número não corresponde à solução."),

        (Language::Es, HintReason::LastInRow { row }) => format!("Fila {} casi completa: solo falta el {d} en (F{r}, C{c}).", row + 1),
        (Language::En, HintReason::LastInRow { row }) => format!("Row {} is almost full: only {d} fits at (R{r}, C{c}).", row + 1),
        (Language::Fr, HintReason::LastInRow { row }) => format!("Ligne {} presque pleine : seul le {d} manque en (L{r}, C{c}).", row + 1),
        (Language::Pt, HintReason::LastInRow { row }) => format!("Linha {} quase cheia: só falta o {d} em (L{r}, C{c}).", row + 1),

        (Language::Es, HintReason::LastInCol { col }) => format!("Columna {} casi completa: solo falta el {d} en (F{r}, C{c}).", col + 1),
        (Language::En, HintReason::LastInCol { col }) => format!("Column {} is almost full: only {d} fits at (R{r}, C{c}).", col + 1),
        (Language::Fr, HintReason::LastInCol { col }) => format!("Colonne {} presque pleine : seul le {d} manque en (L{r}, C{c}).", col + 1),
        (Language::Pt, HintReason::LastInCol { col }) => format!("Coluna {} quase cheia: só falta o {d} em (L{r}, C{c}).", col + 1),

        (Language::Es, HintReason::LastInBox { .. }) => format!("Caja 3×3 casi completa: el único número que falta es {d} en (F{r}, C{c})."),
        (Language::En, HintReason::LastInBox { .. }) => format!("3×3 box is almost full: the only missing digit is {d} at (R{r}, C{c})."),
        (Language::Fr, HintReason::LastInBox { .. }) => format!("Région 3×3 presque pleine : seul le {d} manque en (L{r}, C{c})."),
        (Language::Pt, HintReason::LastInBox { .. }) => format!("Caixa 3×3 quase cheia: o único número que falta é {d} em (L{r}, C{c})."),

        (Language::Es, HintReason::NakedSingle) => format!("Candidato único en (F{r}, C{c}): por fila, columna y caja solo cabe el {d}."),
        (Language::En, HintReason::NakedSingle) => format!("Naked single at (R{r}, C{c}): only {d} is legally allowed here."),
        (Language::Fr, HintReason::NakedSingle) => format!("Candidat unique en (L{r}, C{c}) : seul le {d} est valide ici."),
        (Language::Pt, HintReason::NakedSingle) => format!("Candidato único em (L{r}, C{c}): apenas o {d} é permitido aqui."),

        (Language::Es, HintReason::HiddenSingleBox { .. }) => format!("En esta caja 3×3, el {d} solo puede ir en (F{r}, C{c}) (descarte cruzado)."),
        (Language::En, HintReason::HiddenSingleBox { .. }) => format!("In this 3×3 box, {d} can only go at (R{r}, C{c}) (cross-hatching)."),
        (Language::Fr, HintReason::HiddenSingleBox { .. }) => format!("Dans ce bloc 3×3, le {d} ne peut aller qu'en (L{r}, C{c})."),
        (Language::Pt, HintReason::HiddenSingleBox { .. }) => format!("Nesta caixa 3×3, o {d} só pode ir em (L{r}, C{c})."),

        (Language::Es, HintReason::HiddenSingleRow { row }) => format!("En la fila {}, el único hueco válido para el {d} es (F{r}, C{c}).", row + 1),
        (Language::En, HintReason::HiddenSingleRow { row }) => format!("In row {}, the only valid spot for {d} is (R{r}, C{c}).", row + 1),
        (Language::Fr, HintReason::HiddenSingleRow { row }) => format!("Sur la ligne {}, la seule place pour le {d} est (L{r}, C{c}).", row + 1),
        (Language::Pt, HintReason::HiddenSingleRow { row }) => format!("Na linha {}, o único lugar válido para o {d} é (L{r}, C{c}).", row + 1),

        (Language::Es, HintReason::HiddenSingleCol { col }) => format!("En la columna {}, el único hueco válido para el {d} es (F{r}, C{c}).", col + 1),
        (Language::En, HintReason::HiddenSingleCol { col }) => format!("In column {}, the only valid spot for {d} is (R{r}, C{c}).", col + 1),
        (Language::Fr, HintReason::HiddenSingleCol { col }) => format!("Sur la colonne {}, la seule place pour le {d} est (L{r}, C{c}).", col + 1),
        (Language::Pt, HintReason::HiddenSingleCol { col }) => format!("Na coluna {}, o único lugar válido para o {d} é (L{r}, C{c}).", col + 1),

        (Language::Es, HintReason::PointingPair { elim_digit, .. }) => format!("Candidatos bloqueados: en esa caja el {elim_digit} queda alineado y se descarta en (F{r}, C{c}), dejando solo el {d}."),
        (Language::En, HintReason::PointingPair { elim_digit, .. }) => format!("Pointing candidates: {elim_digit} is locked in that box's line, eliminating it at (R{r}, C{c}) and forcing {d}."),
        (Language::Fr, HintReason::PointingPair { elim_digit, .. }) => format!("Candidats alignés : le {elim_digit} est bloqué dans ce bloc, s'élimine en (L{r}, C{c}) et force le {d}."),
        (Language::Pt, HintReason::PointingPair { elim_digit, .. }) => format!("Candidatos bloqueados: o {elim_digit} fica alinhado na caixa e é eliminado em (L{r}, C{c}), forçando o {d}."),

        (Language::Es, HintReason::NakedPair { pair_a, pair_b }) => format!("Pareja desnuda ({pair_a}, {pair_b}): al descartarla de (F{r}, C{c}), solo queda el {d}."),
        (Language::En, HintReason::NakedPair { pair_a, pair_b }) => format!("Naked pair ({pair_a}, {pair_b}): eliminating those two digits leaves only {d} at (R{r}, C{c})."),
        (Language::Fr, HintReason::NakedPair { pair_a, pair_b }) => format!("Paire nue ({pair_a}, {pair_b}) : en les retirant de (L{r}, C{c}), il ne reste que le {d}."),
        (Language::Pt, HintReason::NakedPair { pair_a, pair_b }) => format!("Par nu ({pair_a}, {pair_b}): eliminando ambos em (L{r}, C{c}), resta apenas o {d}."),

        (Language::Es, HintReason::AdvancedStep) => format!("Requiere una técnica experta. Como pista directa, (F{r}, C{c}) es {d}."),
        (Language::En, HintReason::AdvancedStep) => format!("Requires an expert technique. As a direct hint, (R{r}, C{c}) is {d}."),
        (Language::Fr, HintReason::AdvancedStep) => format!("Technique experte requise. En indice direct, (L{r}, C{c}) vaut {d}."),
        (Language::Pt, HintReason::AdvancedStep) => format!("Requer técnica avançada. Como dica direta, (L{r}, C{c}) é {d}."),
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
    fn all_lessons_and_tutor_reasons_translated() {
        let kinds = [
            LessonKind::LastInRow,
            LessonKind::LastInBox,
            LessonKind::CrossHatching,
            LessonKind::NakedSingle,
            LessonKind::NotesChain,
        ];
        let reasons = [
            HintReason::FixMistake,
            HintReason::LastInRow { row: 0 },
            HintReason::LastInCol { col: 1 },
            HintReason::LastInBox { box_r: 0, box_c: 0 },
            HintReason::NakedSingle,
            HintReason::HiddenSingleBox { box_r: 1, box_c: 1 },
            HintReason::HiddenSingleRow { row: 2 },
            HintReason::HiddenSingleCol { col: 3 },
            HintReason::PointingPair { box_r: 0, box_c: 1, elim_digit: 7 },
            HintReason::NakedPair { pair_a: 2, pair_b: 5 },
            HintReason::AdvancedStep,
        ];
        let forbidden = ['‖', '✕', '✦', '✓', '←', '↑', '→', '↓'];
        for lang in Language::ALL {
            for kind in kinds {
                let (t, b, g) = lang.academy_lesson_copy(kind);
                assert!(!t.is_empty() && !b.is_empty() && !g.is_empty());
                for ch in forbidden {
                    assert!(!t.contains(ch) && !b.contains(ch) && !g.contains(ch));
                }
            }
            for reason in reasons {
                let sug = TutorSuggestion {
                    row: 0,
                    col: 0,
                    digit: 5,
                    reason,
                };
                let text = format_tutor_suggestion(lang, &sug);
                assert!(!text.is_empty());
                for ch in forbidden {
                    assert!(!text.contains(ch));
                }
            }
            for (k, d) in lang.help_controls_rows() {
                for ch in forbidden {
                    assert!(!k.contains(ch) && !d.contains(ch));
                }
            }
            for s in [
                lang.pause_btn(),
                lang.clear_btn(),
                lang.hint_btn(),
                lang.check_btn(),
                lang.tutor_btn(),
                lang.tutor_card_title(),
                lang.music_off_option(),
                lang.shortcuts_bar(),
            ] {
                for ch in forbidden {
                    assert!(!s.contains(ch), "glifo faltante {ch} en {s}");
                }
            }
        }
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
            for track in MusicTrack::ALL {
                assert!(!lang.track_name(track).is_empty());
            }
            assert!(!lang.music_status_btn(true).is_empty());
            assert!(!lang.music_status_btn(false).is_empty());
            assert!(!lang.music_off_option().is_empty());
        }
    }
}
