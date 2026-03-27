//! ABOUTME: Core game state, tick logic, and collision detection.
//! ABOUTME: Owns all entities and runs the simulation each frame.

use crate::difficulty;
use crate::entities::*;
use crate::input::Action;
use rand::Rng;

pub struct Game {
    pub player: Player,
    pub enemies: Vec<Enemy>,
    pub boss: Option<Boss>,
    pub player_bullets: Vec<Bullet>,
    pub enemy_bullets: Vec<Bullet>,
    pub powerups: Vec<PowerUp>,
    pub particles: Vec<Particle>,
    pub stars: Vec<(u16, u16)>,
    pub wave: u32,
    pub score: u32,
    pub field_width: u16,
    pub field_height: u16,
    pub formation_offset: f32,
    pub formation_direction: f32,
    pub formation_speed: f32,
    pub shoot_chance: f32,
    pub wave_clear_timer: u32,
    pub game_over: bool,
}

impl Game {
    pub fn new(width: u16, height: u16) -> Self {
        let mut player = Player::new(width);
        player.pos.y = height as f32 - player.height() - 1.0;

        let mut game = Self {
            player,
            enemies: Vec::new(),
            boss: None,
            player_bullets: Vec::new(),
            enemy_bullets: Vec::new(),
            powerups: Vec::new(),
            particles: Vec::new(),
            stars: Vec::new(),
            wave: 0,
            score: 0,
            field_width: width,
            field_height: height,
            formation_offset: 0.0,
            formation_direction: 1.0,
            formation_speed: 0.3,
            shoot_chance: 0.003,
            wave_clear_timer: 0,
            game_over: false,
        };
        game.generate_stars();
        game.next_wave();
        game
    }

    fn generate_stars(&mut self) {
        let mut rng = rand::rng();
        self.stars = (0..40)
            .map(|_| {
                (
                    rng.random_range(0..self.field_width),
                    rng.random_range(0..self.field_height),
                )
            })
            .collect();
    }

    pub fn next_wave(&mut self) {
        self.wave += 1;

        if difficulty::is_boss_wave(self.wave) {
            self.boss = Some(Boss::new(self.wave, self.field_width));
            self.enemies.clear();
        } else {
            self.enemies = difficulty::spawn_wave(self.wave, self.field_width);
            let config = difficulty::wave_config(self.wave);
            self.formation_speed = config.formation_speed;
            self.shoot_chance = config.shoot_chance;
            self.boss = None;
        }

        self.formation_offset = 0.0;
        self.formation_direction = 1.0;
        self.wave_clear_timer = 0;
    }

    pub fn handle_action(&mut self, action: Action) {
        match action {
            Action::MoveLeft => {
                self.player.vx = (self.player.vx - 0.8).max(-4.0);
            }
            Action::MoveRight => {
                self.player.vx = (self.player.vx + 0.8).min(4.0);
            }
            Action::Shoot => {
                if self.player.shoot_cooldown == 0 {
                    self.fire_player_bullets();
                    self.player.shoot_cooldown = self.player.fire_rate();
                }
            }
            _ => {}
        }
    }

    fn fire_player_bullets(&mut self) {
        let cx = self.player.pos.x + self.player.width() / 2.0;
        let y = self.player.pos.y - 1.0;

        match self.player.weapon {
            WeaponType::Normal => {
                self.player_bullets
                    .push(Bullet::player(cx, y, BulletKind::Normal));
            }
            WeaponType::Spread => {
                self.player_bullets
                    .push(Bullet::player(cx, y, BulletKind::Normal));
                let mut left = Bullet::player(cx - 1.0, y, BulletKind::Spread);
                left.dx = -0.3;
                self.player_bullets.push(left);
                let mut right = Bullet::player(cx + 1.0, y, BulletKind::Spread);
                right.dx = 0.3;
                self.player_bullets.push(right);
            }
            WeaponType::Rapid => {
                self.player_bullets
                    .push(Bullet::player(cx, y, BulletKind::Normal));
            }
            WeaponType::Laser => {
                self.player_bullets
                    .push(Bullet::player(cx, y, BulletKind::Laser));
            }
        }
    }

    pub fn tick(&mut self) {
        if self.game_over {
            return;
        }

        self.tick_player_timers();
        self.tick_bullets();
        self.tick_enemies();
        self.tick_boss();
        self.tick_powerups();
        self.tick_particles();
        self.tick_stars();
        self.check_collisions();
        self.check_wave_clear();
    }

