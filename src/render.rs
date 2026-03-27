//! ABOUTME: All rendering logic for the game — draws entities, HUD, menus, and effects.
//! ABOUTME: Translates game state into terminal output via ratatui Buffer writes.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::Widget;

use crate::entities::*;
use crate::game::Game;
use crate::scores::HighScores;
use crate::sprites;

// ── Game renderer ──────────────────────────────────────────────

pub struct GameWidget<'a> {
    pub game: &'a Game,
}

impl Widget for GameWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        draw_stars(self.game, area, buf);
        draw_enemies(self.game, area, buf);
        draw_boss(self.game, area, buf);
        draw_powerups(self.game, area, buf);
        draw_bullets(self.game, area, buf);
        draw_player(self.game, area, buf);
        draw_particles(self.game, area, buf);
        draw_hud(self.game, area, buf);
    }
}

fn draw_sprite(sprite: &sprites::SpriteInfo, x: u16, y: u16, area: Rect, buf: &mut Buffer) {
    let style = Style::default().fg(sprite.color);
    for (row, line) in sprite.lines.iter().enumerate() {
        let py = y + row as u16;
        if py >= area.y && py < area.y + area.height {
            buf.set_string(x.max(area.x), py, line, style);
        }
    }
}

fn draw_stars(game: &Game, area: Rect, buf: &mut Buffer) {
    let dim = Style::default().fg(Color::DarkGray);
    for &(sx, sy) in &game.stars {
        let px = area.x + sx;
        let py = area.y + sy;
        if px < area.x + area.width && py < area.y + area.height {
            buf.set_string(px, py, "·", dim);
        }
    }
}

fn draw_enemies(game: &Game, area: Rect, buf: &mut Buffer) {
    for e in &game.enemies {
        let sprite = e.kind.sprite();
        draw_sprite(sprite, area.x + e.pos.col(), area.y + e.pos.row(), area, buf);
    }
}

fn draw_boss(game: &Game, area: Rect, buf: &mut Buffer) {
    if let Some(boss) = &game.boss {
        let sprite = boss.sprite();
        draw_sprite(sprite, area.x + boss.pos.col(), area.y + boss.pos.row(), area, buf);

        // Boss HP bar
        let bar_y = area.y;
        let bar_width = 30u16.min(area.width - 10);
        let bar_x = area.x + (area.width - bar_width - 8) / 2;
        let pct = boss.hp as f32 / boss.max_hp as f32;
        let filled = (bar_width as f32 * pct) as u16;

        let label = format!("BOSS ");
        buf.set_string(bar_x, bar_y, &label, Style::default().fg(Color::Red).add_modifier(Modifier::BOLD));

        let bar_start = bar_x + label.len() as u16;
        buf.set_string(bar_start, bar_y, "[", Style::default().fg(Color::White));
        for i in 0..bar_width {
            let ch = if i < filled { "█" } else { "░" };
            let color = if pct > 0.5 {
                Color::Green
            } else if pct > 0.25 {
                Color::Yellow
            } else {
                Color::Red
            };
            buf.set_string(bar_start + 1 + i, bar_y, ch, Style::default().fg(color));
        }
        buf.set_string(bar_start + 1 + bar_width, bar_y, "]", Style::default().fg(Color::White));
    }
}

fn draw_powerups(game: &Game, area: Rect, buf: &mut Buffer) {
    for p in &game.powerups {
        // Blink effect
        if p.tick % 6 < 3 {
            let (ch, color) = match p.kind {
                PowerUpKind::Shield => (sprites::POWERUP_SHIELD, Color::Cyan),
                PowerUpKind::SpreadShot => (sprites::POWERUP_SPREAD, Color::Yellow),
                PowerUpKind::RapidFire => (sprites::POWERUP_RAPID, Color::Yellow),
                PowerUpKind::Laser => (sprites::POWERUP_LASER, Color::Magenta),
                PowerUpKind::ExtraLife => (sprites::POWERUP_LIFE, Color::Red),
                PowerUpKind::ScoreBoost => (sprites::POWERUP_SCORE, Color::Green),
            };
            let px = area.x + p.pos.col();
            let py = area.y + p.pos.row();
            if py < area.y + area.height && px < area.x + area.width {
                buf.set_string(px, py, ch, Style::default().fg(color).add_modifier(Modifier::BOLD));
            }
        }
    }
}

