//! Hex Conquest - demo V0 (solo, hors ligne).
//! Jeu de conquete sur une ile hexagonale. Inspire du genre "conquete de villes",
//! sans reprendre le contenu d'un jeu existant.

mod alea;
mod carte;
mod config;
mod ia;
mod jeu;

use carte::{Case, Terrain};
use config::Config;
use jeu::{Branche, Jeu, Proprio, Ton};
use macroquad::prelude::*;

const PANNEAU_L: f32 = 320.0;
const BARRE_H: f32 = 36.0;

const C_OCEAN: Color = Color::new(0.09, 0.20, 0.42, 1.0);
const C_OCEAN_BORD: Color = Color::new(0.07, 0.16, 0.35, 1.0);
const C_IA: Color = Color::new(0.30, 0.68, 1.0, 1.0);
const C_PLAINE: Color = Color::new(0.36, 0.66, 0.30, 1.0);
const C_PLAINE_BORD: Color = Color::new(0.28, 0.54, 0.23, 1.0);
const C_JOUEUR: Color = Color::new(0.95, 0.55, 0.12, 1.0);
const C_MONTAGNE: Color = Color::new(0.55, 0.55, 0.57, 1.0);
const C_MONTAGNE_BORD: Color = Color::new(0.42, 0.42, 0.44, 1.0);
const VITESSES: [f64; 4] = [1.0, 2.0, 3.0, 5.0];
const C_NEUTRE: Color = Color::new(0.62, 0.62, 0.66, 1.0);
const C_UI: Color = Color::new(0.08, 0.09, 0.12, 0.92);

fn conf() -> Conf {
    Conf {
        window_title: "Hex Conquest - Demo V0".to_owned(),
        window_width: 1440,
        window_height: 900,
        sample_count: 4,
        ..Default::default()
    }
}

struct Camera2 {
    zoom: f32,
    offset: Vec2, // position ecran du point monde (0,0)
}

impl Camera2 {
    fn vers_ecran(&self, x: f32, y: f32) -> Vec2 {
        vec2(x * self.zoom + self.offset.x, y * self.zoom + self.offset.y)
    }
    fn vers_monde(&self, p: Vec2) -> Vec2 {
        (p - self.offset) / self.zoom
    }
}

struct Ui {
    selection: Option<usize>,
    survol: Option<usize>,
    pourcentage: f64,
    vitesse: f64,
    pause: bool,
    message: Option<(String, f64)>,
    apercu: Option<(usize, usize, Option<Vec<Case>>)>,
    drag_depart: Option<Vec2>,
    drag_actif: bool,
    derniere_souris: Vec2,
    infos_config: String,
}

struct Etat {
    jeu: Jeu,
    cam: Camera2,
    ui: Ui,
    accu: f64,
}

impl Etat {
    fn nouveau(cfg: Config, infos_config: String) -> Etat {
        let jeu = Jeu::nouveau(cfg);
        let mut e = Etat {
            jeu,
            cam: Camera2 { zoom: 1.0, offset: Vec2::ZERO },
            ui: Ui {
                selection: None,
                survol: None,
                pourcentage: 0.5,
                vitesse: 1.0,
                pause: false,
                message: None,
                apercu: None,
                drag_depart: None,
                drag_actif: false,
                derniere_souris: Vec2::from(mouse_position()),
                infos_config,
            },
            accu: 0.0,
        };
        e.cadrer();
        e.ui.selection = Some(0);
        e
    }

    fn taille(&self) -> f32 {
        self.jeu.cfg.carte.taille_hex
    }

    /// Ajuste zoom et position pour voir toute l'ile.
    fn cadrer(&mut self) {
        let t = self.taille();
        let w = t * 3f32.sqrt() * (self.jeu.carte.largeur as f32 + 0.5);
        let h = t * 1.5 * (self.jeu.carte.hauteur as f32 - 1.0) + 2.0 * t;
        let zone_w = screen_width() - PANNEAU_L;
        let zone_h = screen_height() - BARRE_H;
        self.cam.zoom = (zone_w / w).min(zone_h / h).clamp(0.3, 4.0);
        self.cam.offset = vec2(
            (zone_w - w * self.cam.zoom) / 2.0 + t * 3f32.sqrt() / 2.0 * self.cam.zoom,
            BARRE_H + (zone_h - h * self.cam.zoom) / 2.0 + t * self.cam.zoom,
        );
    }

