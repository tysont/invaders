//! ABOUTME: Wave generation and difficulty scaling logic.
//! ABOUTME: Controls enemy composition, speed, and behavior intensity per wave.

use crate::entities::{Enemy, EnemyKind};

pub struct WaveConfig {
    pub enemies: Vec<(EnemyKind, u8)>,
    pub enemy_speed: f32,
    pub shoot_chance: f32,
    pub formation_speed: f32,
    pub powerup_drop_chance: f32,
}

pub fn is_boss_wave(wave: u32) -> bool {
    wave > 0 && wave % 5 == 0
}

pub fn wave_config(wave: u32) -> WaveConfig {
    let scale = 1.0 + 0.1 * (wave as f32).ln().max(0.0);
    let base_count = (4.0 * scale).min(12.0) as u8;

    let mut enemies = vec![(EnemyKind::Grunt, base_count)];

    if wave >= 4 {
        enemies.push((EnemyKind::Zigzag, ((base_count / 2) as f32 * scale).min(8.0) as u8));
    }
    if wave >= 6 {
        enemies.push((EnemyKind::Tank, (scale).min(4.0) as u8));
    }
    if wave >= 8 {
        enemies.push((EnemyKind::Diver, (scale).min(4.0) as u8));
    }
    if wave >= 10 {
        enemies.push((EnemyKind::Spawner, (scale * 0.5).min(3.0) as u8));
    }

    WaveConfig {
        enemies,
        enemy_speed: 0.2 * scale,
        shoot_chance: 0.003 * scale,
        formation_speed: 0.3 * scale,
        powerup_drop_chance: (0.12 - 0.003 * wave as f32).max(0.05),
    }
}

pub fn spawn_wave(wave: u32, field_width: u16) -> Vec<Enemy> {
    let config = wave_config(wave);
    let mut enemies = Vec::new();

    let mut row = 3.0_f32;
    for (kind, count) in &config.enemies {
        let sprite_w = kind.sprite().lines.iter().map(|l| l.chars().count()).max().unwrap_or(4) as f32;
        let spacing = sprite_w + 2.0;
        let total_width = *count as f32 * spacing;
        let start_x = (field_width as f32 - total_width) / 2.0;

        for i in 0..*count {
            let x = start_x + i as f32 * spacing;
            enemies.push(Enemy::new(*kind, x, row));
        }

        let sprite_h = kind.sprite().lines.len() as f32;
        row += sprite_h + 1.0;
    }

    enemies
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wave_1_has_only_grunts() {
        let config = wave_config(1);
        assert_eq!(config.enemies.len(), 1);
        assert_eq!(config.enemies[0].0, EnemyKind::Grunt);
    }

    #[test]
    fn wave_4_introduces_zigzag() {
        let config = wave_config(4);
        assert!(config.enemies.iter().any(|(k, _)| *k == EnemyKind::Zigzag));
    }

    #[test]
    fn boss_waves_are_every_5() {
        assert!(!is_boss_wave(0));
        assert!(!is_boss_wave(1));
        assert!(is_boss_wave(5));
        assert!(is_boss_wave(10));
        assert!(!is_boss_wave(7));
    }

    #[test]
    fn spawn_wave_creates_enemies() {
        let enemies = spawn_wave(1, 80);
        assert!(!enemies.is_empty());
    }

    #[test]
    fn difficulty_scales_up() {
        let early = wave_config(1);
        let late = wave_config(20);
        assert!(late.enemy_speed > early.enemy_speed);
        assert!(late.shoot_chance > early.shoot_chance);
    }
}
