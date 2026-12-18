//! Orbulle : bubble shooter en mode infini, aux couleurs Catppuccin.

mod draw;
mod grid;
mod records;
mod sfx;

use draw::*;
use grid::*;
use macroquad::prelude::*;
use macroquad::rand::{gen_range, srand};
use records::Record;
use sfx::{Fx, Sfx};

const SPEED: f32 = 1350.0;
const MAX_AIM: f32 = 1.38;
const FONT: &[u8] = include_bytes!("../assets/DejaVuSans-Bold.ttf");

fn window_conf() -> Conf {
    Conf {
        window_title: "Orbulle".to_owned(),
        window_width: 600,
        window_height: 960,
        high_dpi: true,
        sample_count: 4,
        platform: macroquad::miniquad::conf::Platform {
            linux_backend: macroquad::miniquad::conf::LinuxBackend::WaylandWithX11Fallback,
            linux_wm_class: "orbulle",
            ..Default::default()
        },
        ..Default::default()
    }
}

#[derive(PartialEq, Clone, Copy)]
enum State {
    Title,
    Playing,
    Paused,
    Over,
}

struct Shot {
    pos: Vec2,
    vel: Vec2,
    color: u8,
}

struct Falling {
    pos: Vec2,
    vel: Vec2,
    color: u8,
    life: f32,
}

struct Pop {
    pos: Vec2,
    color: u8,
    t: f32,
}

struct Particle {
    pos: Vec2,
    vel: Vec2,
    color: Color,
    life: f32,
    max: f32,
    size: f32,
}

struct Popup {
    pos: Vec2,
    text: String,
    t: f32,
    color: Color,
    size: f32,
}

struct Game {
    grid: Grid,
    state: State,
    shot: Option<Shot>,
    current: u8,
    next: u8,
    aim: f32,
    score: u64,
    records: Vec<Record>,
    /// Nom en cours de saisie quand la partie entre dans le tableau des records.
    entry: Option<String>,
    /// Ligne du tableau à mettre en valeur (le record qui vient d'être enregistré).
    highlight: Option<usize>,
    combo: u32,
    misses: u32,
    level: u32,
    falling: Vec<Falling>,
    pops: Vec<Pop>,
    particles: Vec<Particle>,
    popups: Vec<Popup>,
    shake: f32,
    ceil_anim: f32,
    load_anim: f32,
    over_t: f32,
    last_mouse: Vec2,
    symbols: bool,
}

impl Game {
    fn new(records: Vec<Record>) -> Self {
        let mut g = Game {
            grid: Grid::new(),
            state: State::Title,
            shot: None,
            current: 0,
            next: 0,
            aim: 0.0,
            score: 0,
            records,
            entry: None,
            highlight: None,
            combo: 0,
            misses: 0,
            level: 1,
            falling: Vec::new(),
            pops: Vec::new(),
            particles: Vec::new(),
            popups: Vec::new(),
            shake: 0.0,
            ceil_anim: 0.0,
            load_anim: 1.0,
            over_t: 0.0,
            last_mouse: Vec2::ZERO,
            symbols: true,
        };
        g.grid.fill_rows(6, g.ncolors());
        g.current = g.pick();
        g.next = g.pick();
        g
    }

    fn best(&self) -> u64 {
        self.records.first().map_or(0, |r| r.score)
    }

    fn ncolors(&self) -> u8 {
        (4 + (self.level as u8 - 1) / 2).min(6)
    }

    /// Tirs ratés avant que le plafond descende d'une ligne.
    fn threshold(&self) -> u32 {
        7u32.saturating_sub(self.level / 2).max(3)
    }

    fn pick(&self) -> u8 {
        let present = self.grid.colors_present();
        if present.is_empty() {
            gen_range(0, self.ncolors())
        } else {
            present[gen_range(0, present.len())]
        }
    }

    fn dir(&self) -> Vec2 {
        vec2(self.aim.sin(), -self.aim.cos())
    }

    fn burst(&mut self, p: Vec2, c: Color, n: usize, power: f32) {
        for _ in 0..n {
            let a = gen_range(0.0, std::f32::consts::TAU);
            let s = gen_range(0.3, 1.0) * power;
            let max = gen_range(0.35, 0.8);
            self.particles.push(Particle {
                pos: p,
                vel: vec2(a.cos(), a.sin()) * s,
                color: c,
                life: max,
                max,
                size: gen_range(1.5, 4.0),
            });
        }
    }