    fn msg(&mut self, s: impl Into<String>) {
        self.ui.message = Some((s.into(), get_time() + 3.0));
    }

    fn ville_sous(&self, p: Vec2) -> Option<usize> {
        let t = self.taille();
        let m = self.cam.vers_monde(p);
        self.jeu
            .villes
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let (x, y) = v.case.centre(t);
                (i, vec2(x, y).distance(m))
            })
            .filter(|(_, d)| *d < t * 0.95)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    // ------------------------------------------------------------------ entrees
    fn entrees(&mut self) {
        let souris = Vec2::from(mouse_position());
        let sur_ui = souris.x > screen_width() - PANNEAU_L || souris.y < BARRE_H;
        // la ville choisie a pu etre prise par l'IA
        if let Some(s) = self.ui.selection {
            if self.jeu.villes[s].proprio != Proprio::Joueur {
                self.ui.selection = None;
            }
        }
        if is_key_pressed(KeyCode::L) {
            self.jeu.auto_level = !self.jeu.auto_level;
        }

        // clavier
        let pct = [(KeyCode::Key1, 0.25), (KeyCode::Key2, 0.5), (KeyCode::Key3, 0.75), (KeyCode::Key4, 1.0)];
        for (k, p) in pct {
            if is_key_pressed(k) {
                self.ui.pourcentage = p;
            }
        }
        if is_key_pressed(KeyCode::Space) {
            self.ui.pause = !self.ui.pause;
        }
        // vitesse : x1 -> x2 -> x3 -> x5
        let idx = VITESSES.iter().position(|v| *v == self.ui.vitesse).unwrap_or(0);
        if is_key_pressed(KeyCode::KpAdd) || is_key_pressed(KeyCode::Equal) {
            self.ui.vitesse = VITESSES[(idx + 1).min(VITESSES.len() - 1)];
        }
        if is_key_pressed(KeyCode::KpSubtract) || is_key_pressed(KeyCode::Minus) {
            self.ui.vitesse = VITESSES[idx.saturating_sub(1)];
        }
        if is_key_pressed(KeyCode::U) {
            self.ameliorer_selection();
        }
        if is_key_pressed(KeyCode::Escape) {
            self.ui.selection = None;
        }
        if is_key_pressed(KeyCode::C) {
            self.cadrer();
        }
        if is_key_pressed(KeyCode::R) {
            self.regrouper_selection();
        }
        if is_key_pressed(KeyCode::N) {
            let (cfg, infos) = Config::charger();
            *self = Etat::nouveau(cfg, infos);
            self.msg("Nouvelle ile generee");
            return;
        }
        let pan = 600.0 * get_frame_time();
        if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) || is_key_down(KeyCode::Q) {
            self.cam.offset.x += pan;
        }
        if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
            self.cam.offset.x -= pan;
        }
        if is_key_down(KeyCode::Up) || is_key_down(KeyCode::W) || is_key_down(KeyCode::Z) {
            self.cam.offset.y += pan;
        }
        if is_key_down(KeyCode::Down) || is_key_down(KeyCode::S) {
            self.cam.offset.y -= pan;
        }

        // zoom molette autour de la souris
        let (_, molette) = mouse_wheel();
        if molette != 0.0 && !sur_ui {
            let avant = self.cam.vers_monde(souris);
            let f = if molette > 0.0 { 1.12 } else { 1.0 / 1.12 };
            self.cam.zoom = (self.cam.zoom * f).clamp(0.3, 4.0);
            self.cam.offset = souris - avant * self.cam.zoom;
        }

        self.ui.survol = if sur_ui { None } else { self.ville_sous(souris) };

        // clic droit / milieu : deplacer la carte, clic droit simple = deselection
        if is_mouse_button_down(MouseButton::Middle) || is_mouse_button_down(MouseButton::Right) {
            self.cam.offset += souris - self.ui.derniere_souris;
        }
        self.ui.derniere_souris = souris;
        if is_mouse_button_pressed(MouseButton::Right) && !sur_ui {
            self.ui.drag_depart = Some(souris);
        }
        if is_mouse_button_released(MouseButton::Right) {
            if let Some(d) = self.ui.drag_depart.take() {
                if d.distance(souris) < 5.0 {
                    self.ui.selection = None;
                }
            }
        }

        // clic gauche sur la carte
        if is_mouse_button_pressed(MouseButton::Left) && !sur_ui {
            self.ui.drag_actif = false;
            match (self.ui.selection, self.ui.survol) {
                (Some(src), Some(dst)) if src != dst => {
                    match self.jeu.envoyer(src, dst, self.ui.pourcentage) {
                        Ok(()) => {
                            let a = self.jeu.armees.last().unwrap();
                            let s = format!(
                                "{} soldats envoyes vers {} ({} cases)",
                                a.soldats as i64,
                                self.jeu.villes[dst].nom,
                                a.chemin.len() - 1
                            );
                            self.msg(s);
                        }
                        Err(e) => self.msg(e),
                    }
                }
                (_, Some(v)) => {
                    if self.jeu.villes[v].proprio == Proprio::Joueur {
                        self.ui.selection = Some(v);
                    } else {
                        self.msg("Selectionne d'abord une de tes villes (orange)");
                    }
                }
                (_, None) => self.ui.selection = None,
            }
        }
    }

    fn regrouper_selection(&mut self) {
        let Some(s) = self.ui.selection else {
            self.msg("Regroupement : choisis d'abord la ville qui recoit les troupes");
            return;
        };
        match self.jeu.regrouper(s) {
            Ok((n, total)) => {
                let m = format!("Regroupement : {} soldats de {} villes vers {}", total as i64, n, self.jeu.villes[s].nom);
                self.msg(m)
            }
            Err(e) => self.msg(e),
        }
    }

    fn ameliorer_selection(&mut self) {
        if let Some(s) = self.ui.selection {
            match self.jeu.ameliorer(s) {
                Ok(()) => {
                    let s = format!("{} -> niveau {}", self.jeu.villes[s].nom, self.jeu.villes[s].level);
                    self.msg(s)
                }
                Err(e) => self.msg(e),
            }
        }
    }

    // ---------------------------------------------------------------- simulation
    fn simuler(&mut self) {
        if self.ui.pause || self.jeu.gagne() || self.jeu.perdu() {
            return;
        }
        let dt = self.jeu.dt_tick();
        self.accu += (get_frame_time() as f64).min(0.25) * self.ui.vitesse;
        let mut n = 0;
        while self.accu >= dt && n < 64 * 16 {
            self.jeu.tick();
            self.accu -= dt;
            n += 1;
        }
    }

    // ------------------------------------------------------------------- dessin
    fn dessiner(&mut self) {
        clear_background(C_OCEAN_BORD);
        let t = self.taille();
        let z = self.cam.zoom;
        let r = t * z;

        // cases
        for c in self.jeu.carte.toutes_les_cases() {
            let (x, y) = c.centre(t);
            let p = self.cam.vers_ecran(x, y);
            if p.x < -r * 2.0 || p.y < -r * 2.0 || p.x > screen_width() + r * 2.0 || p.y > screen_height() + r * 2.0 {
                continue;
            }
            let (fond, bord) = match self.jeu.carte.terrain(c) {
                Terrain::Plaine => (C_PLAINE, C_PLAINE_BORD),
                Terrain::Ocean => (C_OCEAN, C_OCEAN_BORD),
                Terrain::Montagne => (C_MONTAGNE, C_MONTAGNE_BORD),
            };
            draw_poly(p.x, p.y, 6, r, 30.0, fond);
            draw_poly_lines(p.x, p.y, 6, r, 30.0, (1.2 * z).max(0.6), bord);
            if self.jeu.carte.terrain(c) == Terrain::Montagne {
                // petit sommet enneige
                let h = r * 0.55;
                draw_triangle(vec2(p.x, p.y - h), vec2(p.x - h * 0.9, p.y + h * 0.6), vec2(p.x + h * 0.9, p.y + h * 0.6), Color::new(0.38, 0.38, 0.4, 1.0));
                draw_triangle(vec2(p.x, p.y - h), vec2(p.x - h * 0.35, p.y - h * 0.4), vec2(p.x + h * 0.35, p.y - h * 0.4), Color::new(0.95, 0.95, 0.97, 1.0));
            }
        }

        // apercu de l'attaque (chemin qui contourne l'ocean)
        if let (Some(src), Some(dst)) = (self.ui.selection, self.ui.survol) {
            if src != dst {
                let besoin = match &self.ui.apercu {
                    Some((a, b, _)) => *a != src || *b != dst,
                    None => true,
                };
                if besoin {
                    let ch = self.jeu.chemin(src, dst);
                    self.ui.apercu = Some((src, dst, ch));
                }
                if let Some((_, _, Some(ch))) = &self.ui.apercu {
                    let col = Color::new(1.0, 0.95, 0.4, 0.9);
                    self.dessiner_chemin(ch, 0, col, 3.0);
                }
            }
        }

        // armees en mouvement
        for a in &self.jeu.armees {
            let spc = a.sec_par_case;
            let seg = ((a.temps / spc).floor() as usize).min(a.chemin.len().saturating_sub(2));
            let frac = ((a.temps - seg as f64 * spc) / spc).clamp(0.0, 1.0) as f32;
            let col_a = couleur(a.proprio);
            self.dessiner_chemin(&a.chemin, seg, Color::new(col_a.r, col_a.g, col_a.b, 0.45), 2.0);
            let (x0, y0) = a.chemin[seg].centre(t);
            let (x1, y1) = a.chemin.get(seg + 1).copied().unwrap_or(a.chemin[seg]).centre(t);
            let p = self.cam.vers_ecran(x0 + (x1 - x0) * frac, y0 + (y1 - y0) * frac);
            draw_circle(p.x, p.y, (r * 0.42).max(6.0), Color::new(0.08, 0.08, 0.1, 1.0));
            draw_circle(p.x, p.y, (r * 0.32).max(4.5), col_a);
            let txt = format!("{}", a.soldats as i64);
            texte_centre(&txt, p.x, p.y - r * 0.55 - 4.0, 16.0, WHITE);
        }

        // villes
        for (i, v) in self.jeu.villes.iter().enumerate() {
            let (x, y) = v.case.centre(t);
            let p = self.cam.vers_ecran(x, y);
            let col = couleur(v.proprio);
            let rv = (r * 0.8).max(11.0);
            // la ville occupe tout son hexagone (case infranchissable pour les armees)
            draw_poly(p.x, p.y, 6, r, 30.0, Color::new(col.r * 0.55, col.g * 0.55, col.b * 0.55, 1.0));
            draw_poly_lines(p.x, p.y, 6, r, 30.0, (2.0 * z).max(1.0), Color::new(0.1, 0.1, 0.1, 0.9));
            if Some(i) == self.ui.selection {
                draw_circle(p.x, p.y, rv + 6.0, Color::new(1.0, 1.0, 1.0, 0.85));
            } else if Some(i) == self.ui.survol {
                draw_circle(p.x, p.y, rv + 4.0, Color::new(1.0, 1.0, 0.6, 0.7));
            }
            draw_circle(p.x, p.y, rv, Color::new(0.1, 0.1, 0.1, 1.0));
            draw_circle(p.x, p.y, rv - 2.0, col);
            texte_centre(&format!("{}", v.level), p.x, p.y + 5.0, (rv * 1.3).clamp(16.0, 30.0), BLACK);
            let soldats = format!("{}", v.soldats.floor() as i64);
            texte_centre(&soldats, p.x, p.y + rv + 14.0, 17.0, WHITE);
            if z > 0.8 || Some(i) == self.ui.survol || Some(i) == self.ui.selection {
                texte_centre(&v.nom, p.x, p.y - rv - 6.0, 15.0, Color::new(1.0, 1.0, 1.0, 0.85));
            }
        }

        self.dessiner_barre();
        self.dessiner_panneau();
        self.dessiner_rapports();
    }

    fn dessiner_chemin(&self, ch: &[Case], depuis: usize, col: Color, ep: f32) {
        let t = self.taille();
        for w in ch[depuis.min(ch.len())..].windows(2) {
            let (x0, y0) = w[0].centre(t);
            let (x1, y1) = w[1].centre(t);
            let a = self.cam.vers_ecran(x0, y0);
            let b = self.cam.vers_ecran(x1, y1);
            draw_line(a.x, a.y, b.x, b.y, ep, col);
        }
        for c in &ch[depuis.min(ch.len())..] {
            let (x, y) = c.centre(t);
            let p = self.cam.vers_ecran(x, y);
            draw_circle(p.x, p.y, ep * 0.9, col);
        }
    }

    fn dessiner_barre(&self) {
        draw_rectangle(0.0, 0.0, screen_width(), BARRE_H, C_UI);
        let j = &self.jeu;
        let (pu, pg) = j.prod_totale();
        let soldats: f64 = j.villes.iter().filter(|v| v.proprio == Proprio::Joueur).map(|v| v.soldats).sum();
        let txt = format!(
            "Or : {}  (+{}/s)   Soldats : {}  (+{}/s)   Villes : {}/{}   IA bleue : {} villes   Temps : {}   Vitesse : x{}{}   FPS : {} (logique {}/s)",
            j.or.floor() as i64,
            pg.round(),
            soldats.floor() as i64,
            pu.round(),
            j.nb_villes_joueur(),
            j.villes.len(),
            j.nb_villes(Proprio::Ia),
            format_temps(j.temps_total),
            self.ui.vitesse,
            if self.ui.pause { "  [PAUSE]" } else { "" },
            get_fps(),
            j.cfg.jeu.ticks_par_seconde,
        );
        draw_text(&txt, 12.0, 24.0, 19.0, WHITE);
    }

    fn dessiner_panneau(&mut self) {
        let x0 = screen_width() - PANNEAU_L;
        draw_rectangle(x0, BARRE_H, PANNEAU_L, screen_height() - BARRE_H, C_UI);
        let mut y = BARRE_H + 28.0;
        let x = x0 + 16.0;
        let ligne = |txt: &str, y: &mut f32, taille: f32, col: Color| {
            draw_text(txt, x, *y, taille, col);
            *y += taille + 4.0;
        };

        ligne("HEX CONQUEST - Demo V0", &mut y, 24.0, C_JOUEUR);

        // ville survolee ou selectionnee
        let focus = self.ui.survol.or(self.ui.selection);
        if let Some(i) = focus {
            let v = &self.jeu.villes[i];
            let s = self.jeu.cfg.niveau(v.level);
            let proprio = match v.proprio {
                Proprio::Joueur => "Toi",
                Proprio::Ia => "IA bleue",
                Proprio::Neutre => "Neutre",
            };
            ligne(&v.nom, &mut y, 22.0, WHITE);
            ligne(&format!("Proprietaire : {proprio}"), &mut y, 18.0, LIGHTGRAY);
            ligne(&format!("Niveau : {} / {}", v.level, self.jeu.niveau_max(v.proprio).max(v.level)), &mut y, 18.0, LIGHTGRAY);
            ligne(&format!("Soldats : {}", v.soldats.floor() as i64), &mut y, 18.0, LIGHTGRAY);
            ligne(&format!("Rempart : +{}%  (defense {})", s.rempart, (v.soldats * s.multiplicateur_defense()).floor() as i64), &mut y, 18.0, LIGHTGRAY);
            ligne(&format!("Production : {} soldats/s, {} or/s", s.prod_unite, s.prod_gold), &mut y, 18.0, LIGHTGRAY);
        } else {
            ligne("Aucune ville selectionnee", &mut y, 18.0, LIGHTGRAY);
        }
        y += 10.0;

        // estimation d'attaque
        if let (Some(src), Some(dst)) = (self.ui.selection, self.ui.survol) {
            if src != dst {
                let n = (self.jeu.villes[src].soldats * self.ui.pourcentage).floor();
                let cible = &self.jeu.villes[dst];
                let cases = match &self.ui.apercu {
                    Some((a, b, Some(ch))) if *a == src && *b == dst => Some(ch.len() - 1),
                    _ => None,
                };
                ligne("ATTAQUE PREVUE", &mut y, 20.0, YELLOW);
                if let Some(c) = cases {
                    let duree = c as f64 * self.jeu.sec_par_case();
                    ligne(&format!("Trajet : {c} cases = {}", format_temps(duree)), &mut y, 18.0, LIGHTGRAY);
                }
                if cible.proprio == Proprio::Joueur {
                    ligne(&format!("Renfort : {} soldats", n as i64), &mut y, 18.0, LIGHTGRAY);
                } else {
                    let def = cible.soldats * self.jeu.cfg.niveau(cible.level).multiplicateur_defense();
                    let att = n * (1.0 + self.jeu.bonus_degats());
                    ligne(&format!("Attaque {} vs defense {}", att.floor() as i64, def.floor() as i64), &mut y, 18.0, LIGHTGRAY);
                    let (t, c) = if att > def { ("-> VICTOIRE probable", GREEN) } else { ("-> DEFAITE (defense gagne)", RED) };
                    ligne(t, &mut y, 18.0, c);
                }
                y += 8.0;
            }
        }

        // pourcentage envoye
        ligne("Soldats envoyes (touches 1-4) :", &mut y, 18.0, WHITE);
        let pcts = [0.25, 0.5, 0.75, 1.0];
        let bw = (PANNEAU_L - 32.0 - 18.0) / 4.0;
        for (k, p) in pcts.iter().enumerate() {
            let bx = x + k as f32 * (bw + 6.0);
            let actif = (self.ui.pourcentage - p).abs() < 1e-6;
            if bouton(bx, y, bw, 30.0, &format!("{}%", (p * 100.0) as i32), actif) {
                self.ui.pourcentage = *p;
            }
        }
        y += 54.0;

        // vitesse du jeu
        ligne("Vitesse du jeu (+/-) :", &mut y, 18.0, WHITE);
        for (k, v) in VITESSES.iter().enumerate() {
            let bx = x + k as f32 * (bw + 6.0);
            if bouton(bx, y, bw, 30.0, &format!("x{v}"), self.ui.vitesse == *v) {
                self.ui.vitesse = *v;
            }
        }
        y += 54.0;

        // commandant : barre d'XP exponentielle, 1 point = +5% dans un bonus
        let c = self.jeu.commandant;
        let pct = self.jeu.cfg.commandant.pct_par_point;
        ligne(&format!("COMMANDANT niv {}  -  points : {}", c.niveau, c.points), &mut y, 18.0, YELLOW);
        let bw_xp = PANNEAU_L - 32.0;
        let max = c.niveau >= self.jeu.points_max();
        let ratio = if max { 1.0 } else { (c.xp / self.jeu.xp_requise()).clamp(0.0, 1.0) as f32 };
        draw_rectangle(x, y - 6.0, bw_xp, 16.0, Color::new(0.2, 0.22, 0.27, 1.0));
        draw_rectangle(x, y - 6.0, bw_xp * ratio, 16.0, Color::new(0.55, 0.35, 0.95, 1.0));
        let txt_xp = if max { "XP max".to_string() } else { format!("XP {} / {}", c.xp.floor() as i64, self.jeu.xp_requise().ceil() as i64) };
        texte_centre(&txt_xp, x + bw_xp / 2.0, y + 7.0, 15.0, WHITE);
        y += 18.0;
        for (b, nom) in [(Branche::Degats, "Degats"), (Branche::Vitesse, "Vitesse"), (Branche::Revenus, "Revenus")] {
            let val = c.get(b);
            draw_text(&format!("{nom} : +{val}%  / {}%", self.jeu.cfg.commandant.bonus_max), x, y + 19.0, 18.0, LIGHTGRAY);
            let bx = x + PANNEAU_L - 32.0 - 64.0;
            if bouton(bx, y, 64.0, 26.0, &format!("+{pct}%"), c.points > 0 && val < self.jeu.cfg.commandant.bonus_max) {
                if let Err(e) = self.jeu.depenser_point(b) {
                    self.msg(e);
                }
            }
            y += 30.0;
        }
        y += 8.0;

        // auto level up
        let lbl_auto = if self.jeu.auto_level { "Auto level up des villes : ON  [L]" } else { "Auto level up des villes : OFF [L]" };
        if bouton(x, y, PANNEAU_L - 32.0, 30.0, lbl_auto, self.jeu.auto_level) {
            self.jeu.auto_level = !self.jeu.auto_level;
        }
        y += 38.0;

        // amelioration + regroupement
        if let Some(s) = self.ui.selection {
            if bouton(x, y, PANNEAU_L - 32.0, 30.0, "Regrouper toutes les troupes ici [R]", false) {
                self.regrouper_selection();
            }
            y += 36.0;
            let lbl = match self.jeu.cout_amelioration(s) {
                Some(c) => format!("Ameliorer niv {} ({} or) [U]", self.jeu.villes[s].level + 1, c as i64),
                None => "Niveau max".to_string(),
            };
            if bouton(x, y, PANNEAU_L - 32.0, 30.0, &lbl, false) {
                self.ameliorer_selection();
            }
            y += 44.0;
        }

        y += 4.0;
        ligne("COMMANDES", &mut y, 18.0, YELLOW);
        for l in [
            "Clic : ta ville puis la cible",
            "Clic droit / Echap : deselection",
            "Espace : pause  C : centrer  N : ile",
        ] {
            ligne(l, &mut y, 16.0, LIGHTGRAY);
        }
        ligne(&format!("Seed : {}", self.jeu.seed), &mut y, 14.0, GRAY);
        let _ = &self.ui.infos_config;
    }

    fn dessiner_rapports(&self) {
        let n = 6usize;
        let debut = self.jeu.rapports.len().saturating_sub(n);
        let lignes = &self.jeu.rapports[debut..];
        let h = 22.0 * lignes.len() as f32 + 12.0;
        let w = screen_width() - PANNEAU_L - 20.0;
        if !lignes.is_empty() {
            draw_rectangle(10.0, screen_height() - h - 10.0, w, h, Color::new(0.0, 0.0, 0.0, 0.6));
            for (k, r) in lignes.iter().enumerate() {
                let col = match r.ton {
                    Ton::Bon => Color::new(0.7, 1.0, 0.7, 1.0),
                    Ton::Mauvais => Color::new(1.0, 0.6, 0.6, 1.0),
                    Ton::Info => Color::new(0.7, 0.85, 1.0, 1.0),
                };
                draw_text(&r.texte, 18.0, screen_height() - h + 12.0 + k as f32 * 22.0, 17.0, col);
            }
        }
        if let Some((m, fin)) = &self.ui.message {
            if get_time() < *fin {
                let dims = measure_text(m, None, 22, 1.0);
                let cx = (screen_width() - PANNEAU_L) / 2.0;
                draw_rectangle(cx - dims.width / 2.0 - 12.0, BARRE_H + 10.0, dims.width + 24.0, 34.0, C_UI);
                draw_text(m, cx - dims.width / 2.0, BARRE_H + 33.0, 22.0, WHITE);
            }
        }
        if self.jeu.gagne() {
            let cx = (screen_width() - PANNEAU_L) / 2.0;
            let cy = screen_height() / 2.0;
            draw_rectangle(cx - 260.0, cy - 50.0, 520.0, 100.0, C_UI);
            texte_centre("L'ILE EST A TOI !", cx, cy - 5.0, 40.0, C_JOUEUR);
            texte_centre(&format!("Temps : {}  -  N pour rejouer", format_temps(self.jeu.temps_total)), cx, cy + 30.0, 20.0, WHITE);
        } else if self.jeu.perdu() {
            let cx = (screen_width() - PANNEAU_L) / 2.0;
            let cy = screen_height() / 2.0;
            draw_rectangle(cx - 260.0, cy - 50.0, 520.0, 100.0, C_UI);
            texte_centre("L'IA BLEUE A GAGNE", cx, cy - 5.0, 40.0, C_IA);
            texte_centre("N pour rejouer", cx, cy + 30.0, 20.0, WHITE);
        }
    }
}

