//! L'espace en points (systeme solaire, secteur, galaxie) : plus d'hexagones.
//! - un fond etoile, le soleil, les nebuleuses, et la galaxie en spirale derriere tout ;
//! - les routes en pointilles entre les lieux (secteur, galaxie) ;
//! - un halo a la couleur de la nation autour de chaque lieu ;
//! - ta capitale : ton continent en reduit (systeme solaire) ou un disque avec tes anciens lieux.

use macroquad::prelude::*;

use super::*;
use crate::galaxie::{FondGalaxie, COPIES};
use crate::rendu::alpha;
use crate::reseau::CASE;

impl Etat {
    /// Monde (taille 1) -> ecran.
    fn ecran_t1(&self, x: f32, y: f32) -> Vec2 {
        let t = self.taille();
        self.cam.vers_ecran(x * t, y * t)
    }

    /// Tout le fond de l'espace, dessine avant les lieux et les armees.
    pub(crate) fn dessiner_fond_espace(&self, temps: f32) {
        let e = self.jeu.echelle;
        let t = self.taille();
        let z = self.cam.zoom;
        let r = t * z;
        let carte = &self.jeu.carte;

        // 1. La galaxie en spirale, derriere tout.
        if let Some(f) = self.jeu.fond_galaxie {
            self.dessiner_spirale(f, temps);
        }

        // 2. Etoiles fixes et nebuleuses, seulement sur la partie visible.
        let a = self.cam.vers_monde(vec2(0.0, 0.0)) / t;
        let b = self.cam.vers_monde(vec2(screen_width(), screen_height())) / t;
        let (c0, c1) = (((a.x / CASE) as i32 - 2).max(0), ((b.x / CASE) as i32 + 2).min(carte.largeur - 1));
        let (l0, l1) = (((a.y / 1.5) as i32 - 2).max(0), ((b.y / 1.5) as i32 + 2).min(carte.hauteur - 1));
        let densite = if e == Echelle::Galaxie { 13 } else { 7 };
        for row in l0..=l1 {
            for col in c0..=c1 {
                let c = Case::new(col, row);
                let h = rendu::hachage(col, row);
                let (x, y) = c.centre(1.0);
                let terrain = carte.terrain(c);
                let dans_capitale = self.jeu.zone_capitale.is_some_and(|(z0, zr)| c.distance(z0) <= zr);
                if terrain == Terrain::Montagne && !dans_capitale && e == Echelle::Secteur {
                    // nebuleuse : des nuages doux
                    let p = self.ecran_t1(x, y);
                    let teinte = if h % 2 == 0 { Color::new(0.55, 0.30, 0.75, 0.10) } else { Color::new(0.20, 0.55, 0.70, 0.09) };
                    draw_circle(p.x, p.y, r * (1.4 + (h % 5) as f32 * 0.15), teinte);
                    continue;
                }
                if h % densite == 0 && !dans_capitale {
                    let (ox, oy) = (((h >> 8) % 100) as f32 / 100.0 - 0.5, ((h >> 16) % 100) as f32 / 100.0 - 0.5);
                    let p = self.ecran_t1(x + ox * CASE, y + oy * 1.5);
                    let scintille = if h % 5 == 0 { (temps * (1.0 + (h % 7) as f32 * 0.3)).sin() * 0.15 } else { 0.0 };
                    let s = (r * 0.05).max(0.6) * (1.0 + (h % 3) as f32 * 0.5);
                    draw_circle(p.x, p.y, s, Color::new(0.9, 0.92, 1.0, 0.25 + (h % 5) as f32 * 0.08 + scintille));
                }
            }
        }

        // 3. Le soleil du systeme solaire.
        if let Some(s) = self.jeu.etoile {
            let (x, y) = s.centre(1.0);
            let p = self.ecran_t1(x, y);
            let rs = 2.6 * CASE * r;
            for (k, a) in [(2.6, 0.05), (2.0, 0.08), (1.5, 0.14)] {
                draw_circle(p.x, p.y, rs * k, Color::new(1.0, 0.72, 0.25, a));
            }
            draw_circle(p.x, p.y, rs, Color::new(1.0, 0.78, 0.30, 1.0));
            draw_circle(p.x - rs * 0.2, p.y - rs * 0.2, rs * 0.7, Color::new(1.0, 0.92, 0.6, 1.0));
        }

        // 4. Ta capitale : disque (secteur : ton systeme solaire, avec son soleil).
        if let Some((zc, zr)) = self.jeu.zone_capitale {
            let (x, y) = zc.centre(1.0);
            let p = self.ecran_t1(x, y);
            let rz = zr as f32 * CASE * r + r * 0.6;
            let col = couleur(&self.jeu, Proprio::Joueur);
            if e != Echelle::Systeme {
                draw_circle(p.x, p.y, rz, Color::new(0.04, 0.05, 0.11, 0.9));
                draw_circle(p.x, p.y, rz * 0.16, Color::new(1.0, 0.75, 0.3, 0.35));
                draw_circle(p.x, p.y, rz * 0.08, Color::new(1.0, 0.85, 0.5, 0.95));
            }
            draw_circle_lines(p.x, p.y, rz, (2.0 * z).max(1.5), alpha(col, 0.7));
        }

        // 5. Les routes en pointilles (secteur, galaxie). Systeme solaire : on va partout, pas de routes.
        if let Some(l) = self.jeu.liaisons.as_ref().filter(|l| !l.libre) {
            for lien in &l.liens {
                let (va, vb) = (&self.jeu.villes[lien.a], &self.jeu.villes[lien.b]);
                let (xa, ya) = va.case.centre(1.0);
                let (xb, yb) = vb.case.centre(1.0);
                let (pa, pb) = (self.ecran_t1(xa, ya), self.ecran_t1(xb, yb));
                let meme = va.proprio == vb.proprio && va.proprio != Proprio::Neutre;
                let (col, ep) = if meme { (alpha(couleur(&self.jeu, va.proprio), 0.55), 2.0) } else { (Color::new(0.70, 0.76, 0.95, 0.30), 1.4) };
                pointilles(pa, pb, (r * 0.35).max(4.0), col, ep);
            }
        }

        // 6. Halo de nation autour de chaque lieu (le calque de nation de l'espace).
        let op = self.ui.opacite_nation;
        for v in &self.jeu.villes {
            if v.proprio == Proprio::Neutre {
                continue;
            }
            let (x, y) = v.case.centre(1.0);
            let p = self.ecran_t1(x, y);
            let col = couleur(&self.jeu, v.proprio);
            let rh = (r * 2.3).max(15.0);
            draw_circle(p.x, p.y, rh, alpha(col, op * 0.30));
            draw_circle(p.x, p.y, rh * 0.68, alpha(col, op * 0.35));
        }
    }