    fn popup(&mut self, pos: Vec2, text: String, color: Color, size: f32) {
        self.popups.push(Popup { pos, text, t: 0.0, color, size });
    }

    fn shoot(&mut self, sfx: &Sfx) {
        if self.shot.is_some() || self.load_anim < 1.0 {
            return;
        }
        let d = self.dir();
        self.shot = Some(Shot { pos: SHOOTER + d * 6.0, vel: d * SPEED, color: self.current });
        self.current = self.next;
        self.next = self.pick();
        self.load_anim = 0.0;
        sfx.play(Fx::Shoot);
    }

    fn swap(&mut self) {
        if self.shot.is_none() {
            std::mem::swap(&mut self.current, &mut self.next);
            self.load_anim = 0.4;
        }
    }

    fn land(&mut self, pos: Vec2, color: u8, sfx: &Sfx) {
        let Some((r, c)) = self.grid.snap(pos) else {
            self.game_over(sfx);
            return;
        };
        self.grid.cells[r][c] = Some(color);
        let here = self.grid.center(r, c);
        let group = self.grid.group(r, c);

        if group.len() >= 3 {
            for &(gr, gc) in &group {
                let p = self.grid.center(gr, gc);
                self.grid.cells[gr][gc] = None;
                self.pops.push(Pop { pos: p, color, t: 0.0 });
                self.burst(p, BUBBLES[color as usize], 10, 260.0);
            }
            let floating = self.grid.floating();
            for &(fr, fc) in &floating {
                let p = self.grid.center(fr, fc);
                let col = self.grid.cells[fr][fc].unwrap_or(0);
                self.grid.cells[fr][fc] = None;
                self.falling.push(Falling { pos: p, vel: vec2(gen_range(-90.0, 90.0), gen_range(-220.0, -40.0)), color: col, life: 0.0 });
            }
            self.combo += 1;
            let mult = self.combo as u64;
            let gained = (group.len() as u64 * 10 + (floating.len() as u64).pow(2) * 10 + floating.len() as u64 * 20) * mult;
            self.score += gained;
            self.popup(here, format!("+{gained}"), TEXT, 26.0);
            if self.combo >= 2 {
                self.popup(here + vec2(0.0, -34.0), format!("Combo ×{}", self.combo), ROSE, 22.0);
            }
            sfx.play(Fx::Pop(self.combo as usize - 1));
            if !floating.is_empty() {
                sfx.play(Fx::Drop);
                self.shake += (floating.len() as f32 * 1.2).min(10.0);
            }
            if self.grid.is_empty() {
                let bonus = 1000 * self.level as u64;
                self.score += bonus;
                self.popup(vec2(W / 2.0, 420.0), format!("Tout nettoyé ! +{bonus}"), BUBBLES[4], 30.0);
                self.grid.fill_rows(5, self.ncolors());
                self.ceil_anim = ROW_H * 5.0;
                sfx.play(Fx::Level);
            }
        } else {
            self.combo = 0;
            self.misses += 1;
            self.burst(here, alpha(BUBBLES[color as usize], 0.6), 4, 90.0);
            sfx.play(Fx::Stick);
        }

        let level = 1 + (self.score / 2500) as u32;
        if level > self.level {
            self.level = level;
            self.popup(vec2(W / 2.0, 470.0), format!("Niveau {level}"), LAVENDER, 34.0);
            sfx.play(Fx::Level);
        }

        if self.misses >= self.threshold() {
            self.misses = 0;
            self.grid.push_row(self.ncolors());
            self.ceil_anim = ROW_H;
            self.shake += 5.0;
            sfx.play(Fx::Row);
        }

        // Les couleurs disparues de la grille ne doivent plus sortir du canon.
        let present = self.grid.colors_present();
        if !present.is_empty() {
            if !present.contains(&self.current) {
                self.current = self.pick();
            }
            if !present.contains(&self.next) {
                self.next = self.pick();
            }
        }

        if self.grid.lowest_row().is_some_and(|r| r >= Grid::death_row()) {
            self.game_over(sfx);
        }
    }

    fn game_over(&mut self, sfx: &Sfx) {
        self.state = State::Over;
        self.over_t = 0.0;
        self.shot = None;
        for (r, c) in self.grid.occupied() {
            let p = self.grid.center(r, c);
            let col = self.grid.cells[r][c].unwrap_or(0);
            self.falling.push(Falling {
                pos: p,
                vel: vec2(gen_range(-140.0, 140.0), gen_range(-360.0, -60.0)),
                color: col,
                life: -(r as f32) * 0.05,
            });
        }
        self.grid = Grid::new();
        self.shake += 12.0;
        if records::qualifies(&self.records, self.score) {
            self.entry = Some(records::last_name());
        }
        sfx.play(Fx::Over);
    }

