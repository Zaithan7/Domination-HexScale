//! Domination HexScale - demo (solo, hors ligne).
//! Jeu de conquete hexagonale a echelles : l'ile, puis l'archipel (et plus tard le continent...).
//! Inspire du genre "conquete de villes", sans reprendre le contenu d'un jeu existant.

mod alea;
mod archipel;
mod carte;
mod config;
mod continent;
mod couleurs;
mod donnees;
mod echelle;
mod espace;
mod ia;
mod jeu;
mod reglages;
mod rendu;
mod reseau;
mod son;

use carte::{Case, Terrain};
use config::Config;
use couleurs::{couleurs_ia, PALETTE};
use echelle::Echelle;
use jeu::{nom_couleur_ia, Branche, Evenement, Jeu, Proprio, Ton, CHOIX_IA};
use son::Son;
use rendu::{Effets, Style};
use reglages::{Reglages, TAILLES, VITESSES_IA};
use macroquad::prelude::*;

const PANNEAU_L: f32 = 320.0;
const BARRE_H: f32 = 36.0;

const C_OCEAN: Color = Color::new(0.09, 0.20, 0.42, 1.0);
const C_OCEAN_BORD: Color = Color::new(0.07, 0.16, 0.35, 1.0);
const C_PLAINE: Color = Color::new(0.36, 0.66, 0.30, 1.0);
const C_PLAINE_BORD: Color = Color::new(0.28, 0.54, 0.23, 1.0);
/// Couleur d'accent de l'interface (titres, boutons actifs). La couleur du joueur, elle, se choisit.
const C_ACCENT: Color = Color::new(0.95, 0.55, 0.12, 1.0);
const C_DEFAITE: Color = Color::new(0.92, 0.25, 0.25, 1.0);
const C_MONTAGNE: Color = Color::new(0.55, 0.55, 0.57, 1.0);
const C_MONTAGNE_BORD: Color = Color::new(0.42, 0.42, 0.44, 1.0);
const VITESSES: [f64; 4] = [1.0, 2.0, 3.0, 5.0];
/// Duree de l'animation de dezoom (secondes).
const DUREE_DEZOOM: f64 = 3.2;
/// Part du dezoom (0..1) ou l'ancienne carte reste immobile avant de reculer.
const PAUSE_DEZOOM: f32 = 0.18;
const C_FRONTIERE_REGION: Color = Color::new(0.08, 0.12, 0.08, 0.35);
const C_FRONTIERE_NATION: Color = Color::new(0.04, 0.04, 0.06, 0.85);
const C_NEUTRE: Color = Color::new(0.62, 0.62, 0.66, 1.0);
const C_UI: Color = Color::new(0.08, 0.09, 0.12, 0.92);

fn conf() -> Conf {
    Conf {
        window_title: "Domination HexScale - un jeu de Zaithan".to_owned(),
        window_width: 1440,
        window_height: 900,
        sample_count: 4,
        // plein ecran ou fenetre : le choix enregistre dans Settings
        fullscreen: Reglages::charger().plein_ecran,
        ..Default::default()
    }
}

#[derive(Clone, Copy)]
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
    retour_menu: bool,
    /// Opacite du calque de nation (1 - transparence choisie dans Settings, 50 % par defaut).
    opacite_nation: f32,
}

/// Animation de dezoom : (debut, camera de depart, camera d'arrivee).
struct Anim {
    debut: f64,
    de: Camera2,
    vers: Camera2,
}

struct Etat {
    jeu: Jeu,
    cam: Camera2,
    ui: Ui,
    accu: f64,
    anim: Option<Anim>,
    /// son de victoire / defaite deja joue pour cette carte
    fin_sonnee: bool,
    /// etincelles et ondes de combat
    effets: Effets,
}

impl Etat {
    fn nouveau(cfg: Config, infos_config: String, nb_ia: usize, couleur: usize) -> Etat {
        let jeu = Jeu::nouveau_avec_couleur(cfg, nb_ia, couleur);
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
                retour_menu: false,
                opacite_nation: 0.5,
            },
            accu: 0.0,
            anim: None,
            fin_sonnee: false,
            effets: Effets::default(),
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
        if touche('l') {
            self.jeu.auto_level = !self.jeu.auto_level;
        }
        // tout est conquis : Entree = dezoom vers l'echelle suivante
        if is_key_pressed(KeyCode::Enter) && self.jeu.gagne() && self.jeu.echelle.suivante().is_some() {
            self.dezoomer();
        }
        // F1 (test de la demo) : toute la carte passe a toi, pour essayer le dezoom tout de suite
        if is_key_pressed(KeyCode::F1) && !self.jeu.gagne() {
            self.prendre_tout();
        }