    /// La galaxie : 5 bras en spirale qui passent par les 5 copies de ton secteur, et le noyau.
    fn dessiner_spirale(&self, f: FondGalaxie, temps: f32) {
        let z = self.cam.zoom * self.taille();
        let (nx, ny) = f.noyau;
        let rmax = f.rayon + f.rayon_copie * 1.25;
        let pn = self.ecran_t1(nx, ny);
        // halo du disque
        draw_circle(pn.x, pn.y, rmax * z, Color::new(0.30, 0.25, 0.55, 0.05));
        draw_circle(pn.x, pn.y, f.rayon * 0.7 * z, Color::new(0.45, 0.35, 0.65, 0.05));
        // les bras : un voile doux, puis des etoiles
        let torsion = 2.3;
        let r0 = 3.0 * CASE;
        let bras = |k: usize, u: f32| {
            let ray = r0 + u * (rmax - r0);
            let ang = FondGalaxie::angle(k) + torsion * (u - (f.rayon - r0) / (rmax - r0));
            (nx + ang.cos() * ray, ny + ang.sin() * ray)
        };
        for k in 0..COPIES {
            for i in 0..60 {
                let u = i as f32 / 60.0;
                let (x, y) = bras(k, u);
                let p = self.ecran_t1(x, y);
                draw_circle(p.x, p.y, f.rayon_copie * (0.35 + 0.25 * u) * z, Color::new(0.45, 0.50, 0.95, 0.035 * (1.2 - u)));
            }
        }
        for k in 0..COPIES {
            let base = FondGalaxie::angle(k);
            for i in 0..520u32 {
                let u = i as f32 / 520.0;
                let h = rendu::hachage(k as i32 * 977 + 13, i as i32);
                let ray = r0 + u * (rmax - r0) + ((h % 100) as f32 / 100.0 - 0.5) * f.rayon_copie * 0.55;
                let ang = base + torsion * (u - (f.rayon - r0) / (rmax - r0)) + (((h >> 8) % 100) as f32 / 100.0 - 0.5) * 0.30;
                let p = self.ecran_t1(nx + ang.cos() * ray, ny + ang.sin() * ray);
                let s = (z * (0.30 + ((h >> 16) % 10) as f32 * 0.07)).max(0.9);
                let bleu = ((h >> 4) % 3) as f32 * 0.1;
                draw_circle(p.x, p.y, s, Color::new(0.70 + bleu, 0.74 + bleu, 1.0, 0.18 + 0.32 * (1.0 - u)));
            }
        }
        // le noyau : une boule de lumiere qui respire
        let respire = 1.0 + (temps * 0.8).sin() * 0.04;
        for (k, a) in [(7.0, 0.05), (5.0, 0.08), (3.4, 0.14), (2.2, 0.26)] {
            draw_circle(pn.x, pn.y, k * CASE * z * respire, Color::new(1.0, 0.82, 0.55, a));
        }
        draw_circle(pn.x, pn.y, 1.1 * CASE * z, Color::new(1.0, 0.95, 0.85, 0.85));
    }

    /// Camera cadree sur des lieux (pour le debut du dezoom vers la galaxie : ton secteur).
    pub(crate) fn camera_sur(&self, lieux: &[usize]) -> Camera2 {
        let t = self.taille();
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for &i in lieux {
            let (x, y) = self.jeu.villes[i].case.centre(t);
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
        }
        let zone = vec2(screen_width() - PANNEAU_L, screen_height() - BARRE_H - BAS_H);
        let (w, h) = ((x1 - x0).max(t) + 6.0 * t, (y1 - y0).max(t) + 6.0 * t);
        let zoom = (zone.x / w).min(zone.y / h).clamp(ZOOM_MIN, 4.0);
        let centre = vec2((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        Camera2 { zoom, offset: vec2(zone.x / 2.0, BARRE_H + zone.y / 2.0) - centre * zoom }
    }
}

/// Ligne en pointilles de `a` a `b`.
fn pointilles(a: Vec2, b: Vec2, pas: f32, col: Color, ep: f32) {
    let d = b - a;
    let l = d.length();
    if l < 1.0 {
        return;
    }
    let u = d / l;
    let mut s = 0.0;
    while s < l {
        let e = (s + pas * 0.55).min(l);
        let (p, q) = (a + u * s, a + u * e);
        draw_line(p.x, p.y, q.x, q.y, ep, col);
        s += pas;
    }
}
