//! Palette Catppuccin Mocha et dessin des éléments (bulles, symboles, décor, texte).

use macroquad::prelude::*;

pub const fn hex(v: u32) -> Color {
    Color::new(
        ((v >> 16) & 0xff) as f32 / 255.0,
        ((v >> 8) & 0xff) as f32 / 255.0,
        (v & 0xff) as f32 / 255.0,
        1.0,
    )
}

pub const CRUST: Color = hex(0x11111b);
pub const MANTLE: Color = hex(0x181825);
pub const BASE: Color = hex(0x1e1e2e);
pub const SURFACE0: Color = hex(0x313244);
pub const OVERLAY0: Color = hex(0x6c7086);
pub const SUBTEXT: Color = hex(0xa6adc8);
pub const TEXT: Color = hex(0xcdd6f4);
pub const LAVENDER: Color = hex(0xb4befe);
pub const ROSE: Color = hex(0xf5c2e7);
pub const TEAL: Color = hex(0x94e2d5);
pub const DANGER: Color = hex(0xf38ba8);

/// Couleurs des bulles : bleu, mauve, rouge, vert, jaune, pêche.
pub const BUBBLES: [Color; 6] = [
    hex(0x89b4fa),
    hex(0xcba6f7),
    hex(0xf38ba8),
    hex(0xa6e3a1),
    hex(0xf9e2af),
    hex(0xfab387),
];

pub fn alpha(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, c.a * a)
}

pub fn mix(a: Color, b: Color, t: f32) -> Color {
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}

pub fn disc(p: Vec2, r: f32, c: Color) {
    draw_poly(p.x, p.y, 48, r, 0.0, c);
}

/// Bulle brillante : halo, contour sombre, dégradé interne, reflets et symbole.
pub fn bubble(p: Vec2, r: f32, idx: u8, a: f32, symbols: bool) {
    let c = BUBBLES[idx as usize % BUBBLES.len()];
    for i in 0..4 {
        let k = i as f32;
        disc(p, r * (1.38 - k * 0.09), alpha(c, a * 0.035 * (k + 1.0)));
    }
    disc(p, r, alpha(mix(c, CRUST, 0.45), a));
    disc(p, r * 0.93, alpha(c, a));
    disc(p + vec2(-0.12, -0.14) * r, r * 0.68, alpha(mix(c, WHITE, 0.22), a * 0.75));
    disc(p + vec2(-0.2, -0.24) * r, r * 0.42, alpha(mix(c, WHITE, 0.42), a * 0.6));
    disc(p + vec2(0.3, 0.38) * r, r * 0.3, alpha(WHITE, a * 0.08));
    if symbols {
        smiley(p + vec2(0.0, 0.05) * r, r * 0.8, idx, alpha(CRUST, a * 0.72));
    }
    disc(p + vec2(-0.36, -0.42) * r, r * 0.2, alpha(WHITE, a * 0.7));
    disc(p + vec2(-0.43, -0.47) * r, r * 0.09, alpha(WHITE, a * 0.95));
}

/// Un smiley différent par couleur, pour rester jouable sans distinguer les teintes.
pub fn smiley(p: Vec2, s: f32, idx: u8, c: Color) {
    use std::f32::consts::PI;
    let el = p + vec2(-0.38, -0.22) * s;
    let er = p + vec2(0.38, -0.22) * s;
    let eye = s * 0.14;
    let line = s * 0.15;
    match idx % 6 {
        // Content
        0 => {
            disc(el, eye, c);
            disc(er, eye, c);
            arc(p + vec2(0.0, -0.08) * s, s * 0.5, 0.18 * PI, 0.82 * PI, line, c);
        }
        // Clin d'œil
        1 => {
            disc(el, eye, c);
            draw_line(er.x - s * 0.16, er.y, er.x + s * 0.16, er.y, line, c);
            arc(p + vec2(0.05, -0.08) * s, s * 0.5, 0.15 * PI, 0.75 * PI, line, c);
        }
        // Amoureux : yeux en cœur
        2 => {
            heart(el, s * 0.2, c);
            heart(er, s * 0.2, c);
            arc(p + vec2(0.0, -0.05) * s, s * 0.45, 0.2 * PI, 0.8 * PI, line, c);
        }
        // Surpris
        3 => {
            draw_poly_lines(el.x, el.y, 20, eye * 1.4, 0.0, line * 0.8, c);
            draw_poly_lines(er.x, er.y, 20, eye * 1.4, 0.0, line * 0.8, c);
            draw_poly_lines(p.x, p.y + s * 0.38, 24, s * 0.17, 0.0, line, c);
        }
        // Mort de rire : yeux fermés, bouche grande ouverte
        4 => {
            arc(el + vec2(0.0, 0.08) * s, s * 0.15, 1.15 * PI, 1.85 * PI, line, c);
            arc(er + vec2(0.0, 0.08) * s, s * 0.15, 1.15 * PI, 1.85 * PI, line, c);
            half_disc(p + vec2(0.0, 0.12) * s, s * 0.46, c);
        }
        // Cool : lunettes de soleil
        _ => {
            draw_rectangle(p.x - s * 0.66, p.y - s * 0.34, s * 1.32, s * 0.09, c);
            draw_poly(el.x, el.y - s * 0.02, 24, s * 0.24, 0.0, c);
            draw_poly(er.x, er.y - s * 0.02, 24, s * 0.24, 0.0, c);
            arc(p + vec2(0.12, -0.02) * s, s * 0.42, 0.2 * PI, 0.62 * PI, line, c);
        }
    }
}