fn couleur(p: Proprio) -> Color {
    match p {
        Proprio::Joueur => C_JOUEUR,
        Proprio::Ia => C_IA,
        Proprio::Neutre => C_NEUTRE,
    }
}

fn texte_centre(txt: &str, x: f32, y: f32, taille: f32, col: Color) {
    let d = measure_text(txt, None, taille as u16, 1.0);
    draw_text(txt, x - d.width / 2.0 + 1.0, y + 1.0, taille, Color::new(0.0, 0.0, 0.0, 0.6));
    draw_text(txt, x - d.width / 2.0, y, taille, col);
}

fn bouton(x: f32, y: f32, w: f32, h: f32, txt: &str, actif: bool) -> bool {
    let m = Vec2::from(mouse_position());
    let survol = m.x >= x && m.x <= x + w && m.y >= y && m.y <= y + h;
    let fond = if actif {
        C_JOUEUR
    } else if survol {
        Color::new(0.3, 0.32, 0.38, 1.0)
    } else {
        Color::new(0.2, 0.22, 0.27, 1.0)
    };
    draw_rectangle(x, y, w, h, fond);
    draw_rectangle_lines(x, y, w, h, 1.5, Color::new(0.5, 0.5, 0.55, 1.0));
    texte_centre(txt, x + w / 2.0, y + h / 2.0 + 6.0, 18.0, if actif { BLACK } else { WHITE });
    survol && is_mouse_button_pressed(MouseButton::Left)
}

