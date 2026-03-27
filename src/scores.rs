//! ABOUTME: High score persistence using JSON file storage.
//! ABOUTME: Loads and saves top 10 scores to ~/.invaders_scores.json.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoreEntry {
    pub name: String,
    pub score: u32,
    pub wave: u32,
    pub date: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HighScores {
    pub entries: Vec<ScoreEntry>,
}

impl HighScores {
    fn file_path() -> Option<PathBuf> {
        dirs::home_dir().map(|h| h.join(".invaders_scores.json"))
    }

    pub fn load() -> Self {
        Self::file_path()
            .and_then(|path| fs::read_to_string(path).ok())
            .and_then(|data| serde_json::from_str(&data).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        if let Some(path) = Self::file_path() {
            if let Ok(data) = serde_json::to_string_pretty(self) {
                let _ = fs::write(path, data);
            }
        }
    }

    pub fn qualifies(&self, score: u32) -> bool {
        self.entries.len() < 10 || self.entries.last().is_some_and(|e| score > e.score)
    }

    pub fn insert(&mut self, entry: ScoreEntry) {
        self.entries.push(entry);
        self.entries.sort_by(|a, b| b.score.cmp(&a.score));
        self.entries.truncate(10);
    }

    pub fn highest(&self) -> u32 {
        self.entries.first().map(|e| e.score).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(score: u32) -> ScoreEntry {
        ScoreEntry {
            name: "TST".to_string(),
            score,
            wave: 1,
            date: "2026-01-01".to_string(),
        }
    }

    #[test]
    fn empty_scores_qualifies_any() {
        let scores = HighScores::default();
        assert!(scores.qualifies(1));
    }

    #[test]
    fn insert_sorts_descending() {
        let mut scores = HighScores::default();
        scores.insert(entry(100));
        scores.insert(entry(300));
        scores.insert(entry(200));
        assert_eq!(scores.entries[0].score, 300);
        assert_eq!(scores.entries[2].score, 100);
    }

    #[test]
    fn truncates_to_10() {
        let mut scores = HighScores::default();
        for i in 0..15 {
            scores.insert(entry(i * 100));
        }
        assert_eq!(scores.entries.len(), 10);
    }

    #[test]
    fn serialization_roundtrip() {
        let mut scores = HighScores::default();
        scores.insert(entry(500));
        let json = serde_json::to_string(&scores).unwrap();
        let loaded: HighScores = serde_json::from_str(&json).unwrap();
        assert_eq!(loaded.entries[0].score, 500);
    }
}