    fn tick_player_timers(&mut self) {
        // Apply velocity and friction
        self.player.pos.x += self.player.vx;
        self.player.vx *= 0.75;
        if self.player.vx.abs() < 0.1 {
            self.player.vx = 0.0;
        }
        self.player.pos.x = self.player.pos.x.clamp(0.0, self.field_width as f32 - self.player.width());

        if self.player.shoot_cooldown > 0 {
            self.player.shoot_cooldown -= 1;
        }
        if self.player.invincible_ticks > 0 {
            self.player.invincible_ticks -= 1;
        }
        if self.player.weapon_ticks > 0 {
            self.player.weapon_ticks -= 1;
            if self.player.weapon_ticks == 0 {
                self.player.weapon = WeaponType::Normal;
            }
        }
        if self.player.shield_ticks > 0 {
            self.player.shield_ticks -= 1;
        }
        if self.player.score_boost_ticks > 0 {
            self.player.score_boost_ticks -= 1;
        }
    }

    fn tick_bullets(&mut self) {
        for b in &mut self.player_bullets {
            b.pos.x += b.dx;
            b.pos.y += b.dy;
        }
        for b in &mut self.enemy_bullets {
            b.pos.x += b.dx;
            b.pos.y += b.dy;
        }
        self.player_bullets
            .retain(|b| b.pos.y > 0.0 && b.pos.x > 0.0 && b.pos.x < self.field_width as f32);
        self.enemy_bullets
            .retain(|b| b.pos.y < self.field_height as f32);
    }

    fn tick_enemies(&mut self) {
        // Formation movement
        self.formation_offset += self.formation_speed * self.formation_direction;

        let mut should_reverse = false;
        for e in &self.enemies {
            let x = e.formation_pos.x + self.formation_offset;
            if x <= 0.0 || x + e.width() >= self.field_width as f32 {
                should_reverse = true;
                break;
            }
        }

        if should_reverse {
            self.formation_direction *= -1.0;
            // Step enemies down a row
            for e in &mut self.enemies {
                e.formation_pos.y += 1.0;
            }
        }

        let mut rng = rand::rng();
        for e in &mut self.enemies {
            e.tick += 1;

            // Base position from formation
            let base_x = e.formation_pos.x + self.formation_offset;
            let base_y = e.formation_pos.y;

            match e.kind {
                EnemyKind::Zigzag => {
                    let offset = (e.tick as f32 * 0.1).sin() * 3.0;
                    e.pos.x = base_x + offset;
                    e.pos.y = base_y;
                }
                EnemyKind::Diver => {
                    if !e.diving && e.tick > 60 && rng.random_ratio(1, 300) {
                        e.diving = true;
                    }
                    if e.diving {
                        e.pos.y += 0.5;
                        e.pos.x = base_x;
                    } else {
                        e.pos.x = base_x;
                        e.pos.y = base_y;
                    }
                }
                _ => {
                    e.pos.x = base_x;
                    e.pos.y = base_y;
                }
            }

            // Enemy shooting
            if rng.random_ratio(
                (self.shoot_chance * 1000.0) as u32,
                1000,
            ) {
                let bx = e.pos.x + e.width() / 2.0;
                let by = e.pos.y + e.height();
                self.enemy_bullets.push(Bullet::enemy(bx, by));
            }
        }

        // Remove divers that went off screen
        self.enemies
            .retain(|e| e.pos.y < self.field_height as f32);
    }

    fn tick_boss(&mut self) {
        let Some(boss) = &mut self.boss else {
            return;
        };

        boss.attack_timer += 1;

        // Movement
        boss.pos.x += boss.speed * boss.direction;
        if boss.pos.x <= 1.0 || boss.pos.x + boss.width() >= self.field_width as f32 - 1.0 {
            boss.direction *= -1.0;
        }

        // Attacks based on phase
        let phase = boss.phase();
        let attack_interval = match phase {
            0 => 45,
            1 => 30,
            _ => 18,
        };

        if boss.attack_timer >= attack_interval {
            boss.attack_timer = 0;
            let cx = boss.pos.x + boss.width() / 2.0;
            let by = boss.pos.y + boss.height();

            match phase {
                0 => {
                    // Single aimed shot
                    let dx = (self.player.pos.x + self.player.width() / 2.0 - cx) * 0.02;
                    self.enemy_bullets.push(Bullet {
                        pos: Pos::new(cx, by),
                        dx,
                        dy: 0.6,
                        kind: BulletKind::BossAimed,
                    });
                }
                1 => {
                    // Spread of 3
                    for angle in [-0.4, 0.0, 0.4] {
                        self.enemy_bullets.push(Bullet {
                            pos: Pos::new(cx, by),
                            dx: angle,
                            dy: 0.5,
                            kind: BulletKind::BossSpread,
                        });
                    }
                }
                _ => {
                    // Spread of 5 + summon grunts occasionally
                    for angle in [-0.6, -0.3, 0.0, 0.3, 0.6] {
                        self.enemy_bullets.push(Bullet {
                            pos: Pos::new(cx, by),
                            dx: angle,
                            dy: 0.5,
                            kind: BulletKind::BossSpread,
                        });
                    }
                    let mut rng = rand::rng();
                    if rng.random_ratio(1, 3) {
                        let ex = rng.random_range(5.0..(self.field_width as f32 - 10.0));
                        self.enemies.push(Enemy::new(EnemyKind::Grunt, ex, by + 1.0));
                    }
                }
            }
        }
    }