fn format_temps(s: f64) -> String {
    let s = s.max(0.0) as u64;
    format!("{:02}:{:02}", s / 60, s % 60)
}

#[macroquad::main(conf)]
async fn main() {
    let (cfg, infos) = Config::charger();
    let mut etat = Etat::nouveau(cfg, infos);
    // Mode capture (tests) : HEXC_CAPTURE=fichier.png -> envoie une attaque, capture l'ecran et quitte.
    let capture = std::env::var("HEXC_CAPTURE").ok();
    let mut frame = 0u32;
    loop {
        if let Some(fichier) = &capture {
            frame += 1;
            let loin = (1..etat.jeu.villes.len())
                .max_by_key(|&i| etat.jeu.villes[0].case.distance(etat.jeu.villes[i].case))
                .unwrap();
            let proche = (1..etat.jeu.villes.len())
                .min_by_key(|&i| etat.jeu.villes[0].case.distance(etat.jeu.villes[i].case))
                .unwrap();
            if frame == 2 {
                etat.ui.vitesse = 5.0;
                etat.jeu.auto_level = true;
                etat.jeu.gagner_xp(400.0);
                let _ = etat.jeu.depenser_point(Branche::Degats);
                let _ = etat.jeu.depenser_point(Branche::Vitesse);
                let _ = etat.jeu.envoyer(0, proche, 0.5);
            }
            etat.ui.selection = Some(0);
            etat.ui.survol = Some(loin);
            etat.simuler();
            etat.dessiner();
            if frame == 400 {
                get_screen_data().export_png(fichier);
                break;
            }
            next_frame().await;
            continue;
        }
        etat.entrees();
        etat.simuler();
        etat.dessiner();
        next_frame().await;
    }
}