fn draw_bullets(game: &Game, area: Rect, buf: &mut Buffer) {
    for b in &game.player_bullets {
        let (ch, color) = match b.kind {
            BulletKind::Laser => (sprites::LASER_UP, Color::Magenta),
            _ => (sprites::BULLET_UP, Color::Green),
        };
        let px = area.x + b.pos.col();
        let py = area.y + b.pos.row();
        if py >= area.y && py < area.y + area.height && px < area.x + area.width {
            buf.set_string(px, py, ch, Style::default().fg(color));
        }
    }
    for b in &game.enemy_bullets {
        let px = area.x + b.pos.col();
        let py = area.y + b.pos.row();
        if py >= area.y && py < area.y + area.height && px < area.x + area.width {
            buf.set_string(px, py, sprites::BULLET_DOWN, Style::default().fg(Color::Red));
        }
    }
}

fn draw_player(game: &Game, area: Rect, buf: &mut Buffer) {
    // Blink when invincible
    if game.player.invincible_ticks > 0 && game.player.invincible_ticks % 4 < 2 {
        return;
    }
    let mut sprite_info = sprites::PLAYER;
    if game.player.shield_ticks > 0 {
        sprite_info = sprites::SpriteInfo {
            lines: sprite_info.lines,
            color: Color::Cyan,
        };
    }
    draw_sprite(
        &sprite_info,
        area.x + game.player.pos.col(),
        area.y + game.player.pos.row(),
        area,
        buf,
    );
}

fn draw_particles(game: &Game, area: Rect, buf: &mut Buffer) {
    for p in &game.particles {
        let px = area.x + p.pos.col();
        let py = area.y + p.pos.row();
        if py >= area.y && py < area.y + area.height && px < area.x + area.width {
            buf.set_string(px, py, &p.char.to_string(), Style::default().fg(p.color));
        }
    }
}

fn draw_hud(game: &Game, area: Rect, buf: &mut Buffer) {
    let hud_y = area.y + area.height - 1;
    let bold = Style::default()
        .fg(Color::White)
        .add_modifier(Modifier::BOLD);

    // Wave and score
    let wave_text = format!(" Wave: {}  │  Score: {:>8}", game.wave, game.score);
    buf.set_string(area.x, hud_y, &wave_text, bold);

    // Lives
    let lives_x = area.x + wave_text.len() as u16 + 2;
    buf.set_string(lives_x, hud_y, "│  ", bold);
    let hearts: String = "♥".repeat(game.player.lives as usize);
    buf.set_string(
        lives_x + 3,
        hud_y,
        &hearts,
        Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
    );

    // Active powerup
    let powerup_text = if game.player.weapon_ticks > 0 {
        let secs = game.player.weapon_ticks / 30;
        let name = match game.player.weapon {
            WeaponType::Spread => "SPREAD",
            WeaponType::Rapid => "RAPID",
            WeaponType::Laser => "LASER",
            WeaponType::Normal => "",
        };
        if !name.is_empty() {
            format!("  [{}: {}s]", name, secs)
        } else {
            String::new()
        }
    } else {
        String::new()
    };

    if !powerup_text.is_empty() {
        let px = area.x + area.width - powerup_text.len() as u16 - 1;
        buf.set_string(
            px,
            hud_y,
            &powerup_text,
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        );
    }
}

// ── Menu renderer ──────────────────────────────────────────────

pub struct MenuWidget<'a> {
    pub high_scores: &'a HighScores,
    pub selected: usize,
}