    fn tick_powerups(&mut self) {
        for p in &mut self.powerups {
            p.pos.y += 0.3;
            p.tick += 1;
        }
        self.powerups
            .retain(|p| p.pos.y < self.field_height as f32);
    }

    fn tick_particles(&mut self) {
        for p in &mut self.particles {
            p.ticks_left = p.ticks_left.saturating_sub(1);
        }
        self.particles.retain(|p| p.ticks_left > 0);
    }

    fn tick_stars(&mut self) {
        for star in &mut self.stars {
            star.1 = (star.1 + 1) % self.field_height;
        }
    }

    fn check_collisions(&mut self) {
        let mut rng = rand::rng();
        let config = difficulty::wave_config(self.wave);

        // Player bullets vs enemies
        let mut dead_enemies: Vec<usize> = Vec::new();
        self.player_bullets.retain(|b| {
            for (i, e) in self.enemies.iter_mut().enumerate() {
                if collides(
                    b.pos.x,
                    b.pos.y,
                    b.width(),
                    1.0,
                    e.pos.x,
                    e.pos.y,
                    e.width(),
                    e.height(),
                ) {
                    e.hp = e.hp.saturating_sub(1);
                    if e.hp == 0 {
                        dead_enemies.push(i);
                    }
                    return false;
                }
            }
            true
        });

        // Process dead enemies (score, particles, powerup drops, spawner children)
        dead_enemies.sort_unstable();
        dead_enemies.dedup();
        let mut spawned = Vec::new();
        for &i in dead_enemies.iter().rev() {
            if i < self.enemies.len() {
                // Copy what we need before borrowing mutably
                let kind = self.enemies[i].kind;
                let ex = self.enemies[i].pos.x;
                let ey = self.enemies[i].pos.y;
                let ew = self.enemies[i].width();
                let color = kind.sprite().color;

                let score_mult = if self.player.score_boost_ticks > 0 { 2 } else { 1 };
                self.score += kind.score_value() * score_mult;
                self.spawn_explosion(ex + ew / 2.0, ey, color);

                // Spawner creates children
                if kind == EnemyKind::Spawner {
                    spawned.push(Enemy::new(EnemyKind::Grunt, ex - 3.0, ey));
                    spawned.push(Enemy::new(EnemyKind::Grunt, ex + 3.0, ey));
                }

                // Power-up drop
                if rng.random_ratio(
                    (config.powerup_drop_chance * 100.0) as u32,
                    100,
                ) {
                    let kinds = [
                        PowerUpKind::Shield,
                        PowerUpKind::SpreadShot,
                        PowerUpKind::RapidFire,
                        PowerUpKind::Laser,
                        PowerUpKind::ExtraLife,
                        PowerUpKind::ScoreBoost,
                    ];
                    let kind = kinds[rng.random_range(0..kinds.len())];
                    self.powerups.push(PowerUp {
                        pos: Pos::new(ex, ey),
                        kind,
                        tick: 0,
                    });
                }

                self.enemies.remove(i);
            }
        }
        self.enemies.extend(spawned);

        // Player bullets vs boss
        if let Some(boss) = &mut self.boss {
            self.player_bullets.retain(|b| {
                if collides(
                    b.pos.x,
                    b.pos.y,
                    b.width(),
                    1.0,
                    boss.pos.x,
                    boss.pos.y,
                    boss.width(),
                    boss.height(),
                ) {
                    boss.hp = boss.hp.saturating_sub(1);
                    return false;
                }
                true
            });
        }

        // Check boss death separately to avoid double borrow
        let boss_dead = self.boss.as_ref().is_some_and(|b| b.hp == 0);
        if boss_dead {
            let boss = self.boss.as_ref().unwrap();
            let bx = boss.pos.x + boss.width() / 2.0;
            let by = boss.pos.y + boss.height() / 2.0;
            let score_mult = if self.player.score_boost_ticks > 0 { 2 } else { 1 };
            self.score += 1000 * score_mult;
            self.spawn_explosion(bx, by, ratatui::style::Color::Red);
            self.boss = None;
        }

        // Enemy bullets vs player
        if self.player.invincible_ticks == 0 {
            let hit = self.enemy_bullets.iter().any(|b| {
                collides(
                    b.pos.x,
                    b.pos.y,
                    1.0,
                    1.0,
                    self.player.pos.x,
                    self.player.pos.y,
                    self.player.width(),
                    self.player.height(),
                )
            });
            if hit {
                self.enemy_bullets.retain(|b| {
                    !collides(
                        b.pos.x,
                        b.pos.y,
                        1.0,
                        1.0,
                        self.player.pos.x,
                        self.player.pos.y,
                        self.player.width(),
                        self.player.height(),
                    )
                });
                self.player_hit();
            }
        }

        // Powerups vs player — collect first, then apply to avoid borrow conflict
        let mut collected_powerups = Vec::new();
        let px = self.player.pos.x;
        let py = self.player.pos.y;
        let pw = self.player.width();
        let ph = self.player.height();
        self.powerups.retain(|p| {
            if collides(p.pos.x, p.pos.y, 2.0, 1.0, px, py, pw, ph) {
                collected_powerups.push(p.kind);
                false
            } else {
                true
            }
        });
        for kind in collected_powerups {
            self.apply_powerup_kind(kind);
        }
    }

