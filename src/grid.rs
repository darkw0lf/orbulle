//! Grille hexagonale des bulles : géométrie, voisinage, groupes et bulles détachées.

use macroquad::prelude::*;
use macroquad::rand::gen_range;

/// Rayon d'une bulle (unités du monde).
pub const R: f32 = 24.0;
/// Nombre de bulles sur une ligne « pleine » (les lignes décalées en ont une de moins).
pub const COLS: usize = 10;
/// Nombre de lignes gérées (au-delà de la ligne fatale, pour la marge).
pub const ROWS: usize = 19;
/// Hauteur entre deux lignes d'un empilement hexagonal.
pub const ROW_H: f32 = R * 1.732_050_8;

/// Dimensions du monde (l'écran est adapté autour, sans déformation).
pub const W: f32 = 540.0;
pub const H: f32 = 968.0;
pub const LEFT: f32 = (W - COLS as f32 * 2.0 * R) / 2.0;
pub const RIGHT: f32 = LEFT + COLS as f32 * 2.0 * R;
pub const TOP: f32 = 118.0;
/// Une bulle qui dépasse cette ligne fait perdre la partie.
pub const DEATH_Y: f32 = 806.0;
pub const SHOOTER: Vec2 = Vec2::new(W / 2.0, 878.0);

pub type Cell = (usize, usize);

pub struct Grid {
    pub cells: [[Option<u8>; COLS]; ROWS],
    /// Inversé à chaque nouvelle ligne pour que les lignes existantes gardent leur décalage.
    pub shift: bool,
}

impl Grid {
    pub fn new() -> Self {
        Grid { cells: [[None; COLS]; ROWS], shift: false }
    }

    pub fn offset(&self, r: usize) -> bool {
        (r % 2 == 1) ^ self.shift
    }

    pub fn ncols(&self, r: usize) -> usize {
        if self.offset(r) { COLS - 1 } else { COLS }
    }

    pub fn center(&self, r: usize, c: usize) -> Vec2 {
        let dx = if self.offset(r) { R } else { 0.0 };
        vec2(LEFT + R + c as f32 * 2.0 * R + dx, TOP + R + r as f32 * ROW_H)
    }

    /// Première ligne dont les bulles touchent la ligne fatale.
    pub fn death_row() -> usize {
        (0..ROWS).find(|&r| TOP + 2.0 * R + r as f32 * ROW_H > DEATH_Y).unwrap_or(ROWS)
    }

    fn valid(&self, r: isize, c: isize) -> bool {
        r >= 0 && (r as usize) < ROWS && c >= 0 && (c as usize) < self.ncols(r as usize)
    }

    pub fn neighbors(&self, r: usize, c: usize) -> Vec<Cell> {
        let (ri, ci) = (r as isize, c as isize);
        // Colonnes des voisins au-dessus/en dessous selon le décalage de la ligne.
        let (a, b) = if self.offset(r) { (ci, ci + 1) } else { (ci - 1, ci) };
        [
            (ri, ci - 1),
            (ri, ci + 1),
            (ri - 1, a),
            (ri - 1, b),
            (ri + 1, a),
            (ri + 1, b),
        ]
        .into_iter()
        .filter(|&(rr, cc)| self.valid(rr, cc))
        .map(|(rr, cc)| (rr as usize, cc as usize))
        .collect()
    }

    pub fn occupied(&self) -> Vec<Cell> {
        let mut v = Vec::new();
        for r in 0..ROWS {
            for c in 0..self.ncols(r) {
                if self.cells[r][c].is_some() {
                    v.push((r, c));
                }
            }
        }
        v
    }

    pub fn is_empty(&self) -> bool {
        self.occupied().is_empty()
    }

    pub fn lowest_row(&self) -> Option<usize> {
        self.occupied().iter().map(|&(r, _)| r).max()
    }