    fn update(&mut self, dt: f32, mouse: Vec2, sfx: &mut Sfx) {
        let click = is_mouse_button_pressed(MouseButton::Left);
        let action = click || is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter);

        // Pendant la saisie du nom, M et S sont des lettres, pas des raccourcis.
        if self.entry.is_none() {
            if is_key_pressed(KeyCode::M) {
                sfx.muted = !sfx.muted;
            }
            if is_key_pressed(KeyCode::S) {
                self.symbols = !self.symbols;
            }
        }

        match self.state {
            State::Title => {
                if action {
                    self.state = State::Playing;
                }
            }
            State::Paused => {
                if is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape) || action {
                    self.state = State::Playing;
                }
                return;
            }
            State::Over => {
                self.over_t += dt;
                let typed: Vec<char> = std::iter::from_fn(get_char_pressed).collect();
                if let Some(mut name) = self.entry.take() {
                    // Les touches tapées pendant la partie ne doivent pas atterrir dans le nom.
                    if self.over_t > 0.8 {
                        for c in typed {
                            if !c.is_control() && name.chars().count() < records::MAX_NAME {
                                name.push(c);
                            }
                        }
                        if is_key_pressed(KeyCode::Backspace) {
                            name.pop();
                        }
                        if is_key_pressed(KeyCode::Escape) {
                            self.over_t = 0.9;
                            return; // record non enregistré
                        }
                        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
                            let name = name.trim().replace('\t', " ");
                            let name = if name.is_empty() { "Anonyme".to_string() } else { name };
                            records::save_name(&name);
                            let rec = Record { score: self.score, name, level: self.level, date: records::today() };
                            self.highlight = Some(records::insert(&mut self.records, rec));
                            self.over_t = 0.9;
                            return;
                        }
                    }
                    self.entry = Some(name);
                } else if self.over_t > 1.2 && action {
                    let recs = std::mem::take(&mut self.records);
                    *self = Game::new(recs);
                    self.state = State::Playing;
                    return;
                }
            }
            State::Playing => {
                if is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape) {
                    self.state = State::Paused;
                    return;
                }
                // Visée : la souris si elle bouge, sinon les flèches (ou Q / D en AZERTY).
                if mouse.distance(self.last_mouse) > 0.5 {
                    let d = mouse - SHOOTER;
                    if d.y < -4.0 {
                        self.aim = d.x.atan2(-d.y).clamp(-MAX_AIM, MAX_AIM);
                    }
                }
                let turn = 1.9 * dt * if is_key_down(KeyCode::LeftShift) { 0.35 } else { 1.0 };
                if is_key_down(KeyCode::Left) || is_key_down(KeyCode::Q) {
                    self.aim = (self.aim - turn).max(-MAX_AIM);
                }
                if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
                    self.aim = (self.aim + turn).min(MAX_AIM);
                }
                if action || is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::Z) {
                    self.shoot(sfx);
                }
                if is_mouse_button_pressed(MouseButton::Right) || is_key_pressed(KeyCode::Tab) || is_key_pressed(KeyCode::Down) {
                    self.swap();
                }
                self.update_shot(dt, sfx);
            }
        }
        self.last_mouse = mouse;
        self.update_fx(dt);
    }

    fn update_shot(&mut self, dt: f32, sfx: &Sfx) {
        let Some(mut s) = self.shot.take() else { return };
        let mut remaining = s.vel.length() * dt;
        let dir = s.vel.normalize();
        let mut dir = dir;
        while remaining > 0.0 {
            let step = remaining.min(5.0);
            remaining -= step;
            s.pos += dir * step;
            if s.pos.x < LEFT + R {
                s.pos.x = 2.0 * (LEFT + R) - s.pos.x;
                dir.x = dir.x.abs();
            } else if s.pos.x > RIGHT - R {
                s.pos.x = 2.0 * (RIGHT - R) - s.pos.x;
                dir.x = -dir.x.abs();
            }
            if self.grid.collides(s.pos) {
                self.land(s.pos, s.color, sfx);
                return;
            }
        }
        s.vel = dir * SPEED;
        self.shot = Some(s);
    }

    fn update_fx(&mut self, dt: f32) {
        self.load_anim = (self.load_anim + dt * 5.0).min(1.0);
        self.ceil_anim *= (-dt * 9.0).exp();
        self.shake *= (-dt * 8.0).exp();
        for f in &mut self.falling {
            f.life += dt;
            if f.life > 0.0 {
                f.vel.y += 1500.0 * dt;
                f.pos += f.vel * dt;
            }
        }
        self.falling.retain(|f| f.pos.y < H + 80.0);
        for p in &mut self.pops {
            p.t += dt;
        }
        self.pops.retain(|p| p.t < 0.25);
        for p in &mut self.particles {
            p.life -= dt;
            p.vel *= (-dt * 3.0).exp();
            p.vel.y += 200.0 * dt;
            p.pos += p.vel * dt;
        }
        self.particles.retain(|p| p.life > 0.0);
        for p in &mut self.popups {
            p.t += dt;
        }
        self.popups.retain(|p| p.t < 1.2);
    }

    fn draw(&self, font: &Font, t: f32) {
        // Cadre du terrain
        round_rect(LEFT - 14.0, TOP - 14.0, RIGHT - LEFT + 28.0, H - TOP + 2.0, 22.0, alpha(SURFACE0, 0.9));
        round_rect(LEFT - 11.0, TOP - 11.0, RIGHT - LEFT + 22.0, H - TOP - 4.0, 19.0, alpha(MANTLE, 0.94));
        // Plafond
        round_rect(LEFT - 8.0, TOP - 9.0, RIGHT - LEFT + 16.0, 7.0, 3.5, alpha(LAVENDER, 0.55));

        // Ligne fatale, plus vive quand le danger approche
        let danger = self.grid.lowest_row().map_or(0.0, |r| {
            let d = Grid::death_row() as f32 - r as f32;
            ((4.0 - d) / 3.0).clamp(0.0, 1.0)
        });
        let pulse = 0.18 + danger * (0.45 + 0.35 * (t * 7.0).sin());
        let mut x = LEFT;
        while x < RIGHT {
            draw_line(x, DEATH_Y, (x + 12.0).min(RIGHT), DEATH_Y, 2.0, alpha(DANGER, pulse));
            x += 22.0;
        }

        // Bulles de la grille
        for (r, c) in self.grid.occupied() {
            let p = self.grid.center(r, c) - vec2(0.0, self.ceil_anim);
            // Une ligne qui arrive par le haut apparaît en fondu au lieu de déborder sur le score.
            let a = ((p.y - (TOP + R - ROW_H)) / ROW_H).clamp(0.0, 1.0);
            if a > 0.01 {
                bubble(p, R, self.grid.cells[r][c].unwrap_or(0), a, self.symbols);
            }
        }

        if let Some(s) = &self.shot {
            bubble(s.pos, R, s.color, 1.0, self.symbols);
        }
        for p in &self.pops {
            let k = p.t / 0.25;
            bubble(p.pos, R * (1.0 + k * 0.5), p.color, 1.0 - k, false);
            draw_poly_lines(p.pos.x, p.pos.y, 40, R * (1.0 + k * 1.3), 0.0, 3.0 * (1.0 - k), alpha(BUBBLES[p.color as usize], 1.0 - k));
        }
        for f in &self.falling {
            let a = (1.0 - (f.pos.y - DEATH_Y).max(0.0) / 160.0).clamp(0.0, 1.0);
            bubble(f.pos, R, f.color, a, self.symbols);
        }
        for p in &self.particles {
            let k = p.life / p.max;
            disc(p.pos, p.size * k + 0.5, alpha(p.color, k));
        }

        self.draw_launcher(font);
        self.draw_hud(font);

        for p in &self.popups {
            let k = p.t / 1.2;
            let a = if k < 0.7 { 1.0 } else { 1.0 - (k - 0.7) / 0.3 };
            text_centered(font, &p.text, p.pos.x, p.pos.y - k * 50.0, p.size, alpha(p.color, a));
        }

        match self.state {
            State::Title => self.draw_title(font, t),
            State::Paused => {
                self.overlay(0.6);
                text_centered(font, "Pause", W / 2.0, 430.0, 54.0, TEXT);
                text_centered(font, "P, Échap ou clic pour reprendre", W / 2.0, 480.0, 18.0, SUBTEXT);
            }
            State::Over if self.over_t > 0.8 => self.draw_over(font),
            _ => {}
        }
    }

    fn draw_launcher(&self, font: &Font) {
        let d = self.dir();
        disc(SHOOTER, R + 18.0, alpha(SURFACE0, 0.95));
        draw_poly_lines(SHOOTER.x, SHOOTER.y, 48, R + 18.0, 0.0, 2.0, alpha(LAVENDER, 0.35));
        let a = SHOOTER + d * (R + 22.0);
        let b = SHOOTER + d * (R + 44.0);
        draw_line(a.x, a.y, b.x, b.y, 6.0, LAVENDER);
        let n = vec2(-d.y, d.x);
        draw_triangle(b + d * 14.0, b + n * 9.0, b - n * 9.0, LAVENDER);
        if self.state != State::Over {
            let k = self.load_anim;
            let ease = 1.0 - (1.0 - k).powi(3);
            bubble(SHOOTER, R * ease, self.current, ease, self.symbols);
            let np = SHOOTER + vec2(-112.0, 18.0);
            disc(np, R * 0.85, alpha(SURFACE0, 0.9));
            bubble(np, R * 0.62, self.next, 1.0, self.symbols);
            text_centered(font, "suivante", np.x, np.y + 38.0, 13.0, OVERLAY0);
        }
        // Tirs restants avant la descente du plafond
        let th = self.threshold();
        let left = th - self.misses.min(th);
        let cx = SHOOTER.x + 112.0;
        for i in 0..th {
            let p = vec2(cx - (th as f32 - 1.0) * 8.0 + i as f32 * 16.0, SHOOTER.y + 18.0);
            if i < left {
                disc(p, 5.0, LAVENDER);
            } else {
                draw_poly_lines(p.x, p.y, 20, 5.0, 0.0, 1.5, alpha(OVERLAY0, 0.8));
            }
        }
        text_centered(font, "avant descente", cx, SHOOTER.y + 56.0, 13.0, OVERLAY0);
    }

    fn draw_hud(&self, font: &Font) {
        text(font, "SCORE", LEFT - 6.0, 40.0, 13.0, OVERLAY0);
        text(font, &self.score.to_string(), LEFT - 6.0, 76.0, 32.0, TEXT);
        text_right(font, "RECORD", RIGHT + 6.0, 40.0, 13.0, OVERLAY0);
        text_right(font, &self.best().max(self.score).to_string(), RIGHT + 6.0, 76.0, 32.0, BUBBLES[4]);
        text_centered(font, "Orbulle", W / 2.0, 56.0, 30.0, BUBBLES[1]);
        text_centered(font, &format!("niveau {}", self.level), W / 2.0, 82.0, 14.0, SUBTEXT);
    }

    fn overlay(&self, a: f32) {
        round_rect(LEFT - 11.0, TOP - 11.0, RIGHT - LEFT + 22.0, H - TOP - 4.0, 19.0, alpha(CRUST, a));
    }

    fn draw_title(&self, font: &Font, t: f32) {
        self.overlay(0.72);
        let y = 290.0 + (t * 1.6).sin() * 4.0;
        for (i, c) in [0u8, 1, 2, 3, 4, 5].iter().enumerate() {
            let x = W / 2.0 + (i as f32 - 2.5) * 52.0;
            bubble(vec2(x, y - 90.0 + (t * 2.0 + i as f32).sin() * 8.0), R * 0.9, *c, 1.0, self.symbols);
        }
        text_centered(font, "Orbulle", W / 2.0, y + 10.0, 72.0, BUBBLES[1]);
        text_centered(font, "mode infini", W / 2.0, y + 50.0, 20.0, SUBTEXT);
        let lines = [
            "Souris ou ← → (Q / D) : viser",
            "Clic, Espace ou ↑ : tirer",
            "Clic droit, Tab ou ↓ : échanger la bulle",
            "P : pause  ·  M : son  ·  S : smileys",
        ];
        for (i, l) in lines.iter().enumerate() {
            text_centered(font, l, W / 2.0, y + 110.0 + i as f32 * 28.0, 16.0, TEXT);
        }
        let a = 0.55 + 0.45 * (t * 3.0).sin();
        text_centered(font, "Clic ou Espace pour jouer", W / 2.0, y + 245.0, 22.0, alpha(LAVENDER, a));
        if !self.records.is_empty() {
            self.draw_records(font, 640.0, 5);
        }
    }

    /// Tableau des meilleurs scores, à partir de `top` (titre compris).
    fn draw_records(&self, font: &Font, top: f32, n: usize) {
        text_centered(font, "MEILLEURS SCORES", W / 2.0, top, 14.0, OVERLAY0);
        if self.records.is_empty() {
            text_centered(font, "Aucun record pour l'instant", W / 2.0, top + 36.0, 16.0, SUBTEXT);
            return;
        }
        for (i, r) in self.records.iter().take(n).enumerate() {
            let y = top + 36.0 + i as f32 * 29.0;
            let mine = self.highlight == Some(i);
            if mine {
                round_rect(LEFT + 16.0, y - 21.0, RIGHT - LEFT - 32.0, 28.0, 8.0, alpha(LAVENDER, 0.16));
            }
            let (main, dim) = if mine { (BUBBLES[4], BUBBLES[4]) } else if i == 0 { (TEXT, SUBTEXT) } else { (SUBTEXT, OVERLAY0) };
            text_right(font, &format!("{}.", i + 1), LEFT + 58.0, y, 16.0, dim);
            text(font, &r.name, LEFT + 72.0, y, 16.0, main);
            text_right(font, &format!("niv. {}", r.level), RIGHT - 128.0, y, 13.0, dim);
            text_right(font, &r.score.to_string(), RIGHT - 30.0, y, 17.0, main);
        }
    }

    fn draw_over(&self, font: &Font) {
        self.overlay(0.8);
        text_centered(font, "Partie terminée", W / 2.0, 222.0, 40.0, DANGER);
        text_centered(font, &self.score.to_string(), W / 2.0, 296.0, 60.0, TEXT);
        text_centered(font, &format!("niveau {}", self.level), W / 2.0, 326.0, 16.0, SUBTEXT);
        if let Some(name) = &self.entry {
            text_centered(font, "Nouveau record ! Ton nom :", W / 2.0, 384.0, 20.0, BUBBLES[4]);
            round_rect(LEFT + 60.0, 400.0, RIGHT - LEFT - 120.0, 48.0, 12.0, alpha(SURFACE0, 0.95));
            let w = text_width(font, name, 24.0);
            let x = W / 2.0 - w / 2.0;
            text(font, name, x, 433.0, 24.0, TEXT);
            if (self.over_t * 2.0).fract() < 0.6 {
                draw_rectangle(x + w + 3.0, 410.0, 2.5, 28.0, LAVENDER);
            }
            text_centered(font, "Entrée pour enregistrer  ·  Échap pour ignorer", W / 2.0, 476.0, 13.0, OVERLAY0);
            self.draw_records(font, 530.0, records::MAX_RECORDS);
        } else {
            self.draw_records(font, 386.0, records::MAX_RECORDS);
            if self.over_t > 1.2 {
                text_centered(font, "Clic ou Espace pour rejouer", W / 2.0, 760.0, 22.0, LAVENDER);
            }
        }
    }
}