        // clavier
        for (k, p) in [0.25, 0.5, 0.75, 1.0].into_iter().enumerate() {
            if chiffre(k + 1) {
                self.ui.pourcentage = p;
            }
        }
        if is_key_pressed(KeyCode::Space) {
            self.ui.pause = !self.ui.pause;
        }
        // vitesse : x1 -> x2 -> x3 -> x5
        let idx = VITESSES.iter().position(|v| *v == self.ui.vitesse).unwrap_or(0);
        if is_key_pressed(KeyCode::KpAdd) || touche('+') || touche('=') {
            self.ui.vitesse = VITESSES[(idx + 1).min(VITESSES.len() - 1)];
        }
        if is_key_pressed(KeyCode::KpSubtract) || touche('-') {
            self.ui.vitesse = VITESSES[idx.saturating_sub(1)];
        }
        if touche('u') {
            self.ameliorer_selection();
        }
        if is_key_pressed(KeyCode::Escape) {
            self.ui.selection = None;
        }
        if touche('c') {
            self.cadrer();
        }
        if touche('r') {
            self.regrouper_selection();
        }
        if touche('m') {
            self.ui.retour_menu = true;
        }
        if touche('n') {
            let (mut cfg, infos) = Config::charger();
            let r = Reglages::charger();
            r.appliquer(&mut cfg);
            *self = Etat::nouveau(cfg, infos, self.jeu.nb_ia, r.couleur_nation);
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
        if molette != 0.0 && !sur_ui && self.anim.is_none() {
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
                        son::jouer(Son::Clic);
                        self.ui.selection = Some(v);
                    } else {
                        let m = format!("Selectionne d'abord {} (ta couleur)", self.jeu.echelle.un_des_tiens());
                        self.msg(m);
                    }
                }
                (_, None) => self.ui.selection = None,
            }
        }
    }

    /// Test : tous les lieux de la carte passent au joueur (niveaux aleatoires 1-8).
    fn prendre_tout(&mut self) {
        let n = self.jeu.villes.len();
        for (i, v) in self.jeu.villes.iter_mut().enumerate() {
            v.proprio = Proprio::Joueur;
            v.level = v.level.max(1 + (i as u32 * 7 + 3) % 8);
        }
        self.jeu.armees.clear();
        self.jeu.ia_eliminees.iter_mut().for_each(|e| *e = true);
        let lieux = self.jeu.echelle.lieux().to_lowercase();
        self.msg(format!("Test : les {n} {lieux} sont a toi. Entree = dezoom"));
    }

    /// Passage a l'echelle suivante, avec l'animation de dezoom.
    fn dezoomer(&mut self) {
        let suivante = match self.jeu.passer_echelle_suivante() {
            Ok(e) => {
                son::jouer(Son::Dezoom);
                e
            }
            Err(e) => {
                self.msg(e);
                return;
            }
        };
        self.ui.selection = Some(0);
        self.ui.apercu = None;
        // arrivee : toute la nouvelle carte cadree
        self.cadrer();
        let vers = self.cam;
        // depart : l'ancienne carte, en reduit a l'endroit ou elle tombe (ta capitale),
        // cadree pour remplir l'ecran comme juste avant le dezoom
        let t = self.taille();
        let zone = vec2(screen_width() - PANNEAU_L, screen_height() - BARRE_H);
        let de = match &self.jeu.transition {
            Some(tr) => {
                let zoom = zone.min_element() * 0.92 / (tr.empreinte.etendue * tr.echelle * t);
                let (x, y) = (tr.centre_nouveau.0 * t, tr.centre_nouveau.1 * t);
                Camera2 { zoom, offset: vec2(zone.x / 2.0, BARRE_H + zone.y / 2.0) - vec2(x, y) * zoom }
            }
            None => vers,
        };
        self.cam = de;
        self.anim = Some(Anim { debut: get_time(), de, vers });
        self.msg(format!("Dezoom : bienvenue sur {} !", suivante.nom()));
    }

    /// Fait avancer l'animation de dezoom (zoom interpole en logarithme, adouci).
    fn animer(&mut self) {
        let Some(a) = &self.anim else { return };
        let k = ((get_time() - a.debut) / DUREE_DEZOOM).clamp(0.0, 1.0) as f32;
        // on garde l'ancienne carte un instant, puis on recule
        let k2 = ((k - PAUSE_DEZOOM) / (1.0 - PAUSE_DEZOOM)).clamp(0.0, 1.0);
        let e = k2 * k2 * (3.0 - 2.0 * k2);
        let zone = vec2(screen_width() - PANNEAU_L, screen_height() - BARRE_H);
        let centre_ecran = vec2(zone.x / 2.0, BARRE_H + zone.y / 2.0);
        let monde = |c: &Camera2| (centre_ecran - c.offset) / c.zoom;
        let zoom = (a.de.zoom.ln() + (a.vers.zoom.ln() - a.de.zoom.ln()) * e).exp();
        let centre = monde(&a.de).lerp(monde(&a.vers), e);
        self.cam = Camera2 { zoom, offset: centre_ecran - centre * zoom };
        if k >= 1.0 {
            self.cam = a.vers;
            self.anim = None;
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
        if self.ui.pause || self.jeu.gagne() || self.jeu.perdu() || self.anim.is_some() {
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

    /// Joue les sons de ce qui vient de se passer.
    fn sonoriser(&mut self) {
        let espace = self.jeu.echelle.spatiale();
        for ev in std::mem::take(&mut self.jeu.evenements) {
            son::jouer(match ev {
                Evenement::Envoi if espace => Son::EnvoiEspace,
                Evenement::Envoi => Son::Envoi,
                Evenement::Combat if espace => Son::CombatEspace,
                Evenement::Combat => Son::Combat,
                Evenement::Capture => Son::Capture,
                Evenement::Perte => Son::Perte,
                Evenement::Amelioration => Son::Amelioration,
                Evenement::Point => Son::Point,
                Evenement::Capitulation => Son::Victoire,
            });
        }
        let fin = self.jeu.gagne() || self.jeu.perdu();
        if fin && !self.fin_sonnee {
            son::jouer(if self.jeu.gagne() { Son::Victoire } else { Son::Defaite });
        }
        self.fin_sonnee = fin;
    }

    // ------------------------------------------------------------------- dessin
    fn dessiner(&mut self) {
        self.animer();
        let e = self.jeu.echelle;
        clear_background(theme(e).vide_bord);
        let temps = get_time() as f32;
        let t = self.taille();
        let z = self.cam.zoom;
        let r = t * z;
        let largeur = self.jeu.carte.largeur;

        // cases
        for c in self.jeu.carte.toutes_les_cases() {
            let (x, y) = c.centre(t);
            let p = self.cam.vers_ecran(x, y);
            if p.x < -r * 2.0 || p.y < -r * 2.0 || p.x > screen_width() + r * 2.0 || p.y > screen_height() + r * 2.0 {
                continue;
            }
            // ta capitale garde les couleurs de l'echelle d'avant (ton continent devient ta planete...)
            let dans_capitale = self.jeu.zone_capitale.is_some_and(|(z0, zr)| c.distance(z0) <= zr);
            let th = if dans_capitale { theme(e.precedente().unwrap_or(e)) } else { theme(e) };
            let terrain = self.jeu.carte.terrain(c);
            // route spatiale : un fin chemin sur le vide
            let route = e.spatiale() && !dans_capitale && self.jeu.routes.get((c.row * largeur + c.col) as usize).copied().unwrap_or(false);
            let h = rendu::hachage(c.col, c.row);
            let eau = terrain == Terrain::Ocean || route;
            if eau && !th.etoiles {
                // eau animee, claire et ecumante le long des cotes
                let mut cotes = [false; 6];
                for v in c.voisins() {
                    if self.jeu.carte.dans(v) && self.jeu.carte.terrain(v) != Terrain::Ocean {
                        let (vx, vy) = v.centre(t);
                        let a = (vy - y).atan2(vx - x).to_degrees().rem_euclid(360.0);
                        cotes[((a / 60.0).round() as usize) % 6] = true;
                    }
                }
                rendu::eau(p.x, p.y, r, th.vide, temps, cotes, h);
            } else if eau {
                draw_poly(p.x, p.y, 6, r, 30.0, th.vide);
            } else {
                let fond = if terrain == Terrain::Montagne { th.obstacle } else { th.terre };
                rendu::hex_relief(p.x, p.y, r, rendu::varier(fond, h));
                if r > 5.0 {
                    let bord = if terrain == Terrain::Montagne { th.obstacle_bord } else { th.terre_bord };
                    draw_poly_lines(p.x, p.y, 6, r, 30.0, (0.8 * z).max(0.5), rendu::alpha(bord, 0.45));
                }
            }
            let rc = if route { r * 0.5 } else { r };
            if route {
                rendu::hex_relief(p.x, p.y, rc, th.terre);
            }
            if terrain == Terrain::Ocean && th.etoiles {
                // quelques etoiles fixes dans le vide
                let hsh = (c.col as u32).wrapping_mul(73_856_093) ^ (c.row as u32).wrapping_mul(19_349_663);
                if hsh % 7 == 0 {
                    let (ox, oy) = (((hsh >> 8) % 100) as f32 / 100.0 - 0.5, ((hsh >> 16) % 100) as f32 / 100.0 - 0.5);
                    draw_circle(p.x + ox * r, p.y + oy * r, (r * 0.06).max(0.7), Color::new(1.0, 1.0, 1.0, 0.25 + (hsh % 5) as f32 * 0.1));
                }
            }
            // calque de nation : la couleur du proprietaire de la region, a 50 %
            if let Some(i) = self.jeu.region_de(c) {
                let proprio = self.jeu.villes[i].proprio;
                if proprio != Proprio::Neutre {
                    let col = couleur(&self.jeu, proprio);
                    draw_poly(p.x, p.y, 6, rc, 30.0, Color::new(col.r, col.g, col.b, self.ui.opacite_nation));
                }
            }
            if terrain == Terrain::Montagne && th.sommets {
                rendu::montagne(p.x, p.y, r, Color::new(0.50, 0.48, 0.47, 1.0), true);
            } else if terrain == Terrain::Plaine && th.sommets && !route && h % 4 == 0 && !self.jeu.villes.iter().any(|v| v.case == c) {
                rendu::arbres(p.x, p.y, r, h, Color::new(0.20, 0.50, 0.20, 1.0));
            }
        }

        // systeme solaire : les orbites des planetes autour du soleil
        if let Some(soleil) = self.jeu.etoile {
            let (sx, sy) = soleil.centre(t);
            let ps = self.cam.vers_ecran(sx, sy);
            let mut orbites: Vec<i32> = Vec::new();
            for v in &self.jeu.villes {
                let (vx, vy) = v.case.centre(t);
                let d = ((vx - sx).powi(2) + (vy - sy).powi(2)).sqrt() * z;
                if !orbites.iter().any(|o| (*o as f32 - d).abs() < r * 0.8) {
                    orbites.push(d as i32);
                    draw_circle_lines(ps.x, ps.y, d, (1.0 * z).max(0.6), Color::new(1.0, 0.9, 0.6, 0.16));
                }
            }
            draw_circle(ps.x, ps.y, r * 4.2, Color::new(1.0, 0.75, 0.2, 0.12));
        }

        self.dessiner_frontieres();

        // dezoom : l'ancienne carte par-dessus, a sa place dans ta capitale, qui s'efface en reculant
        let mut alpha = 0.0;
        if let (Some(a), Some(tr)) = (&self.anim, &self.jeu.transition) {
            let k = ((get_time() - a.debut) / DUREE_DEZOOM).clamp(0.0, 1.0) as f32;
            alpha = 1.0 - ((k - 0.35) / 0.5).clamp(0.0, 1.0);
            if alpha > 0.0 {
                let e = &tr.empreinte;
                let rr = r * tr.echelle;
                let col = couleur(&self.jeu, Proprio::Joueur);
                let ecran = |c: &Case| {
                    let (x, y) = e.vers_nouveau(c.centre(1.0), tr.centre_nouveau, tr.echelle);
                    self.cam.vers_ecran(x * t, y * t)
                };
                for c in e.carte.toutes_les_cases() {
                    let terrain = e.carte.terrain(c);
                    if terrain == Terrain::Ocean {
                        continue;
                    }
                    let p = ecran(&c);
                    let (fond, bord) = if terrain == Terrain::Montagne { (C_MONTAGNE, C_MONTAGNE_BORD) } else { (C_PLAINE, C_PLAINE_BORD) };
                    draw_poly(p.x, p.y, 6, rr, 30.0, Color::new(fond.r, fond.g, fond.b, alpha));
                    draw_poly(p.x, p.y, 6, rr, 30.0, Color::new(col.r, col.g, col.b, self.ui.opacite_nation * alpha));
                    if rr > 4.0 {
                        draw_poly_lines(p.x, p.y, 6, rr, 30.0, 1.0, Color::new(bord.r, bord.g, bord.b, alpha * 0.8));
                    }
                }
                for v in &e.lieux {
                    let p = ecran(v);
                    draw_circle(p.x, p.y, (rr * 0.75).max(2.0), Color::new(0.95, 0.95, 0.9, alpha));
                    draw_circle(p.x, p.y, (rr * 0.6).max(1.5), Color::new(col.r, col.g, col.b, alpha));
                }
            }
        }

        // souvenirs : tes lieux de l'echelle d'avant, en petits points sur ta capitale
        for c in &self.jeu.souvenirs {
            let Some(i) = self.jeu.region_de(*c) else { continue };
            let (x, y) = c.centre(t);
            let p = self.cam.vers_ecran(x, y);
            let col = couleur(&self.jeu, self.jeu.villes[i].proprio);
            let a = 1.0 - alpha; // ils apparaissent quand l'ancienne carte s'efface
            draw_circle(p.x, p.y, (r * 0.40).max(3.5), Color::new(0.95, 0.95, 0.9, 0.95 * a));
            draw_circle(p.x, p.y, (r * 0.32).max(2.6), Color::new(0.08, 0.08, 0.1, a));
            draw_circle(p.x, p.y, (r * 0.24).max(2.0), Color::new(col.r, col.g, col.b, a));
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
            let col_a = couleur(&self.jeu, a.proprio);
            self.dessiner_chemin(&a.chemin, seg, Color::new(col_a.r, col_a.g, col_a.b, 0.45), 2.0);
            let (x0, y0) = a.chemin[seg].centre(t);
            let (x1, y1) = a.chemin.get(seg + 1).copied().unwrap_or(a.chemin[seg]).centre(t);
            let p = self.cam.vers_ecran(x0 + (x1 - x0) * frac, y0 + (y1 - y0) * frac);
            let s = (r * 0.34).max(5.0);
            let pas = (temps * 9.0 + a.soldats as f32).sin() * s * 0.12; // petit balancement de marche
            rendu::armee(p.x, p.y + pas, s, col_a, vec2(x1 - x0, y1 - y0), e.spatiale());
            rendu::pastille(&fmt_n(a.soldats), p.x, p.y - s - 12.0, 15.0, Color::new(0.05, 0.05, 0.08, 0.85), WHITE);
        }

        // villes
        for (i, v) in self.jeu.villes.iter().enumerate() {
            let (x, y) = v.case.centre(t);
            let p = self.cam.vers_ecran(x, y);
            let col = couleur(&self.jeu, v.proprio);
            let rv = (r * 0.8).max(11.0);
            let s = (r * 0.85).max(13.0);
            // la ville occupe tout son hexagone (case infranchissable pour les armees)
            if e.spatiale() {
                draw_poly(p.x, p.y, 6, r, 30.0, rendu::alpha(col, 0.18));
            } else {
                rendu::hex_relief(p.x, p.y, r.max(s * 1.05), rendu::melanger(Color::new(0.45, 0.42, 0.36, 1.0), col, 0.6));
            }
            // selection : anneau qui pulse ; survol : anneau doux
            let pulse = (temps * 4.0).sin() * 0.5 + 0.5;
            if Some(i) == self.ui.selection {
                draw_poly_lines(p.x, p.y, 6, r + 2.0 + pulse * 3.0, 30.0, 3.0, Color::new(1.0, 1.0, 1.0, 0.6 + 0.4 * pulse));
            } else if Some(i) == self.ui.survol {
                draw_poly_lines(p.x, p.y, 6, r + 2.0, 30.0, 2.5, Color::new(1.0, 0.95, 0.6, 0.85));
            }
            if e.spatiale() {
                rendu::astre(p.x, p.y, s * 0.8, col, v.level, temps);
            } else {
                rendu::chateau(p.x, p.y - s * 0.15, s, col, v.level);
            }
            rendu::badge_niveau(p.x + s * 0.8, p.y + s * 0.5, (s * 0.36).max(7.5), v.level, col);
            rendu::pastille(&fmt_n(v.soldats), p.x, p.y + rv.max(s) + 10.0, 16.0, Color::new(0.05, 0.05, 0.08, 0.8), WHITE);
            if z > 0.8 || self.jeu.echelle != Echelle::Ile || Some(i) == self.ui.survol || Some(i) == self.ui.selection {
                texte_centre(&v.nom, p.x, p.y - rv.max(s * 1.1) - 10.0, 15.0, Color::new(1.0, 1.0, 1.0, 0.9));
            }
        }

        // combats : etincelles, et une onde quand une ville change de main
        for imp in std::mem::take(&mut self.jeu.impacts) {
            let v = &self.jeu.villes[imp.ville];
            let (x, y) = v.case.centre(t);
            let col = couleur(&self.jeu, v.proprio);
            self.effets.combat(vec2(x, y), col, imp.capture, t / 18.0);
        }
        self.effets.avancer(get_frame_time().min(0.1));
        let cam = self.cam;
        self.effets.dessiner(|w| cam.vers_ecran(w.x, w.y), z);

        rendu::vignette(0.0, BARRE_H, screen_width() - PANNEAU_L, screen_height() - BARRE_H, 0.45);

        self.dessiner_barre();
        self.dessiner_panneau();
        self.dessiner_rapports();
    }

    /// Frontieres : un trait fin entre deux regions, un trait epais entre deux nations.
    fn dessiner_frontieres(&self) {
        let t = self.taille();
        let z = self.cam.zoom;
        let r = t * z;
        for c in self.jeu.carte.toutes_les_cases() {
            let Some(i) = self.jeu.region_de(c) else { continue };
            let (x, y) = c.centre(t);
            let p = self.cam.vers_ecran(x, y);
            if p.x < -r * 2.0 || p.y < -r * 2.0 || p.x > screen_width() + r * 2.0 || p.y > screen_height() + r * 2.0 {
                continue;
            }
            for v in c.voisins() {
                // chaque bord une seule fois
                if (v.row, v.col) < (c.row, c.col) {
                    continue;
                }
                let Some(k) = self.jeu.region_de(v) else { continue };
                if k == i {
                    continue;
                }
                let (vx, vy) = v.centre(t);
                let q = self.cam.vers_ecran(vx, vy);
                // le bord commun : au milieu des deux centres, perpendiculaire, longueur = rayon
                let milieu = (p + q) / 2.0;
                let dir = (q - p).normalize_or_zero();
                let perp = vec2(-dir.y, dir.x) * r / 2.0;
                let (a, b) = (milieu - perp, milieu + perp);
                let nation = self.jeu.villes[i].proprio != self.jeu.villes[k].proprio;
                let (col, ep) = if nation { (C_FRONTIERE_NATION, (3.0 * z).max(1.5)) } else { (C_FRONTIERE_REGION, (1.5 * z).max(0.8)) };
                draw_line(a.x, a.y, b.x, b.y, ep, col);
            }
        }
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
        rendu::degrade(0.0, 0.0, screen_width(), BARRE_H, Color::new(0.12, 0.13, 0.18, 0.97), Color::new(0.06, 0.07, 0.09, 0.97));
        draw_line(0.0, BARRE_H, screen_width(), BARRE_H, 1.5, rendu::alpha(C_ACCENT, 0.45));
        let j = &self.jeu;
        let (pu, pg) = j.prod_totale();
        let soldats: f64 = j.villes.iter().filter(|v| v.proprio == Proprio::Joueur).map(|v| v.soldats).sum();
        let txt = format!(
            "{}   Or {} (+{}/s)   Soldats {} (+{}/s)   {} {}/{}   {}   x{}{}   FPS {}",
            j.echelle.titre(),
            fmt_n(j.or),
            fmt_n(pg),
            fmt_n(soldats),
            fmt_n(pu),
            j.echelle.lieux(),
            j.nb_villes_joueur(),
            j.villes.len(),
            format_temps(j.temps_total),
            self.ui.vitesse,
            if self.ui.pause { " PAUSE" } else { "" },
            get_fps(),
        );
        rendu::ecrire(&txt, 12.0, 24.0, 19.0, WHITE);
        // une pastille par IA : nombre de villes (X = eliminee)
        let mut x = 12.0 + rendu::mesurer(&txt, 19.0).width + 26.0;
        for id in 0..j.nb_ia {
            let t = if j.ia_eliminees[id] { "X".to_string() } else { j.nb_villes(Proprio::Ia(id)).to_string() };
            let c = couleur(j, Proprio::Ia(id));
            draw_circle(x + 6.0, 18.0, 7.0, c);
            rendu::ecrire(&t, x + 17.0, 24.0, 19.0, c);
            x += 17.0 + rendu::mesurer(&t, 19.0).width + 10.0;
        }
    }

    fn dessiner_panneau(&mut self) {
        let x0 = screen_width() - PANNEAU_L;
        rendu::degrade(x0, BARRE_H, PANNEAU_L, screen_height() - BARRE_H, Color::new(0.10, 0.11, 0.15, 0.96), Color::new(0.05, 0.06, 0.08, 0.98));
        draw_line(x0, BARRE_H, x0, screen_height(), 2.0, rendu::alpha(C_ACCENT, 0.55));
        let mut y = BARRE_H + 28.0;
        let x = x0 + 16.0;
        let ligne = |txt: &str, y: &mut f32, taille: f32, col: Color| {
            rendu::ecrire(txt, x, *y, taille, col);
            *y += taille + 4.0;
        };

        rendu::ecrire_style("DOMINATION HEXSCALE", x, y, 19.0, C_ACCENT, Style::Titre);
        y += 26.0;
        let e = self.jeu.echelle;
        let echelle = if e == Echelle::Ile {
            format!("Echelle 1 : {}", e.nom())
        } else {
            format!("Echelle {} : {} (x{})", e.numero(), e.nom(), fmt_n(self.jeu.mult))
        };
        ligne(&echelle, &mut y, 16.0, LIGHTGRAY);

        // ville survolee ou selectionnee
        let focus = self.ui.survol.or(self.ui.selection);
        if let Some(i) = focus {
            let v = &self.jeu.villes[i];
            let s = self.jeu.cfg.niveau(v.level);
            let proprio = match v.proprio {
                Proprio::Joueur => "Toi".to_string(),
                Proprio::Ia(id) => self.jeu.nom_ia(id),
                Proprio::Neutre => "Neutre".to_string(),
            };
            ligne(&v.nom, &mut y, 22.0, WHITE);
            ligne(&format!("Proprietaire : {proprio}"), &mut y, 18.0, LIGHTGRAY);
            ligne(&format!("Niveau : {} / {}", v.level, self.jeu.niveau_max(v.proprio).max(v.level)), &mut y, 18.0, LIGHTGRAY);
            ligne(&format!("Soldats : {}", fmt_n(v.soldats)), &mut y, 18.0, LIGHTGRAY);
            ligne(&format!("Rempart : +{}%  (defense {})", s.rempart, fmt_n(v.soldats * s.multiplicateur_defense())), &mut y, 18.0, LIGHTGRAY);
            let m = self.jeu.mult;
            ligne(&format!("Prod/s : {} soldats, {} or", fmt_n(s.prod_unite * m), fmt_n(s.prod_gold * m)), &mut y, 18.0, LIGHTGRAY);
            if let Some(a) = &self.jeu.liaisons {
                let e = self.jeu.echelle;
                let txt = if e == Echelle::Archipel {
                    format!("Ponts : {} / 6", a.nb(i))
                } else if e.spatiale() {
                    format!("Routes : {} / 6", a.nb(i))
                } else {
                    format!("Territoires voisins : {}", a.nb(i))
                };
                ligne(&txt, &mut y, 18.0, LIGHTGRAY);
            }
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
                    ligne(&format!("Renfort : {} soldats", fmt_n(n)), &mut y, 18.0, LIGHTGRAY);
                } else {
                    let def = cible.soldats * self.jeu.cfg.niveau(cible.level).multiplicateur_defense();
                    let att = n * (1.0 + self.jeu.bonus_degats());
                    ligne(&format!("Attaque {} vs defense {}", fmt_n(att), fmt_n(def)), &mut y, 18.0, LIGHTGRAY);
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
            rendu::ecrire(&format!("{nom} : +{val}%  / {}%", self.jeu.cfg.commandant.bonus_max), x, y + 19.0, 18.0, LIGHTGRAY);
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
                Some(c) => format!("Ameliorer niv {} ({} or) [U]", self.jeu.villes[s].level + 1, fmt_n(c)),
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
            "M : menu   F1 : test (tout prendre)",
            "ZQSD / WASD / fleches : deplacer",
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
                rendu::ecrire(&r.texte, 18.0, screen_height() - h + 12.0 + k as f32 * 22.0, 17.0, col);
            }
        }
        if let Some((m, fin)) = &self.ui.message {
            if get_time() < *fin {
                let dims = rendu::mesurer(m, 22.0);
                let cx = (screen_width() - PANNEAU_L) / 2.0;
                draw_rectangle(cx - dims.width / 2.0 - 12.0, BARRE_H + 10.0, dims.width + 24.0, 34.0, C_UI);
                rendu::ecrire(m, cx - dims.width / 2.0, BARRE_H + 33.0, 22.0, WHITE);
            }
        }
        if self.jeu.gagne() {
            let cx = (screen_width() - PANNEAU_L) / 2.0;
            let cy = screen_height() / 2.0;
            let e = self.jeu.echelle;
            rendu::rect_arrondi(cx - 330.0, cy - 95.0, 660.0, 200.0, 14.0, Color::new(0.05, 0.06, 0.09, 0.92));
            rendu::rect_arrondi_contour(cx - 330.0, cy - 95.0, 660.0, 200.0, 14.0, 2.0, C_ACCENT);
            rendu::titre_lumineux(e.victoire(), cx, cy - 15.0, 34.0, C_ACCENT);
            rendu::texte_centre_style("Domination HexScale - un jeu de Zaithan", cx, cy + 82.0, 15.0, Color::new(0.7, 0.7, 0.75, 0.9), Style::Normal);
            if self.jeu.capitulation_a.is_some() {
                texte_centre(&format!("Tu tenais {} % des lieux : les derniers ont capitule", self.jeu.cfg.jeu.capitulation_pct.round()), cx, cy - 62.0, 20.0, WHITE);
            }
            match e.suivante() {
                Some(s) => texte_centre(&format!("ENTREE : dezoomer vers {}", s.nom()), cx, cy + 18.0, 24.0, YELLOW),
                None => texte_centre("Tu as conquis l'univers. Fin de la demo !", cx, cy + 18.0, 22.0, YELLOW),
            }
            texte_centre(&format!("Temps : {}  -  N : rejouer   M : menu", format_temps(self.jeu.temps_total)), cx, cy + 45.0, 20.0, WHITE);
        } else if self.jeu.perdu() {
            let cx = (screen_width() - PANNEAU_L) / 2.0;
            let cy = screen_height() / 2.0;
            rendu::rect_arrondi(cx - 280.0, cy - 65.0, 560.0, 130.0, 14.0, Color::new(0.05, 0.06, 0.09, 0.92));
            rendu::rect_arrondi_contour(cx - 280.0, cy - 65.0, 560.0, 130.0, 14.0, 2.0, C_DEFAITE);
            rendu::titre_lumineux("TU AS PERDU", cx, cy - 5.0, 36.0, C_DEFAITE);
            texte_centre("N : rejouer   M : menu", cx, cy + 30.0, 20.0, WHITE);
        }
    }
}

/// Couleur d'une teinte de la palette des nations.
fn teinte(i: usize) -> Color {
    let [r, g, b] = PALETTE[i.min(PALETTE.len() - 1)].rgb;
    Color::new(r, g, b, 1.0)
}

/// Couleur de nation d'un proprietaire (joueur : choisie dans Settings ; IA : differente du joueur).
fn couleur(j: &Jeu, p: Proprio) -> Color {
    match p {
        Proprio::Joueur => teinte(j.couleur_joueur),
        Proprio::Ia(id) => j.couleurs_ia.get(id).map(|&c| teinte(c)).unwrap_or(C_NEUTRE),
        Proprio::Neutre => C_NEUTRE,
    }
}

fn texte_centre(txt: &str, x: f32, y: f32, taille: f32, col: Color) {
    rendu::texte_centre_style(txt, x, y, taille, col, Style::Normal);
}

fn bouton(x: f32, y: f32, w: f32, h: f32, txt: &str, actif: bool) -> bool {
    bouton_taille(x, y, w, h, txt, actif, 18.0)
}

fn bouton_taille(x: f32, y: f32, w: f32, h: f32, txt: &str, actif: bool, taille: f32) -> bool {
    let m = Vec2::from(mouse_position());
    let survol = m.x >= x && m.x <= x + w && m.y >= y && m.y <= y + h;
    let fond = if actif {
        C_ACCENT
    } else if survol {
        Color::new(0.24, 0.27, 0.34, 1.0)
    } else {
        Color::new(0.15, 0.17, 0.22, 1.0)
    };
    let rayon = (h * 0.28).min(10.0);
    rendu::rect_arrondi(x, y + 2.0, w, h, rayon, Color::new(0.0, 0.0, 0.0, 0.35));
    rendu::rect_arrondi(x, y, w, h, rayon, fond);
    rendu::rect_arrondi(x + 2.0, y + 2.0, w - 4.0, h * 0.45, rayon * 0.8, Color::new(1.0, 1.0, 1.0, if actif { 0.18 } else { 0.05 }));
    let bord = if survol || actif { rendu::eclaircir(C_ACCENT, 0.3) } else { Color::new(0.38, 0.40, 0.46, 1.0) };
    rendu::rect_arrondi_contour(x, y, w, h, rayon, 1.3, bord);
    let d = rendu::mesurer_style(txt, taille, Style::Gras);
    let col = if actif { Color::new(0.08, 0.06, 0.03, 1.0) } else { WHITE };
    rendu::ecrire_style(txt, x + (w - d.width) / 2.0, y + h / 2.0 + d.offset_y / 2.0 - 1.0, taille, col, Style::Gras);
    let clic = survol && is_mouse_button_pressed(MouseButton::Left);
    if clic {
        son::jouer(Son::Clic);
    }
    clic
}

/// Nombres lisibles : 950, 12.5k, 3.2M.
fn fmt_n(x: f64) -> String {
    let x = x.floor();
    const UNITES: [(f64, &str); 6] = [(1e21, "Z"), (1e18, "E"), (1e15, "P"), (1e12, "T"), (1e9, "G"), (1e6, "M")];
    if x.abs() >= 1e24 {
        return format!("{x:.1e}");
    }
    if let Some((u, nom)) = UNITES.iter().find(|(u, _)| x.abs() >= *u) {
        format!("{:.1}{nom}", x / u)
    } else if x.abs() >= 1e4 {
        format!("{:.1}k", x / 1e3)
    } else {
        format!("{}", x as i64)
    }
}

/// Ajoute une ligne au journal (`config/journal.txt`, a cote de l'exe).
pub fn journal(ligne: &str) {
    use std::io::Write as _;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(config::dossier_config().join("journal.txt")) {
        let _ = writeln!(f, "[{:.1} s] {ligne}", get_time());
    }
}

thread_local! {
    static TAPES: std::cell::RefCell<Vec<char>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Vrai si le caractere `c` vient d'etre tape. Les commandes en lettres passent par le
/// caractere tape et pas par la position de la touche : M marche en AZERTY comme en QWERTY.
fn touche(c: char) -> bool {
    TAPES.with(|t| t.borrow().contains(&c))
}

/// Chiffre 1 a 4 du haut du clavier : par la position de la touche (meme place en AZERTY et
/// QWERTY), par le caractere (& e " ' en AZERTY sans Maj, ou le chiffre) ou par le pave numerique.
fn chiffre(n: usize) -> bool {
    const TOUCHES: [KeyCode; 4] = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4];
    const PAVE: [KeyCode; 4] = [KeyCode::Kp1, KeyCode::Kp2, KeyCode::Kp3, KeyCode::Kp4];
    const AZERTY: [char; 4] = ['&', 'é', '"', '\''];
    let Some(i) = n.checked_sub(1).filter(|i| *i < 4) else { return false };
    is_key_pressed(TOUCHES[i]) || is_key_pressed(PAVE[i]) || touche(char::from_digit(n as u32, 10).unwrap()) || touche(AZERTY[i])
}

/// Couleurs du terrain d'une echelle.
struct Theme {
    vide: Color,
    vide_bord: Color,
    terre: Color,
    terre_bord: Color,
    obstacle: Color,
    obstacle_bord: Color,
    /// petits sommets enneiges sur les montagnes
    sommets: bool,
    /// etoiles dans le vide
    etoiles: bool,
}

fn theme(e: Echelle) -> Theme {
    let c = |r: f32, g: f32, b: f32| Color::new(r, g, b, 1.0);
    let espace = |terre: Color, terre_bord: Color, obstacle: Color, obstacle_bord: Color, fond: f32| Theme {
        vide: c(0.02 + fond, 0.03 + fond, 0.08 + fond),
        vide_bord: c(0.035 + fond, 0.045 + fond, 0.10 + fond),
        terre,
        terre_bord,
        obstacle,
        obstacle_bord,
        sommets: false,
        etoiles: true,
    };
    match e {
        Echelle::Ile | Echelle::Archipel | Echelle::Continent => Theme {
            vide: C_OCEAN,
            vide_bord: C_OCEAN_BORD,
            terre: C_PLAINE,
            terre_bord: C_PLAINE_BORD,
            obstacle: C_MONTAGNE,
            obstacle_bord: C_MONTAGNE_BORD,
            sommets: true,
            etoiles: false,
        },
        // planetes rocheuses, soleil
        Echelle::Systeme => espace(c(0.58, 0.55, 0.66), c(0.47, 0.44, 0.55), c(1.0, 0.80, 0.28), c(1.0, 0.62, 0.15), 0.01),
        // etoiles bleutees, nebuleuses violettes
        Echelle::Secteur => espace(c(0.62, 0.70, 0.92), c(0.50, 0.58, 0.80), c(0.46, 0.22, 0.56), c(0.56, 0.30, 0.66), 0.0),
        // poussiere d'etoiles, noyau galactique
        Echelle::Galaxie => espace(c(0.80, 0.70, 0.94), c(0.66, 0.57, 0.80), c(1.0, 0.93, 0.72), c(1.0, 0.82, 0.52), 0.0),
        // galaxies lointaines
        Echelle::Univers => espace(c(0.58, 0.78, 0.98), c(0.46, 0.64, 0.84), c(0.30, 0.20, 0.42), c(0.38, 0.26, 0.50), -0.01),
    }
}

fn format_temps(s: f64) -> String {
    let s = s.max(0.0) as u64;
    format!("{:02}:{:02}", s / 60, s % 60)
}

// =====================================================================
//  Menus : principal (Jouer / Settings / Quitter), choix des IA, reglages
// =====================================================================

#[derive(Clone, Copy, PartialEq, Debug)]
enum Ecran {
    Menu,
    ChoixIa,
    Reglages,
    Jeu,
}

struct App {
    ecran: Ecran,
    reglages: Reglages,
    partie: Option<Etat>,
    quitter: bool,
    message: Option<(String, f64)>,
    decor: Vec<(Vec2, Color)>,
}

impl App {
    fn nouveau() -> App {
        // decor du menu : un champ d'hexagones aux couleurs de la carte
        let mut alea = alea::Alea::new(12345);
        let mut decor = Vec::new();
        let t = 26.0;
        for row in 0..30 {
            for col in 0..40 {
                let (x, y) = Case::new(col, row).centre(t);
                let n = alea.f32();
                let c = if n < 0.55 {
                    C_OCEAN
                } else if n < 0.9 {
                    C_PLAINE
                } else {
                    C_MONTAGNE
                };
                decor.push((vec2(x, y), c));
            }
        }
        App { ecran: Ecran::Menu, reglages: Reglages::charger(), partie: None, quitter: false, message: None, decor }
    }

    fn msg(&mut self, s: impl Into<String>) {
        self.message = Some((s.into(), get_time() + 2.5));
    }

    fn lancer_partie(&mut self) {
        let (mut cfg, infos) = Config::charger();
        self.reglages.appliquer(&mut cfg);
        let _ = self.reglages.enregistrer(); // retient le nombre d'IA choisi
        self.partie = Some(Etat::nouveau(cfg, infos, self.reglages.nb_ia, self.reglages.couleur_nation));
        self.ecran = Ecran::Jeu;
    }

    fn fond(&self) {
        clear_background(C_OCEAN_BORD);
        let temps = get_time() as f32;
        // la carte derive lentement
        let decal = vec2((temps * 6.0) % (26.0 * 3f32.sqrt() * 2.0), 0.0);
        for (p, c) in &self.decor {
            let q = *p - decal;
            if *c == C_OCEAN {
                let onde = (temps * 0.8 + q.x * 0.02 + q.y * 0.03).sin() * 0.04;
                draw_poly(q.x, q.y, 6, 26.0, 30.0, rendu::eclaircir(C_OCEAN, 0.05 + onde));
            } else {
                rendu::hex_relief(q.x, q.y, 26.0, rendu::varier(*c, rendu::hachage(p.x as i32, p.y as i32)));
                if *c == C_MONTAGNE {
                    rendu::montagne(q.x, q.y, 26.0, Color::new(0.5, 0.48, 0.47, 1.0), true);
                }
            }
        }
        rendu::degrade(0.0, 0.0, screen_width(), screen_height(), Color::new(0.02, 0.03, 0.07, 0.55), Color::new(0.02, 0.03, 0.06, 0.88));
        rendu::vignette(0.0, 0.0, screen_width(), screen_height(), 0.7);
    }

    /// Signature en bas de chaque menu.
    fn signature(&self) {
        let cx = screen_width() / 2.0;
        rendu::texte_centre_style("un jeu de", cx, screen_height() - 52.0, 16.0, Color::new(0.75, 0.75, 0.8, 0.8), Style::Normal);
        rendu::texte_centre_style("Zaithan", cx, screen_height() - 22.0, 30.0, C_ACCENT, Style::Titre);
    }

    fn titre(&self, txt: &str, y: f32) {
        rendu::titre_lumineux(txt, screen_width() / 2.0, y, 64.0, C_ACCENT);
    }

    fn afficher_message(&self) {
        if let Some((m, fin)) = &self.message {
            if get_time() < *fin {
                texte_centre(m, screen_width() / 2.0, screen_height() - 40.0, 22.0, YELLOW);
            }
        }
    }

    fn ecran_menu(&mut self) {
        self.fond();
        let cx = screen_width() / 2.0;
        self.titre("DOMINATION HEXSCALE", 210.0);
        texte_centre("De l'ile a l'univers : conquiers chaque echelle", cx, 262.0, 26.0, Color::new(0.85, 0.87, 0.92, 1.0));
        let (w, h) = (340.0, 62.0);
        let x = cx - w / 2.0;
        let mut y = 330.0;
        if self.partie.is_some() {
            if bouton_taille(x, y, w, h, "Reprendre", true, 30.0) || is_key_pressed(KeyCode::Escape) {
                self.ecran = Ecran::Jeu;
            }
            y += h + 18.0;
        }
        if bouton_taille(x, y, w, h, "Jouer", self.partie.is_none(), 30.0) || is_key_pressed(KeyCode::Enter) {
            self.ecran = Ecran::ChoixIa;
        }
        y += h + 18.0;
        if bouton_taille(x, y, w, h, "Settings", false, 30.0) {
            self.ecran = Ecran::Reglages;
        }
        y += h + 18.0;
        if bouton_taille(x, y, w, h, "Quitter", false, 30.0) {
            self.quitter = true;
        }
        self.signature();
    }

    fn ecran_choix_ia(&mut self) {
        self.fond();
        let cx = screen_width() / 2.0;
        self.titre("JOUER", 180.0);
        texte_centre("Contre combien d'IA ?", cx, 250.0, 32.0, WHITE);
        let (w, esp) = (110.0, 24.0);
        let nb = CHOIX_IA.len();
        let x0 = cx - (nb as f32 * w + (nb - 1) as f32 * esp) / 2.0;
        for (k, &n) in CHOIX_IA.iter().enumerate() {
            let x = x0 + k as f32 * (w + esp);
            if bouton_taille(x, 285.0, w, w, &n.to_string(), self.reglages.nb_ia == n, 54.0) || chiffre(k + 1) {
                self.reglages.nb_ia = n;
            }
        }
        // les adversaires choisis (plus serres quand il y en a beaucoup)
        let n = self.reglages.nb_ia;
        let larg = (1200.0 / n as f32).min(170.0);
        let taille_nom = if n > 5 { 17.0 } else { 22.0 };
        let x0 = cx - n as f32 * larg / 2.0;
        let couleurs = couleurs_ia(self.reglages.couleur_nation, n);
        for id in 0..n {
            let x = x0 + id as f32 * larg + larg / 2.0;
            let c = teinte(couleurs[id]);
            draw_circle(x, 450.0, 22.0, Color::new(0.1, 0.1, 0.1, 1.0));
            draw_circle(x, 450.0, 19.0, c);
            texte_centre(&nom_couleur_ia(&couleurs, id), x, 495.0, taille_nom, c);
        }
        texte_centre("Chacun pour soi : les IA t'attaquent ET s'attaquent entre elles.", cx, 550.0, 22.0, LIGHTGRAY);
        let (tl, _, _) = TAILLES[self.reglages.taille];
        texte_centre(
            &format!("Ile {} - {} villes - IA {}", tl.to_lowercase(), self.reglages.villes_total, VITESSES_IA[self.reglages.vitesse_ia].0.to_lowercase()),
            cx,
            580.0,
            18.0,
            GRAY,
        );
        let (bw, bh) = (300.0, 58.0);
        if bouton_taille(cx - bw - 12.0, 630.0, bw, bh, "Retour", false, 26.0) || is_key_pressed(KeyCode::Escape) {
            self.ecran = Ecran::Menu;
        }
        if bouton_taille(cx + 12.0, 630.0, bw, bh, "Lancer la partie", true, 26.0) || is_key_pressed(KeyCode::Enter) {
            self.lancer_partie();
        }
    }

    fn ecran_reglages(&mut self) {
        self.fond();
        let cx = screen_width() / 2.0;
        self.titre("SETTINGS", 140.0);
        let r = self.reglages.clone();
        let lignes: [(&str, String); 8] = [
            ("Villes sur l'ile", r.villes_total.to_string()),
            ("Montagnes", format!("{} %", r.montagnes_pct)),
            ("Taille de l'ile", TAILLES[r.taille].0.to_string()),
            ("Vitesse des IA", VITESSES_IA[r.vitesse_ia].0.to_string()),
            ("Attaques max par IA", r.attaques_max_ia.to_string()),
            ("Affichage (F11)", if r.plein_ecran { "Plein ecran" } else { "Fenetre" }.to_string()),
            ("Couleur de ta nation", PALETTE[r.couleur_nation].nom.to_string()),
            ("Volume des sons", if r.volume == 0 { "Muet".to_string() } else { format!("{} %", r.volume) }),
        ];
        let (x, w) = (cx - 330.0, 660.0);
        let mut y = 190.0;
        for (k, (label, valeur)) in lignes.iter().enumerate() {
            draw_rectangle(x, y, w, 46.0, Color::new(0.1, 0.11, 0.15, 0.9));
            rendu::ecrire(label, x + 20.0, y + 31.0, 26.0, WHITE);
            let col_valeur = if k == 6 { teinte(r.couleur_nation) } else { C_ACCENT };
            texte_centre(valeur, x + w - 200.0, y + 32.0, 26.0, col_valeur);
            let moins = bouton_taille(x + w - 130.0, y + 4.0, 50.0, 38.0, "-", false, 28.0);
            let plus = bouton_taille(x + w - 70.0, y + 4.0, 50.0, 38.0, "+", false, 28.0);
            let d: i32 = if plus { 1 } else if moins { -1 } else { 0 };
            if d != 0 {
                let g = &mut self.reglages;
                match k {
                    0 => g.villes_total = (g.villes_total as i32 + 5 * d).max(15) as usize,
                    1 => g.montagnes_pct = (g.montagnes_pct as i32 + 2 * d).max(0) as u32,
                    2 => g.taille = (g.taille as i32 + d).max(0) as usize,
                    3 => g.vitesse_ia = (g.vitesse_ia as i32 + d).max(0) as usize,
                    4 => g.attaques_max_ia = (g.attaques_max_ia as i32 + d).max(1) as usize,
                    6 => g.couleur_nation = (g.couleur_nation as i32 + d).rem_euclid(PALETTE.len() as i32) as usize,
                    7 => g.volume = (g.volume as i32 + 10 * d).clamp(0, 100) as u32,
                    _ => {
                        g.plein_ecran = !g.plein_ecran;
                        set_fullscreen(g.plein_ecran);
                    }
                }
                self.reglages = self.reglages.clone().borne();
                self.enregistrer_reglages(false);
            }
            y += 50.0;
        }
        self.charte_graphique(cx, y + 50.0);
        y += 150.0;
        texte_centre("Enregistre automatiquement. La carte et les IA changent a la prochaine partie.", cx, y + 24.0, 20.0, LIGHTGRAY);
        let (bw, bh) = (300.0, 58.0);
        y += 50.0;
        if bouton_taille(cx - bw - 12.0, y, bw, bh, "Valeurs par defaut", false, 24.0) {
            let (nb_ia, plein_ecran) = (self.reglages.nb_ia, self.reglages.plein_ecran);
            self.reglages = Reglages { nb_ia, plein_ecran, ..Reglages::default() };
            self.enregistrer_reglages(false);
        }
        if bouton_taille(cx + 12.0, y, bw, bh, "Retour", true, 24.0) || is_key_pressed(KeyCode::Escape) {
            self.enregistrer_reglages(true);
            self.ecran = Ecran::Menu;
        }
    }

    /// Charte graphique : la couleur de nation choisie, de 0 % a 100 % de transparence
    /// (de 10 en 10), posee sur une plaine comme en jeu. Clic sur un hexagone = transparence
    /// du calque de nation en jeu (entoure de blanc), enregistree.
    fn charte_graphique(&mut self, cx: f32, y: f32) {
        let col = teinte(self.reglages.couleur_nation);
        let choisie = self.reglages.transparence_nation;
        texte_centre(
            &format!("Transparence du calque : clique un hexagone (choisi : {choisie} %)"),
            cx,
            y - 22.0,
            20.0,
            WHITE,
        );
        let r = 26.0;
        let pas = r * 3f32.sqrt() + 6.0;
        let n = 11;
        let x0 = cx - pas * (n - 1) as f32 / 2.0;
        for k in 0..n {
            let transparence = k as f32 * 0.1;
            let (x, yc) = (x0 + k as f32 * pas, y + r);
            draw_poly(x, yc, 6, r, 30.0, C_PLAINE);
            draw_poly(x, yc, 6, r, 30.0, Color::new(col.r, col.g, col.b, 1.0 - transparence));
            let en_jeu = k as u32 * 10 == choisie;
            let survol = Vec2::from(mouse_position()).distance(vec2(x, yc)) < r * 0.9;
            if survol && is_mouse_button_pressed(MouseButton::Left) {
                self.reglages.transparence_nation = k as u32 * 10;
                self.enregistrer_reglages(false);
            }
            if survol && !en_jeu {
                draw_poly_lines(x, yc, 6, r + 3.0, 30.0, 2.0, Color::new(1.0, 1.0, 0.6, 0.8));
            }
            let (bord, ep) = if en_jeu { (WHITE, 3.0) } else { (C_PLAINE_BORD, 1.5) };
            draw_poly_lines(x, yc, 6, r, 30.0, ep, bord);
            texte_centre(&format!("{}%", k * 10), x, yc + r + 20.0, 17.0, if en_jeu { WHITE } else { LIGHTGRAY });
        }
    }

    /// Enregistre les reglages dans config/reglages.toml (a chaque changement).
    fn enregistrer_reglages(&mut self, annoncer: bool) {
        match self.reglages.enregistrer() {
            Ok(()) if annoncer => self.msg("Reglages enregistres"),
            Ok(()) => {}
            Err(e) => self.msg(format!("Impossible d'enregistrer : {e}")),
        }
    }

    /// F11, partout : bascule plein ecran / fenetre et retient le choix.
    fn basculer_plein_ecran(&mut self) {
        self.reglages.plein_ecran = !self.reglages.plein_ecran;
        set_fullscreen(self.reglages.plein_ecran);
        self.enregistrer_reglages(false);
    }

    /// Une image : entrees + logique + dessin de l'ecran courant.
    fn frame(&mut self) {
        // les caracteres tapes cette image (suivent la disposition du clavier : AZERTY, QWERTY...)
        let tapes: Vec<char> = std::iter::from_fn(get_char_pressed).flat_map(|c| c.to_lowercase()).collect();
        TAPES.with(|t| *t.borrow_mut() = tapes);
        son::regler_volume(self.reglages.volume as f32 / 100.0);
        if is_key_pressed(KeyCode::F11) {
            self.basculer_plein_ecran();
        }
        match self.ecran {
            Ecran::Menu => self.ecran_menu(),
            Ecran::ChoixIa => self.ecran_choix_ia(),
            Ecran::Reglages => self.ecran_reglages(),
            Ecran::Jeu => {
                let Some(etat) = self.partie.as_mut() else {
                    self.ecran = Ecran::Menu;
                    return;
                };
                etat.ui.opacite_nation = self.reglages.opacite_nation();
                etat.entrees();
                etat.simuler();
                etat.sonoriser();
                etat.dessiner();
                if etat.ui.retour_menu {
                    etat.ui.retour_menu = false;
                    self.ecran = Ecran::Menu;
                }
            }
        }
        if self.ecran != Ecran::Jeu {
            self.afficher_message();
        }
    }
}

#[macroquad::main(conf)]
async fn main() {
    // journal : demarrage, sons, et tout plantage (meme celui du fil audio)
    let _ = std::fs::write(config::dossier_config().join("journal.txt"), format!("Domination HexScale {}\n", env!("CARGO_PKG_VERSION")));
    let defaut = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        journal(&format!("PLANTAGE : {info}"));
        defaut(info);
    }));
    rendu::charger_polices();
    son::charger().await;
    let mut app = App::nouveau();
    // Mode capture (tests) : HEXC_CAPTURE=fichier.png, HEXC_ECRAN=menu|choix|reglages|jeu
    if let Ok(fichier) = std::env::var("HEXC_CAPTURE") {
        let ecran = std::env::var("HEXC_ECRAN").unwrap_or_else(|_| "jeu".into());
        match ecran.as_str() {
            "menu" => app.ecran = Ecran::Menu,
            "choix" => {
                app.reglages.nb_ia = 10;
                app.ecran = Ecran::ChoixIa;
            }
            "reglages" => app.ecran = Ecran::Reglages,
            "transition" => {
                // ile gagnee, puis dezoom a l'image 20 (HEXC_FRAME = image capturee)
                let (mut cfg, infos) = Config::charger();
                app.reglages.appliquer(&mut cfg);
                let mut etat = Etat::nouveau(cfg, infos, 3, app.reglages.couleur_nation);
                etat.prendre_tout();
                // HEXC_VERS = nombre de dezooms deja faits avant celui qu'on filme (0 = ile -> archipel)
                let deja: usize = std::env::var("HEXC_VERS").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
                for _ in 0..deja {
                    etat.dezoomer();
                    etat.anim = None;
                    etat.prendre_tout();
                }
                app.partie = Some(etat);
                app.ecran = Ecran::Jeu;
            }
            "archipel" | "continent" | "systeme" | "secteur" | "galaxie" | "univers" => {
                let (mut cfg, infos) = Config::charger();
                app.reglages.appliquer(&mut cfg);
                let mut etat = Etat::nouveau(cfg, infos, 10, app.reglages.couleur_nation);
                let n = ["archipel", "continent", "systeme", "secteur", "galaxie", "univers"].iter().position(|e| *e == ecran).unwrap_or(0) + 1;
                for _ in 0..n {
                    etat.prendre_tout();
                    etat.dezoomer();
                }
                app.partie = Some(etat);
                app.ecran = Ecran::Jeu;
            }
            _ => {
                let (mut cfg, infos) = Config::charger();
                app.reglages.appliquer(&mut cfg);
                app.partie = Some(Etat::nouveau(cfg, infos, 10, app.reglages.couleur_nation));
                app.ecran = Ecran::Jeu;
            }
        }
        let mut frame = 0u32;
        loop {
            frame += 1;
            if let (Ecran::Jeu, Some(etat)) = (app.ecran, app.partie.as_mut()) {
                if frame == 2 && ecran != "transition" {
                    etat.ui.vitesse = 5.0;
                    etat.jeu.auto_level = true;
                }
                if frame == 20 && ecran == "transition" {
                    etat.dezoomer();
                }
                etat.ui.selection = Some(0);
                etat.ui.opacite_nation = app.reglages.opacite_nation();
                etat.simuler();
                etat.dessiner();
            } else {
                app.frame();
            }
            let fin = match std::env::var("HEXC_FRAME").ok().and_then(|f| f.parse().ok()) {
                Some(f) => f,
                None => match ecran.as_str() {
                    "jeu" | "archipel" | "continent" | "systeme" | "secteur" | "galaxie" | "univers" | "transition" => 700,
                    _ => 5,
                },
            };
            if frame == fin {
                get_screen_data().export_png(&fichier);
                return;
            }
            next_frame().await;
        }
    }
    // `--test-son` : joue chaque son a tour de role pendant 8 s, puis quitte (diagnostic audio)
    let test_son = std::env::args().any(|a| a == "--test-son");
    loop {
        app.frame();
        if test_son {
            son::tester(get_time());
            if get_time() > 8.0 {
                break;
            }
        }
        if app.quitter {
            break;
        }
        next_frame().await;
    }
}