    pub fn colors_present(&self) -> Vec<u8> {
        let mut v: Vec<u8> = self.occupied().iter().filter_map(|&(r, c)| self.cells[r][c]).collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    pub fn fill_rows(&mut self, n: usize, ncolors: u8) {
        for r in 0..n.min(ROWS) {
            for c in 0..self.ncols(r) {
                self.cells[r][c] = Some(gen_range(0, ncolors));
            }
        }
    }

    /// Fait descendre toute la grille d'une ligne et ajoute une ligne neuve en haut.
    pub fn push_row(&mut self, ncolors: u8) {
        for r in (1..ROWS).rev() {
            self.cells[r] = self.cells[r - 1];
        }
        self.shift = !self.shift;
        self.cells[0] = [None; COLS];
        for c in 0..self.ncols(0) {
            // Une chance sur trois de reprendre la couleur de gauche : des paquets plus jouables.
            let col = if c > 0 && gen_range(0, 3) == 0 {
                self.cells[0][c - 1].unwrap_or(0)
            } else {
                gen_range(0, ncolors)
            };
            self.cells[0][c] = Some(col);
        }
        // Les lignes décalées ont une case de moins : on vide la case devenue invalide.
        for r in 0..ROWS {
            if self.ncols(r) < COLS {
                self.cells[r][COLS - 1] = None;
            }
        }
    }

    /// Vrai si une bulle en mouvement à `pos` doit s'arrêter.
    pub fn collides(&self, pos: Vec2) -> bool {
        if pos.y - R <= TOP {
            return true;
        }
        let lim = (2.0 * R * 0.84).powi(2);
        self.occupied().iter().any(|&(r, c)| self.center(r, c).distance_squared(pos) < lim)
    }

    /// Case vide la plus proche où accrocher une bulle arrivée à `pos`.
    pub fn snap(&self, pos: Vec2) -> Option<Cell> {
        let mut best: Option<(f32, Cell)> = None;
        for r in 0..ROWS {
            for c in 0..self.ncols(r) {
                if self.cells[r][c].is_some() {
                    continue;
                }
                let attached = r == 0 || self.neighbors(r, c).iter().any(|&(nr, nc)| self.cells[nr][nc].is_some());
                if !attached {
                    continue;
                }
                let d = self.center(r, c).distance_squared(pos);
                if best.map_or(true, |(bd, _)| d < bd) {
                    best = Some((d, (r, c)));
                }
            }
        }
        best.map(|(_, cell)| cell)
    }

    /// Groupe de bulles de même couleur reliées à (r, c).
    pub fn group(&self, r: usize, c: usize) -> Vec<Cell> {
        let Some(color) = self.cells[r][c] else { return Vec::new() };
        let mut seen = [[false; COLS]; ROWS];
        let mut stack = vec![(r, c)];
        let mut out = Vec::new();
        seen[r][c] = true;
        while let Some((cr, cc)) = stack.pop() {
            out.push((cr, cc));
            for (nr, nc) in self.neighbors(cr, cc) {
                if !seen[nr][nc] && self.cells[nr][nc] == Some(color) {
                    seen[nr][nc] = true;
                    stack.push((nr, nc));
                }
            }
        }
        out
    }

    /// Bulles qui ne sont plus reliées au plafond.
    pub fn floating(&self) -> Vec<Cell> {
        let mut seen = [[false; COLS]; ROWS];
        let mut stack: Vec<Cell> = (0..self.ncols(0)).filter(|&c| self.cells[0][c].is_some()).map(|c| (0, c)).collect();
        for &(r, c) in &stack {
            seen[r][c] = true;
        }
        while let Some((cr, cc)) = stack.pop() {
            for (nr, nc) in self.neighbors(cr, cc) {
                if !seen[nr][nc] && self.cells[nr][nc].is_some() {
                    seen[nr][nc] = true;
                    stack.push((nr, nc));
                }
            }
        }
        self.occupied().into_iter().filter(|&(r, c)| !seen[r][c]).collect()
    }
}