/// Arc de cercle épais (angles en radians, y vers le bas : 0 à PI = moitié inférieure).
fn arc(o: Vec2, r: f32, a0: f32, a1: f32, thick: f32, c: Color) {
    let n = 14;
    let pt = |i: usize| {
        let a = a0 + (a1 - a0) * i as f32 / n as f32;
        o + vec2(a.cos(), a.sin()) * r
    };
    for i in 0..n {
        let (p0, p1) = (pt(i), pt(i + 1));
        draw_line(p0.x, p0.y, p1.x, p1.y, thick, c);
    }
    // Bouts arrondis
    disc(pt(0), thick / 2.0, c);
    disc(pt(n), thick / 2.0, c);
}

fn half_disc(o: Vec2, r: f32, c: Color) {
    let n = 20;
    for i in 0..n {
        let a0 = std::f32::consts::PI * i as f32 / n as f32;
        let a1 = std::f32::consts::PI * (i + 1) as f32 / n as f32;
        draw_triangle(o, o + vec2(a0.cos(), a0.sin()) * r, o + vec2(a1.cos(), a1.sin()) * r, c);
    }
}

fn heart(p: Vec2, s: f32, c: Color) {
    disc(p + vec2(-0.45, -0.25) * s, s * 0.52, c);
    disc(p + vec2(0.45, -0.25) * s, s * 0.52, c);
    draw_triangle(p + vec2(-0.93, -0.05) * s, p + vec2(0.93, -0.05) * s, p + vec2(0.0, 0.95) * s, c);
}

pub fn round_rect(x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) {
    draw_rectangle(x + r, y, w - 2.0 * r, h, c);
    draw_rectangle(x, y + r, r, h - 2.0 * r, c);
    draw_rectangle(x + w - r, y + r, r, h - 2.0 * r, c);
    for (cx, cy) in [(x + r, y + r), (x + w - r, y + r), (x + r, y + h - r), (x + w - r, y + h - r)] {
        quarter(vec2(cx, cy), r, cx < x + w / 2.0, cy < y + h / 2.0, c);
    }
}

/// Quart de disque (pour des coins arrondis sans superposition de transparence).
fn quarter(o: Vec2, r: f32, left: bool, top: bool, c: Color) {
    let sx = if left { -1.0 } else { 1.0 };
    let sy = if top { -1.0 } else { 1.0 };
    let n = 10;
    for i in 0..n {
        let a0 = i as f32 / n as f32 * std::f32::consts::FRAC_PI_2;
        let a1 = (i + 1) as f32 / n as f32 * std::f32::consts::FRAC_PI_2;
        draw_triangle(
            o,
            o + vec2(a0.cos() * sx, a0.sin() * sy) * r,
            o + vec2(a1.cos() * sx, a1.sin() * sy) * r,
            c,
        );
    }
}

pub struct Star {
    pub pos: Vec2,
    pub depth: f32,
    pub phase: f32,
}

/// Fond : dégradé, nébuleuses qui dérivent lentement, étoiles scintillantes.
pub fn background(view: Rect, t: f32, stars: &[Star]) {
    let n = 48;
    for i in 0..n {
        let k = i as f32 / (n - 1) as f32;
        let c = mix(CRUST, BASE, k);
        draw_rectangle(view.x, view.y + view.h * i as f32 / n as f32, view.w, view.h / n as f32 + 1.0, c);
    }
    let blobs = [
        (BUBBLES[1], 0.18, 0.22, 330.0, 0.0),
        (BUBBLES[0], 0.85, 0.55, 380.0, 1.7),
        (ROSE, 0.25, 0.85, 300.0, 3.1),
        (TEAL, 0.75, 0.12, 260.0, 4.4),
    ];
    for (c, fx, fy, rad, ph) in blobs {
        let p = vec2(
            view.x + view.w * fx + (t * 0.07 + ph).sin() * 60.0,
            view.y + view.h * fy + (t * 0.05 + ph * 1.3).cos() * 50.0,
        );
        for i in 0..22 {
            disc(p, rad * (1.0 - i as f32 / 24.0), alpha(c, 0.011));
        }
    }
    for s in stars {
        let tw = 0.35 + 0.45 * (t * (0.8 + s.depth) + s.phase).sin().abs();
        let p = vec2(
            view.x + (s.pos.x).rem_euclid(view.w),
            view.y + (s.pos.y + t * 6.0 * s.depth).rem_euclid(view.h),
        );
        draw_poly(p.x, p.y, 8, 0.6 + s.depth * 1.1, 0.0, alpha(TEXT, tw * (0.3 + 0.5 * s.depth)));
    }
}

/// Texte net quelle que soit la taille de la fenêtre (rasterisé à l'échelle de l'écran).
pub fn text(font: &Font, s: &str, x: f32, y: f32, size: f32, c: Color) {
    let (fs, sc, asp) = camera_font_scale(size);
    draw_text_ex(s, x, y, TextParams { font: Some(font), font_size: fs, font_scale: sc, font_scale_aspect: asp, color: c, ..Default::default() });
}

pub fn text_width(font: &Font, s: &str, size: f32) -> f32 {
    let (fs, sc, _) = camera_font_scale(size);
    measure_text(s, Some(font), fs, sc).width
}

pub fn text_centered(font: &Font, s: &str, cx: f32, y: f32, size: f32, c: Color) {
    let w = text_width(font, s, size);
    text(font, s, cx - w / 2.0, y, size, c);
}

pub fn text_right(font: &Font, s: &str, rx: f32, y: f32, size: f32, c: Color) {
    let w = text_width(font, s, size);
    text(font, s, rx - w, y, size, c);
}