/// Caméra qui garde tout le terrain visible, sans déformation, quelle que soit la fenêtre.
fn camera(shake: Vec2) -> (Camera2D, Rect) {
    let (sw, sh) = (screen_width().max(1.0), screen_height().max(1.0));
    let aspect = sw / sh;
    let (vw, vh) = if aspect > W / H { (H * aspect, H) } else { (W, W / aspect) };
    let view = Rect::new((W - vw) / 2.0, (H - vh) / 2.0, vw, vh);
    let cam = Camera2D {
        target: vec2(W / 2.0, H / 2.0) + shake,
        zoom: vec2(2.0 / vw, 2.0 / vh),
        ..Default::default()
    };
    (cam, view)
}

#[macroquad::main(window_conf)]
async fn main() {
    srand(macroquad::miniquad::date::now().to_bits());
    let font = load_ttf_font_from_bytes(FONT).expect("police intégrée");
    let mut sfx = Sfx::new().await;
    let mut game = Game::new(records::load());
    let stars: Vec<Star> = (0..160)
        .map(|_| Star {
            pos: vec2(gen_range(0.0, 3000.0), gen_range(0.0, 3000.0)),
            depth: gen_range(0.0, 1.0),
            phase: gen_range(0.0, 6.3),
        })
        .collect();

    loop {
        let dt = get_frame_time().min(1.0 / 30.0);
        let t = get_time() as f32;
        let shake = if game.shake > 0.05 { vec2(gen_range(-1.0, 1.0), gen_range(-1.0, 1.0)) * game.shake } else { Vec2::ZERO };
        let (cam, view) = camera(shake);
        let (mx, my) = mouse_position();
        let mouse = cam.screen_to_world(vec2(mx, my));

        game.update(dt, mouse, &mut sfx);

        clear_background(CRUST);
        set_camera(&cam);
        background(view, t, &stars);
        game.draw(&font, t);
        next_frame().await;
    }
}
