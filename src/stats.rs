use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::generator::Difficulty;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DifficultyStats {
    pub games_won: u32,
    pub best_time_secs: Option<u64>,
    pub current_streak: u32,
    pub best_streak: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatsStore {
    pub easy: DifficultyStats,
    pub medium: DifficultyStats,
    pub hard: DifficultyStats,
    pub expert: DifficultyStats,
    pub pref_language: String,
    pub pref_theme: String,
    pub tutorial_completed_mask: u8,
    pub pref_music_track: String,
    pub pref_music_enabled: bool,
    pub pref_music_volume: u8,
    pub pref_sfx_enabled: bool,
}

impl Default for StatsStore {
    fn default() -> Self {
        Self {
            easy: DifficultyStats::default(),
            medium: DifficultyStats::default(),
            hard: DifficultyStats::default(),
            expert: DifficultyStats::default(),
            pref_language: String::from("ES"),
            pref_theme: String::from("sakura"),
            tutorial_completed_mask: 0,
            pref_music_track: String::from("sakura_koto"),
            pref_music_enabled: true,
            pref_music_volume: 45,
            pref_sfx_enabled: true,
        }
    }
}

impl StatsStore {
    pub fn default_path() -> PathBuf {
        if let Ok(appdata) = env::var("APPDATA") {
            let trimmed = appdata.trim();
            if !trimmed.is_empty() {
                return PathBuf::from(trimmed).join("sudoku-rust").join("stats.txt");
            }
        }
        PathBuf::from("sudoku_stats.txt")
    }

    pub fn mark_lesson_done(&mut self, index: usize) {
        if index < 8 {
            self.tutorial_completed_mask |= 1u8 << index;
        }
    }

    pub fn is_lesson_done(&self, index: usize) -> bool {
        index < 8 && (self.tutorial_completed_mask & (1u8 << index)) != 0
    }

    pub fn completed_lessons_count(&self) -> usize {
        (self.tutorial_completed_mask & 0b0001_1111).count_ones() as usize
    }

    pub fn get(&self, difficulty: Difficulty) -> &DifficultyStats {
        match difficulty {
            Difficulty::Easy => &self.easy,
            Difficulty::Medium => &self.medium,
            Difficulty::Hard => &self.hard,
            Difficulty::Expert => &self.expert,
        }
    }

    pub fn get_mut(&mut self, difficulty: Difficulty) -> &mut DifficultyStats {
        match difficulty {
            Difficulty::Easy => &mut self.easy,
            Difficulty::Medium => &mut self.medium,
            Difficulty::Hard => &mut self.hard,
            Difficulty::Expert => &mut self.expert,
        }
    }

    /// Registra una victoria y devuelve `true` si se logró un nuevo mejor tiempo.
    pub fn record_win(&mut self, difficulty: Difficulty, elapsed_secs: u64) -> bool {
        let entry = self.get_mut(difficulty);
        entry.games_won += 1;
        entry.current_streak += 1;
        if entry.current_streak > entry.best_streak {
            entry.best_streak = entry.current_streak;
        }
        let is_new_best = match entry.best_time_secs {
            None => true,
            Some(prev) => elapsed_secs < prev,
        };
        if is_new_best {
            entry.best_time_secs = Some(elapsed_secs);
        }
        is_new_best
    }

    pub fn record_abandon(&mut self, difficulty: Difficulty) {
        self.get_mut(difficulty).current_streak = 0;
    }

    pub fn serialize(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!("pref.language={}\n", self.pref_language));
        out.push_str(&format!("pref.theme={}\n", self.pref_theme));
        out.push_str(&format!(
            "pref.tutorial_mask={}\n",
            self.tutorial_completed_mask
        ));
        out.push_str(&format!("pref.music_track={}\n", self.pref_music_track));
        out.push_str(&format!("pref.music_enabled={}\n", self.pref_music_enabled));
        out.push_str(&format!("pref.music_volume={}\n", self.pref_music_volume));
        out.push_str(&format!("pref.sfx_enabled={}\n", self.pref_sfx_enabled));
        let sections = [
            ("easy", &self.easy),
            ("medium", &self.medium),
            ("hard", &self.hard),
            ("expert", &self.expert),
        ];
        for (name, st) in sections {
            out.push_str(&format!("{name}.games_won={}\n", st.games_won));
            let best = st
                .best_time_secs
                .map(|v| v.to_string())
                .unwrap_or_default();
            out.push_str(&format!("{name}.best_time_secs={best}\n"));
            out.push_str(&format!("{name}.current_streak={}\n", st.current_streak));
            out.push_str(&format!("{name}.best_streak={}\n", st.best_streak));
        }
        out
    }

    pub fn deserialize(content: &str) -> Self {
        let mut store = Self::default();
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let Some((key, value)) = trimmed.split_once('=') else {
                continue;
            };
            let Some((section, field)) = key.split_once('.') else {
                continue;
            };
            if section == "pref" {
                match field {
                    "language" if !value.trim().is_empty() => {
                        store.pref_language = value.trim().to_uppercase();
                    }
                    "theme" if !value.trim().is_empty() => {
                        store.pref_theme = value.trim().to_lowercase();
                    }
                    "tutorial_mask" => {
                        if let Ok(v) = value.trim().parse::<u8>() {
                            store.tutorial_completed_mask = v;
                        }
                    }
                    "music_track" if !value.trim().is_empty() => {
                        store.pref_music_track = value.trim().to_lowercase();
                    }
                    "music_enabled" => {
                        if let Ok(v) = value.trim().parse::<bool>() {
                            store.pref_music_enabled = v;
                        }
                    }
                    "music_volume" => {
                        if let Ok(v) = value.trim().parse::<u8>() {
                            store.pref_music_volume = v.min(100);
                        }
                    }
                    "sfx_enabled" => {
                        if let Ok(v) = value.trim().parse::<bool>() {
                            store.pref_sfx_enabled = v;
                        }
                    }
                    _ => {}
                }
                continue;
            }
            let target = match section {
                "easy" => &mut store.easy,
                "medium" => &mut store.medium,
                "hard" => &mut store.hard,
                "expert" => &mut store.expert,
                _ => continue,
            };
            match field {
                "games_won" => {
                    if let Ok(v) = value.parse::<u32>() {
                        target.games_won = v;
                    }
                }
                "best_time_secs" => {
                    target.best_time_secs = if value.is_empty() {
                        None
                    } else {
                        value.parse::<u64>().ok()
                    };
                }
                "current_streak" => {
                    if let Ok(v) = value.parse::<u32>() {
                        target.current_streak = v;
                    }
                }
                "best_streak" => {
                    if let Ok(v) = value.parse::<u32>() {
                        target.best_streak = v;
                    }
                }
                _ => {}
            }
        }
        store
    }

    pub fn load_from_path(path: &Path) -> Self {
        match fs::read_to_string(path) {
            Ok(content) => Self::deserialize(&content),
            Err(_) => Self::default(),
        }
    }

    pub fn save_to_path(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        fs::write(path, self.serialize())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_win_tracks_best_time_and_streaks() {
        let mut store = StatsStore::default();
        assert!(store.record_win(Difficulty::Medium, 180));
        assert_eq!(store.get(Difficulty::Medium).games_won, 1);
        assert_eq!(store.get(Difficulty::Medium).best_time_secs, Some(180));
        assert_eq!(store.get(Difficulty::Medium).current_streak, 1);
        assert_eq!(store.get(Difficulty::Medium).best_streak, 1);

        assert!(!store.record_win(Difficulty::Medium, 240));
        assert_eq!(store.get(Difficulty::Medium).best_time_secs, Some(180));
        assert_eq!(store.get(Difficulty::Medium).current_streak, 2);

        store.record_abandon(Difficulty::Medium);
        assert_eq!(store.get(Difficulty::Medium).current_streak, 0);
        assert_eq!(store.get(Difficulty::Medium).best_streak, 2);

        assert!(store.record_win(Difficulty::Medium, 120));
        assert_eq!(store.get(Difficulty::Medium).best_time_secs, Some(120));
    }

    #[test]
    fn tutorial_mask_helpers() {
        let mut store = StatsStore::default();
        assert_eq!(store.completed_lessons_count(), 0);
        store.mark_lesson_done(0);
        store.mark_lesson_done(3);
        assert!(store.is_lesson_done(0));
        assert!(!store.is_lesson_done(1));
        assert!(store.is_lesson_done(3));
        assert_eq!(store.completed_lessons_count(), 2);
    }

    #[test]
    fn round_trip_save_and_load_with_prefs() {
        let mut store = StatsStore {
            pref_language: String::from("EN"),
            pref_theme: String::from("emerald"),
            pref_music_track: String::from("forest_animals"),
            pref_music_enabled: false,
            pref_music_volume: 70,
            pref_sfx_enabled: false,
            ..Default::default()
        };
        store.mark_lesson_done(0);
        store.mark_lesson_done(4);
        store.record_win(Difficulty::Easy, 95);
        store.record_win(Difficulty::Expert, 610);

        let path = env::temp_dir().join(format!(
            "sudoku_rust_stats_test_{}.txt",
            std::process::id()
        ));
        store.save_to_path(&path).expect("debe guardar stats");
        let loaded = StatsStore::load_from_path(&path);
        let _ = fs::remove_file(&path);

        assert_eq!(loaded, store);
    }
}