    fn apply_powerup_kind(&mut self, kind: PowerUpKind) {
        match kind {
            PowerUpKind::Shield => self.player.shield_ticks = 300,
            PowerUpKind::SpreadShot => {
                self.player.weapon = WeaponType::Spread;
                self.player.weapon_ticks = 300;
            }
            PowerUpKind::RapidFire => {
                self.player.weapon = WeaponType::Rapid;
                self.player.weapon_ticks = 240;
            }
            PowerUpKind::Laser => {
                self.player.weapon = WeaponType::Laser;
                self.player.weapon_ticks = 180;
            }
            PowerUpKind::ExtraLife => {
                self.player.lives = (self.player.lives + 1).min(5);
            }
            PowerUpKind::ScoreBoost => self.player.score_boost_ticks = 360,
        }
    }

    fn player_hit(&mut self) {
        if self.player.shield_ticks > 0 {
            self.player.shield_ticks = 0;
            self.spawn_explosion(
                self.player.pos.x + self.player.width() / 2.0,
                self.player.pos.y,
                ratatui::style::Color::Cyan,
            );
            return;
        }
        self.player.lives = self.player.lives.saturating_sub(1);
        self.player.invincible_ticks = 60;
        if self.player.lives == 0 {
            self.game_over = true;
        }
    }

    fn spawn_explosion(&mut self, x: f32, y: f32, color: ratatui::style::Color) {
        let chars = ['*', '✦', '◦', '·', '+', '×'];
        let mut rng = rand::rng();
        for &ch in &chars {
            self.particles.push(Particle {
                pos: Pos::new(
                    x + rng.random_range(-2.0..2.0),
                    y + rng.random_range(-1.0..1.0),
                ),
                char: ch,
                ticks_left: rng.random_range(5..15),
                color,
            });
        }
    }

    fn check_wave_clear(&mut self) {
        let cleared = self.enemies.is_empty() && self.boss.is_none();
        if cleared {
            self.wave_clear_timer += 1;
            if self.wave_clear_timer > 30 {
                self.next_wave();
            }
        }
    }
}

fn collides(ax: f32, ay: f32, aw: f32, ah: f32, bx: f32, by: f32, bw: f32, bh: f32) -> bool {
    ax < bx + bw && ax + aw > bx && ay < by + bh && ay + ah > by
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collision_detection_works() {
        assert!(collides(0.0, 0.0, 2.0, 2.0, 1.0, 1.0, 2.0, 2.0));
        assert!(!collides(0.0, 0.0, 1.0, 1.0, 5.0, 5.0, 1.0, 1.0));
    }

    #[test]
    fn new_game_has_enemies() {
        let game = Game::new(80, 24);
        assert!(!game.enemies.is_empty());
        assert_eq!(game.wave, 1);
    }

    #[test]
    fn player_starts_at_bottom() {
        let game = Game::new(80, 24);
        assert!(game.player.pos.y > 15.0);
    }

    #[test]
    fn shooting_creates_bullet() {
        let mut game = Game::new(80, 24);
        game.handle_action(Action::Shoot);
        assert!(!game.player_bullets.is_empty());
    }

    #[test]
    fn bullet_moves_up() {
        let mut game = Game::new(80, 24);
        game.handle_action(Action::Shoot);
        let y_before = game.player_bullets[0].pos.y;
        game.tick();
        assert!(game.player_bullets[0].pos.y < y_before);
    }

    #[test]
    fn player_hit_loses_life() {
        let mut game = Game::new(80, 24);
        let lives_before = game.player.lives;
        game.player_hit();
        assert_eq!(game.player.lives, lives_before - 1);
    }

    #[test]
    fn shield_absorbs_hit() {
        let mut game = Game::new(80, 24);
        game.player.shield_ticks = 100;
        let lives_before = game.player.lives;
        game.player_hit();
        assert_eq!(game.player.lives, lives_before);
        assert_eq!(game.player.shield_ticks, 0);
    }
}
