//! ABOUTME: Data types for all game entities — player, enemies, bullets, power-ups, bosses.
//! ABOUTME: Pure data structs with enum variants for behavioral differences.

use crate::sprites;

#[derive(Debug, Clone, Copy)]
pub struct Pos {
    pub x: f32,
    pub y: f32,
}

impl Pos {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn col(&self) -> u16 {
        self.x.round() as u16
    }

    pub fn row(&self) -> u16 {
        self.y.round() as u16
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponType {
    Normal,
    Spread,
    Rapid,
    Laser,
}

#[derive(Debug, Clone)]
pub struct Player {
    pub pos: Pos,
    pub vx: f32,
    pub lives: u8,
    pub weapon: WeaponType,
    pub weapon_ticks: u32,
    pub shield_ticks: u32,
    pub score_boost_ticks: u32,
    pub shoot_cooldown: u32,
    pub invincible_ticks: u32,
}

impl Player {
    pub fn new(field_width: u16) -> Self {
        let w = sprites::sprite_width(&sprites::PLAYER) as f32;
        Self {
            pos: Pos::new((field_width as f32 - w) / 2.0, 0.0), // y set by game
            vx: 0.0,
            lives: 3,
            weapon: WeaponType::Normal,
            weapon_ticks: 0,
            shield_ticks: 0,
            score_boost_ticks: 0,
            shoot_cooldown: 0,
            invincible_ticks: 0,
        }
    }

    pub fn fire_rate(&self) -> u32 {
        match self.weapon {
            WeaponType::Rapid => 4,
            _ => 8,
        }
    }

    pub fn width(&self) -> f32 {
        sprites::sprite_width(&sprites::PLAYER) as f32
    }

    pub fn height(&self) -> f32 {
        sprites::sprite_height(&sprites::PLAYER) as f32
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EnemyKind {
    Grunt,
    Zigzag,
    Tank,
    Diver,
    Spawner,
}

impl EnemyKind {
    pub fn max_hp(&self) -> u8 {
        match self {
            EnemyKind::Grunt => 1,
            EnemyKind::Zigzag => 1,
            EnemyKind::Tank => 3,
            EnemyKind::Diver => 1,
            EnemyKind::Spawner => 2,
        }
    }

    pub fn score_value(&self) -> u32 {
        match self {
            EnemyKind::Grunt => 100,
            EnemyKind::Zigzag => 150,
            EnemyKind::Tank => 300,
            EnemyKind::Diver => 200,
            EnemyKind::Spawner => 250,
        }
    }

    pub fn sprite(&self) -> &'static sprites::SpriteInfo {
        match self {
            EnemyKind::Grunt => &sprites::GRUNT,
            EnemyKind::Zigzag => &sprites::ZIGZAG,
            EnemyKind::Tank => &sprites::TANK,
            EnemyKind::Diver => &sprites::DIVER,
            EnemyKind::Spawner => &sprites::SPAWNER,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Enemy {
    pub kind: EnemyKind,
    pub pos: Pos,
    pub hp: u8,
    pub tick: u32,
    pub formation_pos: Pos,
    pub diving: bool,
}

impl Enemy {
    pub fn new(kind: EnemyKind, formation_x: f32, formation_y: f32) -> Self {
        Self {
            kind,
            pos: Pos::new(formation_x, formation_y),
            hp: kind.max_hp(),
            tick: 0,
            formation_pos: Pos::new(formation_x, formation_y),
            diving: false,
        }
    }

    pub fn width(&self) -> f32 {
        sprites::sprite_width(self.kind.sprite()) as f32
    }

    pub fn height(&self) -> f32 {
        sprites::sprite_height(self.kind.sprite()) as f32
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BulletKind {
    Normal,
    Spread,
    Laser,
    EnemyNormal,
    BossAimed,
    BossSpread,
}

#[derive(Debug, Clone, Copy)]
pub struct Bullet {
    pub pos: Pos,
    pub dx: f32,
    pub dy: f32,
    pub kind: BulletKind,
}

impl Bullet {
    pub fn player(x: f32, y: f32, kind: BulletKind) -> Self {
        let (dx, dy) = match kind {
            BulletKind::Laser => (0.0, -1.5),
            _ => (0.0, -1.0),
        };
        Self {
            pos: Pos::new(x, y),
            dx,
            dy,
            kind,
        }
    }

    pub fn enemy(x: f32, y: f32) -> Self {
        Self {
            pos: Pos::new(x, y),
            dx: 0.0,
            dy: 0.5,
            kind: BulletKind::EnemyNormal,
        }
    }

    pub fn is_player_bullet(&self) -> bool {
        matches!(
            self.kind,
            BulletKind::Normal | BulletKind::Spread | BulletKind::Laser
        )
    }

    pub fn width(&self) -> f32 {
        match self.kind {
            BulletKind::Laser => 1.0,
            _ => 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerUpKind {
    Shield,
    SpreadShot,
    RapidFire,
    Laser,
    ExtraLife,
    ScoreBoost,
}

#[derive(Debug, Clone, Copy)]
pub struct PowerUp {
    pub pos: Pos,
    pub kind: PowerUpKind,
    pub tick: u32,
}

#[derive(Debug, Clone)]
pub struct Boss {
    pub pos: Pos,
    pub hp: u16,
    pub max_hp: u16,
    pub attack_timer: u32,
    pub direction: f32,
    pub speed: f32,
}

impl Boss {
    pub fn new(wave: u32, field_width: u16) -> Self {
        let max_hp = 20 + (wave as u16) * 5;
        let w = sprites::sprite_width(&sprites::BOSS[0]) as f32;
        Self {
            pos: Pos::new((field_width as f32 - w) / 2.0, 2.0),
            hp: max_hp,
            max_hp,
            attack_timer: 0,
            direction: 1.0,
            speed: 0.3,
        }
    }

    pub fn phase(&self) -> usize {
        let pct = self.hp as f32 / self.max_hp as f32;
        if pct > 0.5 {
            0
        } else if pct > 0.25 {
            1
        } else {
            2
        }
    }

    pub fn sprite(&self) -> &'static sprites::SpriteInfo {
        &sprites::BOSS[self.phase()]
    }

    pub fn width(&self) -> f32 {
        sprites::sprite_width(self.sprite()) as f32
    }

    pub fn height(&self) -> f32 {
        sprites::sprite_height(self.sprite()) as f32
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Particle {
    pub pos: Pos,
    pub char: char,
    pub ticks_left: u32,
    pub color: ratatui::style::Color,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enemy_hp_matches_kind() {
        let grunt = Enemy::new(EnemyKind::Grunt, 0.0, 0.0);
        assert_eq!(grunt.hp, 1);
        let tank = Enemy::new(EnemyKind::Tank, 0.0, 0.0);
        assert_eq!(tank.hp, 3);
    }

    #[test]
    fn boss_phase_thresholds() {
        let mut boss = Boss::new(5, 80);
        assert_eq!(boss.phase(), 0);
        boss.hp = boss.max_hp / 2;
        assert_eq!(boss.phase(), 1);
        boss.hp = boss.max_hp / 5;
        assert_eq!(boss.phase(), 2);
    }

    #[test]
    fn player_bullet_direction() {
        let b = Bullet::player(10.0, 10.0, BulletKind::Normal);
        assert!(b.dy < 0.0);
        assert!(b.is_player_bullet());
    }

    #[test]
    fn enemy_bullet_direction() {
        let b = Bullet::enemy(10.0, 10.0);
        assert!(b.dy > 0.0);
        assert!(!b.is_player_bullet());
    }
}