impl Widget for MenuWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let title = [
            r"  _____ _   ___     ___    ____  _____ ____  ____  ",
            r" |_   _| \ | \ \   / / \  |  _ \| ____|  _ \/ ___| ",
            r"   | | |  \| |\ \ / / _ \ | | | |  _| | |_) \___ \ ",
            r"   | | | |\  | \ V / ___ \| |_| | |___|  _ < ___) |",
            r"   |_| |_| \_|  \_/_/   \_\____/|_____|_| \_\____/ ",
        ];

        let title_style = Style::default()
            .fg(Color::Green)
            .add_modifier(Modifier::BOLD);
        let cy = area.height / 4;
        for (i, line) in title.iter().enumerate() {
            let x = area.x + area.width.saturating_sub(line.len() as u16) / 2;
            buf.set_string(x, area.y + cy + i as u16, line, title_style);
        }

        // Menu options
        let options = ["New Game", "Quit"];
        let menu_y = cy + title.len() as u16 + 3;
        for (i, option) in options.iter().enumerate() {
            let style = if i == self.selected {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD | Modifier::REVERSED)
            } else {
                Style::default().fg(Color::White)
            };
            let text = format!("  {}  ", option);
            let x = area.x + (area.width - text.len() as u16) / 2;
            buf.set_string(x, area.y + menu_y + i as u16 * 2, &text, style);
        }

        // High scores
        if !self.high_scores.entries.is_empty() {
            let hs_y = menu_y + options.len() as u16 * 2 + 2;
            let header = "── High Scores ──";
            let hx = area.x + (area.width - header.len() as u16) / 2;
            buf.set_string(
                hx,
                area.y + hs_y,
                header,
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            );

            for (i, entry) in self.high_scores.entries.iter().take(5).enumerate() {
                let line = format!(
                    "{}. {:>3}  {:>8}  Wave {}",
                    i + 1,
                    entry.name,
                    entry.score,
                    entry.wave
                );
                let x = area.x + (area.width - line.len() as u16) / 2;
                buf.set_string(
                    x,
                    area.y + hs_y + 1 + i as u16,
                    &line,
                    Style::default().fg(Color::Gray),
                );
            }
        }

        // Controls hint
        let hint = "Arrow Keys: Move  Space: Shoot  P: Pause  Q: Quit";
        let hx = area.x + (area.width.saturating_sub(hint.len() as u16)) / 2;
        buf.set_string(
            hx,
            area.y + area.height - 2,
            hint,
            Style::default().fg(Color::DarkGray),
        );
    }
}

// ── Game Over renderer ─────────────────────────────────────────

pub struct GameOverWidget {
    pub score: u32,
    pub wave: u32,
    pub is_high_score: bool,
    pub initials: String,
    pub cursor_pos: usize,
}

impl Widget for GameOverWidget {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let cy = area.height / 3;

        let title = "GAME OVER";
        let tx = area.x + (area.width - title.len() as u16) / 2;
        buf.set_string(
            tx,
            area.y + cy,
            title,
            Style::default()
                .fg(Color::Red)
                .add_modifier(Modifier::BOLD),
        );

        let score_text = format!("Score: {}  Wave: {}", self.score, self.wave);
        let sx = area.x + (area.width - score_text.len() as u16) / 2;
        buf.set_string(
            sx,
            area.y + cy + 2,
            &score_text,
            Style::default().fg(Color::White),
        );

        if self.is_high_score {
            let hs_text = "NEW HIGH SCORE! Enter your initials:";
            let hx = area.x + (area.width - hs_text.len() as u16) / 2;
            buf.set_string(
                hx,
                area.y + cy + 4,
                hs_text,
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            );

            let display: String = self
                .initials
                .chars()
                .chain(std::iter::repeat('_'))
                .take(3)
                .collect();
            let ix = area.x + (area.width - 3) / 2;
            buf.set_string(
                ix,
                area.y + cy + 6,
                &display,
                Style::default()
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            );
        } else {
            let hint = "Press Enter to continue";
            let hx = area.x + (area.width - hint.len() as u16) / 2;
            buf.set_string(
                hx,
                area.y + cy + 4,
                hint,
                Style::default().fg(Color::DarkGray),
            );
        }
    }
}

// ── Pause overlay ──────────────────────────────────────────────

pub struct PauseOverlay;

impl Widget for PauseOverlay {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let text = "║  PAUSED  ║";
        let x = area.x + (area.width - text.len() as u16) / 2;
        let y = area.y + area.height / 2;

        let style = Style::default()
            .fg(Color::White)
            .bg(Color::DarkGray)
            .add_modifier(Modifier::BOLD);

        let top = "╔══════════╗";
        let bot = "╚══════════╝";
        buf.set_string(x, y - 1, top, style);
        buf.set_string(x, y, text, style);
        buf.set_string(x, y + 1, bot, style);
    }
}
