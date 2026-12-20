//! Interface en jeu (croquis de Zaithan) : la carte prend tout l'ecran.
//! - en haut a gauche : bandeau STATS (+ vitesse : pause, 1, 2, 3)
//! - en haut a droite : menu pause
//! - en bas a gauche  : le commandant (clic = sa fenetre, jeu en pause)
//! - en bas a droite  : le nombre de tes lieux
//! - en bas au centre : la ville choisie
//! Et les fenetres : menu pause, commandant (personnage + stats / inventaire), ouverture de coffre.

use macroquad::prelude::*;

use super::*;
use crate::alea::Alea;
use crate::commandant::{tirer_objet, Emplacement, Objet, Rangement, Rarete, STATS};
use crate::jeu::Stat;
use crate::rendu::{alpha, assombrir, eclaircir, rect_arrondi, rect_arrondi_contour, Style};

const FOND_PANNEAU: Color = Color::new(0.05, 0.06, 0.09, 0.86);
const BORD_PANNEAU: Color = Color::new(0.95, 0.55, 0.12, 0.45);
const MARGE: f32 = 12.0;

/// Ouverture d'un coffre : le couvercle se leve, puis une ou trois lignes d'objets defilent et s'arretent.
pub struct Ouverture {
    debut: f64,
    objets: Vec<(Objet, Rangement)>,
    bandes: Vec<Vec<Objet>>,
    /// decalage final de chaque bande (en cartes), avec un petit ecart pour ne pas tomber pile au centre
    arrets: Vec<f32>,
    derniere_carte: Vec<i32>,
    fin_sonnee: bool,
}

const CARTE_PAS: f32 = 104.0;
const CARTE_T: f32 = 92.0;
const CIBLE: usize = 32;
const DUREE_COUVERCLE: f64 = 0.9;
const DUREE_BANDE: f64 = 3.0;
const DECALAGE_BANDE: f64 = 0.7;

impl Ouverture {
    fn nouvelle(objets: Vec<(Objet, Rangement)>, chance: u32, cfg: &Config) -> Ouverture {
        let (mut alea, _) = Alea::depuis_horloge();
        let mut bandes = Vec::new();
        let mut arrets = Vec::new();
        for (o, _) in &objets {
            let mut b: Vec<Objet> = (0..CIBLE + 6).map(|_| tirer_objet(chance, &cfg.commandant, &cfg.coffres, &mut alea)).collect();
            b[CIBLE] = *o;
            bandes.push(b);
            arrets.push(CIBLE as f32 + (alea.f32() - 0.5) * 0.6);
        }
        let n = objets.len();
        Ouverture { debut: get_time(), objets, bandes, arrets, derniere_carte: vec![-1; n], fin_sonnee: false }
    }

    fn duree(&self) -> f64 {
        DUREE_COUVERCLE + DUREE_BANDE + DECALAGE_BANDE * (self.objets.len().saturating_sub(1)) as f64
    }

    fn finie(&self) -> bool {
        get_time() - self.debut >= self.duree()
    }

    /// Position de la bande k (en cartes) a l'instant present.
    fn position(&self, k: usize) -> f32 {
        let t = get_time() - self.debut - DUREE_COUVERCLE - DECALAGE_BANDE * k as f64;
        let x = (t / DUREE_BANDE).clamp(0.0, 1.0) as f32;
        let e = 1.0 - (1.0 - x).powi(3); // ralentit jusqu'a l'arret
        e * self.arrets[k]
    }
}

fn couleur_rarete(r: Rarete) -> Color {
    let (a, b, c) = r.rgb();
    Color::new(a, b, c, 1.0)
}

/// Une tuile d'objet (ou un emplacement vide).
fn tuile(x: f32, y: f32, t: f32, o: Option<Objet>, vide: Emplacement) {
    match o {
        Some(o) => {
            let c = couleur_rarete(o.rarete);
            let (fond, icone, bord) = if o.rarete == Rarete::Noir {
                (Color::new(0.03, 0.02, 0.05, 1.0), Color::new(0.80, 0.70, 0.95, 1.0), Color::new(1.0, 0.82, 0.3, 1.0))
            } else {
                (assombrir(c, 0.65), eclaircir(c, 0.1), c)
            };
            rect_arrondi(x, y, t, t, t * 0.14, fond);
            rect_arrondi(x + 3.0, y + 3.0, t - 6.0, t * 0.4, t * 0.12, alpha(WHITE, 0.06));
            crate::rendu::icone_objet(o.emplacement, x + t / 2.0, y + t / 2.0 - t * 0.06, t * 0.62, icone);
            rect_arrondi_contour(x, y, t, t, t * 0.14, 2.5, bord);
            let txt = format!("+{}%", o.bonus());
            let d = rendu::mesurer_style(&txt, t * 0.17, Style::Gras);
            rendu::ecrire_style(&txt, x + t - d.width - 6.0, y + t - 6.0, t * 0.17, WHITE, Style::Gras);
        }
        None => {
            rect_arrondi(x, y, t, t, t * 0.14, Color::new(0.10, 0.11, 0.14, 1.0));
            crate::rendu::icone_objet(vide, x + t / 2.0, y + t / 2.0, t * 0.55, Color::new(0.28, 0.30, 0.36, 1.0));
            rect_arrondi_contour(x, y, t, t, t * 0.14, 1.5, Color::new(0.30, 0.32, 0.38, 1.0));
        }
    }
}

/// Une piece orange (monnaie du recyclage).
fn piece(cx: f32, cy: f32, r: f32) {
    draw_circle(cx + 1.0, cy + 2.0, r, Color::new(0.0, 0.0, 0.0, 0.4));
    draw_circle(cx, cy, r, Color::new(0.80, 0.38, 0.05, 1.0));
    draw_circle(cx, cy, r * 0.78, Color::new(1.0, 0.58, 0.12, 1.0));
    draw_circle(cx - r * 0.25, cy - r * 0.25, r * 0.28, Color::new(1.0, 0.85, 0.55, 0.8));
    draw_circle_lines(cx, cy, r, 1.5, Color::new(0.55, 0.25, 0.02, 1.0));
}

fn panneau(x: f32, y: f32, w: f32, h: f32) {
    rect_arrondi(x + 2.0, y + 3.0, w, h, 12.0, Color::new(0.0, 0.0, 0.0, 0.35));
    rect_arrondi(x, y, w, h, 12.0, FOND_PANNEAU);
    rect_arrondi_contour(x, y, w, h, 12.0, 1.5, BORD_PANNEAU);
}

/// Panneau opaque des fenetres (commandant, coffre, pause).
fn fenetre(x: f32, y: f32, w: f32, h: f32) {
    rect_arrondi(x + 4.0, y + 6.0, w, h, 14.0, Color::new(0.0, 0.0, 0.0, 0.5));
    crate::rendu::degrade(x, y + 14.0, w, h - 28.0, Color::new(0.09, 0.10, 0.14, 1.0), Color::new(0.05, 0.06, 0.08, 1.0));
    rect_arrondi(x, y, w, 30.0, 14.0, Color::new(0.09, 0.10, 0.14, 1.0));
    rect_arrondi(x, y + h - 30.0, w, 30.0, 14.0, Color::new(0.05, 0.06, 0.08, 1.0));
    rect_arrondi_contour(x, y, w, h, 14.0, 2.0, alpha(C_ACCENT, 0.7))
}

fn survole(r: Rect) -> bool {
    r.contains(Vec2::from(mouse_position()))
}

fn ecran_assombri() {
    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.0, 0.6));
}

impl Etat {
    /// Toute l'interface en jeu, dessinee par-dessus la carte.
    pub(crate) fn dessiner_interface(&mut self) {
        let mut zones = Vec::new();
        // un coffre vient d'etre ouvert : on lance l'animation
        if self.ui.ouverture.is_none() && !self.jeu.coffres_a_montrer.is_empty() {
            let objets = self.jeu.coffres_a_montrer.remove(0);
            let chance = self.jeu.stat(Stat::Chance);
            self.ui.ouverture = Some(Ouverture::nouvelle(objets, chance, &self.jeu.cfg));
        }
        let fenetre = self.ui.ouverture.is_some() || self.ui.fenetre_commandant || self.ui.menu_pause;
        bloquer_clics(fenetre);
        zones.push(self.dessiner_stats());
        zones.push(self.dessiner_bouton_menu());
        zones.push(self.dessiner_commandant());
        zones.push(self.dessiner_lieux());
        if let Some(r) = self.dessiner_fiche_ville() {
            zones.push(r);
        }
        bloquer_clics(false);
        if self.ui.menu_pause {
            self.dessiner_menu_pause();
        } else {
            if self.ui.fenetre_commandant {
                // un coffre achete s'ouvre par-dessus : la fenetre ne reagit plus pendant ce temps
                bloquer_clics(self.ui.ouverture.is_some());
                self.dessiner_fenetre_commandant();
                bloquer_clics(false);
            }
            if self.ui.ouverture.is_some() {
                self.dessiner_ouverture();
            }
        }
        self.ui.zones_ui = zones;
    }

    /// Touches quand une fenetre est ouverte (la carte ne bouge pas).
    pub(crate) fn entrees_fenetres(&mut self) {
        if self.ui.ouverture.as_ref().is_some_and(|o| o.finie()) && (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Escape)) {
            self.ui.ouverture = None;
            return;
        }
        if self.ui.ouverture.is_some() {
            return;
        }
        if is_key_pressed(KeyCode::Escape) || (self.ui.fenetre_commandant && touche('c')) {
            self.ui.fenetre_commandant = false;
            self.ui.menu_pause = false;
        }
        if self.ui.menu_pause && touche('m') {
            self.ui.menu_pause = false;
            self.ui.retour_menu = true;
        }
        if self.ui.menu_pause && touche('n') {
            self.ui.menu_pause = false;
            self.nouvelle_ile();
        }
    }

    // ------------------------------------------------------------ en haut a gauche : STATS

    fn dessiner_stats(&mut self) -> Rect {
        let j = &self.jeu;
        let (pu, pg) = j.prod_totale();
        let soldats: f64 = j.villes.iter().filter(|v| v.proprio == Proprio::Joueur).map(|v| v.soldats).sum();
        let (x, y, h) = (MARGE, MARGE - 2.0, 74.0);
        let colonnes = [
            ("Or".to_string(), fmt_n(j.or), format!("+{}/s", fmt_n(pg))),
            ("Soldats".to_string(), fmt_n(soldats), format!("+{}/s", fmt_n(pu))),
            (j.echelle.lieux().to_string(), format!("{} / {}", j.nb_villes_joueur(), j.villes.len()), String::new()),
            ("Temps".to_string(), format_temps(j.temps_total), String::new()),
        ];
        let w_col = 128.0;
        let w_vitesse = 4.0 * 42.0 + 3.0 * 6.0 + 20.0;
        let w = 190.0 + colonnes.len() as f32 * w_col + w_vitesse;
        panneau(x, y, w, h);
        rendu::ecrire_style("STATS", x + 16.0, y + 32.0, 24.0, C_ACCENT, Style::Titre);
        let e = j.echelle;
        let fin = Echelle::FINALE;
        // 2 lignes courtes pour ne pas deborder sur la colonne de l'or
        let sous = if e == Echelle::Ile { format!("echelle 1 / {fin}") } else { format!("echelle {} / {fin}   x{}", e.numero(), fmt_n(j.mult)) };
        rendu::ecrire_style(e.titre(), x + 16.0, y + 54.0, 14.0, Color::new(0.85, 0.87, 0.92, 1.0), Style::Gras);
        rendu::ecrire(&sous, x + 16.0, y + 70.0, 12.0, Color::new(0.65, 0.67, 0.72, 1.0));
        let mut cx = x + 190.0;
        for (nom, val, sous) in &colonnes {
            draw_line(cx - 10.0, y + 12.0, cx - 10.0, y + h - 12.0, 1.0, Color::new(1.0, 1.0, 1.0, 0.12));
            rendu::ecrire(nom, cx, y + 24.0, 13.0, Color::new(0.65, 0.67, 0.72, 1.0));
            rendu::ecrire_style(val, cx, y + 48.0, 21.0, WHITE, Style::Gras);
            if !sous.is_empty() {
                rendu::ecrire(sous, cx, y + 64.0, 13.0, Color::new(0.55, 0.85, 0.55, 1.0));
            }
            cx += w_col;
        }
        // vitesse : pause (1 / Espace), 1 = x3 (2), 2 = x5 (3), 3 = x7 (4)
        draw_line(cx - 10.0, y + 12.0, cx - 10.0, y + h - 12.0, 1.0, Color::new(1.0, 1.0, 1.0, 0.12));
        rendu::ecrire("Vitesse", cx, y + 24.0, 13.0, Color::new(0.65, 0.67, 0.72, 1.0));
        let by = y + 30.0;
        if bouton_taille(cx, by, 42.0, 34.0, "II", self.ui.pause, 18.0) {
            self.ui.pause = !self.ui.pause;
        }
        for (k, v) in VITESSES.iter().enumerate() {
            let bx = cx + (k + 1) as f32 * 48.0;
            if bouton_taille(bx, by, 42.0, 34.0, &format!("{}", k + 1), !self.ui.pause && self.ui.vitesse == *v, 20.0) {
                self.ui.vitesse = *v;
                self.ui.pause = false;
            }
        }
        Rect::new(x, y, w, h)
    }

    // ------------------------------------------------------------ en haut a droite : menu

    fn dessiner_bouton_menu(&mut self) -> Rect {
        let t = 54.0;
        let r = Rect::new(screen_width() - MARGE - t, MARGE - 2.0, t, t);
        let s = survole(r);
        rect_arrondi(r.x, r.y, t, t, 12.0, if s { Color::new(0.16, 0.18, 0.24, 0.95) } else { FOND_PANNEAU });
        rect_arrondi_contour(r.x, r.y, t, t, 12.0, 1.5, if s { C_ACCENT } else { BORD_PANNEAU });
        for k in 0..3 {
            let ly = r.y + 17.0 + k as f32 * 10.0;
            draw_line(r.x + 14.0, ly, r.x + t - 14.0, ly, 3.5, WHITE);
        }
        if s && clic_gauche() {
            son::jouer(Son::Clic);
            self.ui.menu_pause = true;
        }
        r
    }

    // ------------------------------------------------------------ en bas a gauche : commandant

    fn dessiner_commandant(&mut self) -> Rect {
        let (w, h) = (250.0, 112.0);
        let r = Rect::new(MARGE, screen_height() - MARGE - h, w, h);
        let s = survole(r);
        panneau(r.x, r.y, w, h);
        if s {
            rect_arrondi_contour(r.x, r.y, w, h, 12.0, 2.5, C_ACCENT);
        }
        let col = couleur(&self.jeu, Proprio::Joueur);
        let (px, py) = (r.x + 56.0, r.y + 60.0);
        draw_circle(px, py, 42.0, Color::new(0.12, 0.14, 0.19, 1.0));
        draw_circle_lines(px, py, 42.0, 2.5, col);
        crate::rendu::portrait(px, py + 2.0, 46.0, col);
        let c = &self.jeu.commandant;
        // niveau (le « 4 » du croquis) et barre d'XP
        let max = c.niveau >= self.jeu.points_max();
        let ratio = if max { 1.0 } else { (c.xp / self.jeu.xp_requise()).clamp(0.0, 1.0) as f32 };
        let tx = r.x + 110.0;
        rendu::ecrire("COMMANDANT", tx, r.y + 26.0, 13.0, Color::new(0.65, 0.67, 0.72, 1.0));
        rendu::ecrire_style(&format!("Niv {}", c.niveau), tx, r.y + 54.0, 26.0, WHITE, Style::Gras);
        let bw = w - 122.0;
        rect_arrondi(tx, r.y + 64.0, bw, 10.0, 5.0, Color::new(0.2, 0.22, 0.27, 1.0));
        if ratio > 0.0 {
            rect_arrondi(tx, r.y + 64.0, (bw * ratio).max(10.0), 10.0, 5.0, Color::new(0.30, 0.65, 1.0, 1.0));
        }
        if c.points > 0 {
            let pulse = (get_time() as f32 * 5.0).sin() * 0.5 + 0.5;
            let txt = format!("+{} point{} a placer", c.points, if c.points > 1 { "s" } else { "" });
            rendu::ecrire_style(&txt, tx, r.y + 96.0, 15.0, eclaircir(C_ACCENT, 0.3 * pulse), Style::Gras);
        } else {
            rendu::ecrire("Clic ou C : ouvrir", tx, r.y + 96.0, 14.0, Color::new(0.6, 0.62, 0.68, 1.0));
        }
        if s && clic_gauche() {
            son::jouer(Son::Clic);
            self.ui.fenetre_commandant = true;
        }
        r
    }

    // ------------------------------------------------------------ en bas a droite : tes lieux

    fn dessiner_lieux(&mut self) -> Rect {
        let (w, h) = (230.0, 112.0);
        let r = Rect::new(screen_width() - MARGE - w, screen_height() - MARGE - h, w, h);
        panneau(r.x, r.y, w, h);
        let col = couleur(&self.jeu, Proprio::Joueur);
        let (ix, iy) = (r.x + 48.0, r.y + 58.0);
        if self.jeu.echelle.spatiale() {
            crate::rendu::astre(ix, iy, 20.0, col, 6, get_time() as f32);
        } else {
            crate::rendu::chateau(ix, iy, 24.0, col, 10);
        }
        let j = &self.jeu;
        rendu::ecrire(&j.echelle.lieux().to_uppercase(), r.x + 92.0, r.y + 26.0, 13.0, Color::new(0.65, 0.67, 0.72, 1.0));
        rendu::ecrire_style(&format!("{}", j.nb_villes_joueur()), r.x + 92.0, r.y + 66.0, 40.0, WHITE, Style::Gras);
        let d = rendu::mesurer_style(&format!("{}", j.nb_villes_joueur()), 40.0, Style::Gras);
        rendu::ecrire(&format!("/ {}", j.villes.len()), r.x + 98.0 + d.width, r.y + 66.0, 18.0, Color::new(0.7, 0.72, 0.78, 1.0));
        // une pastille par IA : son nombre de lieux (X = eliminee)
        let mut x = r.x + 16.0;
        let yb = r.y + h - 16.0;
        for id in 0..j.nb_ia {
            let t = if j.ia_eliminees[id] { "X".to_string() } else { j.nb_villes(Proprio::Ia(id)).to_string() };
            let c = couleur(j, Proprio::Ia(id));
            draw_circle(x + 5.0, yb - 4.0, 5.0, c);
            rendu::ecrire(&t, x + 13.0, yb + 1.0, 14.0, c);
            x += 22.0 + rendu::mesurer(&t, 14.0).width;
            if x > r.x + w - 20.0 {
                break;
            }
        }
        r
    }

    // ------------------------------------------------------------ en bas au centre : la ville choisie

    fn dessiner_fiche_ville(&mut self) -> Option<Rect> {
        let gauche = MARGE + 250.0 + 14.0;
        let droite = screen_width() - MARGE - 230.0 - 14.0;
        let w = (droite - gauche).min(720.0);
        if w < 300.0 {
            return None;
        }
        let h = 112.0;
        let r = Rect::new((gauche + droite) / 2.0 - w / 2.0, screen_height() - MARGE - h, w, h);
        panneau(r.x, r.y, w, h);
        let focus = self.ui.survol.or(self.ui.selection);
        let Some(i) = focus else {
            texte_centre("Clique une de tes villes, puis une cible", r.x + w / 2.0, r.y + 44.0, 18.0, Color::new(0.8, 0.82, 0.88, 1.0));
            texte_centre("Tab : % envoye   C : commandant   Espace : pause   Echap : menu", r.x + w / 2.0, r.y + 72.0, 14.0, Color::new(0.6, 0.62, 0.68, 1.0));
            self.boutons_envoi(r);
            return Some(r);
        };
        let v = &self.jeu.villes[i];
        let s = self.jeu.cfg.niveau(v.level);
        let col = couleur(&self.jeu, v.proprio);
        let proprio = match v.proprio {
            Proprio::Joueur => "a toi".to_string(),
            Proprio::Ia(id) => self.jeu.nom_ia(id),
            Proprio::Neutre => "neutre".to_string(),
        };
        let x = r.x + 18.0;
        draw_circle(x + 6.0, r.y + 22.0, 6.0, col);
        rendu::ecrire_style(&v.nom, x + 18.0, r.y + 29.0, 20.0, WHITE, Style::Gras);
        let dn = rendu::mesurer_style(&v.nom, 20.0, Style::Gras);
        rendu::ecrire(&format!("({proprio})"), x + 26.0 + dn.width, r.y + 29.0, 15.0, Color::new(0.7, 0.72, 0.78, 1.0));
        let m = self.jeu.mult;
        let infos = format!(
            "Niv {} / {}   Soldats {}   Defense {}   Prod {}/s{}",
            v.level,
            self.jeu.niveau_max_ville(i).max(v.level),
            fmt_n(v.soldats),
            fmt_n(self.jeu.defense_de(i)),
            fmt_n(s.prod_unite * m),
            if self.jeu.coffre == Some(i) { "   COFFRE ICI" } else { "" }
        );
        let infos = match &self.jeu.liaisons {
            Some(l) if self.jeu.echelle == Echelle::Archipel => format!("{infos}   Ponts {} / 6", l.nb(i)),
            Some(l) if self.jeu.echelle.spatiale() && !l.libre => format!("{infos}   Routes {}", l.nb(i)),
            _ => infos,
        };
        rendu::ecrire(&infos, x, r.y + 54.0, 16.0, Color::new(0.82, 0.84, 0.9, 1.0));
        // attaque prevue
        if let (Some(src), Some(dst)) = (self.ui.selection, self.ui.survol) {
            if src != dst {
                let n = (self.jeu.villes[src].soldats * self.ui.pourcentage).floor();
                let cible = &self.jeu.villes[dst];
                let (txt, c) = if cible.proprio == Proprio::Joueur {
                    (format!("Renfort : {} soldats", fmt_n(n)), Color::new(0.7, 0.85, 1.0, 1.0))
                } else {
                    let def = self.jeu.defense_de(dst);
                    let att = n * (1.0 + self.jeu.bonus_degats());
                    if att > def {
                        (format!("Attaque {} contre {} : VICTOIRE probable", fmt_n(att), fmt_n(def)), GREEN)
                    } else {
                        (format!("Attaque {} contre {} : la defense gagne", fmt_n(att), fmt_n(def)), Color::new(1.0, 0.45, 0.45, 1.0))
                    }
                };
                rendu::ecrire_style(&txt, x, r.y + 78.0, 16.0, c, Style::Gras);
            }
        }
        // actions sur ta ville choisie
        let bx = r.x + w - 170.0;
        if let Some(sel) = self.ui.selection {
            let lbl = match self.jeu.cout_amelioration(sel) {
                Some(c) => format!("Ameliorer ({}) U", fmt_cout(c)),
                None => "Niveau max".to_string(),
            };
            if bouton_taille(bx, r.y + 10.0, 158.0, 28.0, &lbl, false, 15.0) {
                self.ameliorer_selection();
            }
            if bouton_taille(bx, r.y + 42.0, 158.0, 28.0, "Regrouper ici  R", false, 15.0) {
                self.regrouper_selection();
            }
        }
        let auto = if self.jeu.auto_level { "Auto niveaux : ON  L" } else { "Auto niveaux : OFF  L" };
        if bouton_taille(bx, r.y + 74.0, 158.0, 28.0, auto, self.jeu.auto_level, 15.0) {
            self.jeu.auto_level = !self.jeu.auto_level;
        }
        self.boutons_envoi(r);
        Some(r)
    }

    /// % des soldats envoyes (Tab), en bas de la fiche.
    fn boutons_envoi(&mut self, r: Rect) {
        let pcts = [0.25, 0.5, 0.75, 1.0];
        let (bw, bh) = (46.0, 22.0);
        let x0 = r.x + 18.0;
        let y = r.y + r.h - bh - 6.0;
        rendu::ecrire("Envoi", x0, y + 16.0, 13.0, Color::new(0.65, 0.67, 0.72, 1.0));
        for (k, p) in pcts.iter().enumerate() {
            let bx = x0 + 44.0 + k as f32 * (bw + 4.0);
            if bouton_taille(bx, y, bw, bh, &format!("{}%", (p * 100.0) as i32), (self.ui.pourcentage - p).abs() < 1e-6, 13.0) {
                self.ui.pourcentage = *p;
            }
        }
    }

    // ------------------------------------------------------------ menu pause

    fn dessiner_menu_pause(&mut self) {
        ecran_assombri();
        let (w, h) = (560.0, 560.0);
        let (x, y) = ((screen_width() - w) / 2.0, (screen_height() - h) / 2.0);
        fenetre(x, y, w, h);
        rendu::titre_lumineux("PAUSE", x + w / 2.0, y + 66.0, 44.0, C_ACCENT);
        let (bw, bh) = (300.0, 48.0);
        let bx = x + (w - bw) / 2.0;
        if bouton_taille(bx, y + 100.0, bw, bh, "Reprendre (Echap)", true, 22.0) {
            self.ui.menu_pause = false;
        }
        if bouton_taille(bx, y + 158.0, bw, bh, "Nouvelle ile (N)", false, 22.0) {
            self.ui.menu_pause = false;
            self.nouvelle_ile();
            return;
        }
        if bouton_taille(bx, y + 216.0, bw, bh, "Menu principal (M)", false, 22.0) {
            self.ui.menu_pause = false;
            self.ui.retour_menu = true;
        }
        rendu::ecrire_style("COMMANDES", x + 40.0, y + 314.0, 18.0, C_ACCENT, Style::Gras);
        let lignes = [
            "Clic : ta ville, puis la cible       Clic droit : annuler",
            "1 ou Espace : pause     2 / 3 / 4 : vitesse 1 / 2 / 3 (x3 x5 x7)",
            "Tab : % envoye     U : ameliorer     R : regrouper     L : auto",
            "C : commandant     V : recentrer     Molette : zoom",
            "ZQSD / WASD / fleches : deplacer     F1 : test (tout prendre)",
            "Entree : dezoomer quand tout est conquis     F11 : plein ecran",
        ];
        for (k, l) in lignes.iter().enumerate() {
            rendu::ecrire(l, x + 40.0, y + 344.0 + k as f32 * 26.0, 16.0, Color::new(0.82, 0.84, 0.9, 1.0));
        }
        rendu::texte_centre_style(&format!("Seed {}", self.jeu.seed), x + w / 2.0, y + h - 16.0, 13.0, Color::new(0.5, 0.52, 0.58, 1.0), Style::Normal);
    }

    // ------------------------------------------------------------ fenetre du commandant

    fn dessiner_fenetre_commandant(&mut self) {
        ecran_assombri();
        let w = (screen_width() - 80.0).min(1040.0);
        let h = (screen_height() - 60.0).min(660.0);
        let (x, y) = ((screen_width() - w) / 2.0, (screen_height() - h) / 2.0);
        fenetre(x, y, w, h);
        let col = couleur(&self.jeu, Proprio::Joueur);
        let cfgc = self.jeu.cfg.commandant.clone();
        let c = self.jeu.commandant.clone();

        // en-tete : niveau, XP, points
        rendu::ecrire_style("COMMANDANT", x + 30.0, y + 50.0, 30.0, C_ACCENT, Style::Titre);
        let max = c.niveau >= self.jeu.points_max();
        let txt = format!("Niveau {} / {}", c.niveau, self.jeu.points_max());
        rendu::ecrire_style(&txt, x + 330.0, y + 36.0, 20.0, WHITE, Style::Gras);
        let (bx, bw) = (x + 330.0, (w - 560.0).max(160.0));
        let ratio = if max { 1.0 } else { (c.xp / self.jeu.xp_requise()).clamp(0.0, 1.0) as f32 };
        rect_arrondi(bx, y + 46.0, bw, 14.0, 7.0, Color::new(0.2, 0.22, 0.27, 1.0));
        if ratio > 0.0 {
            rect_arrondi(bx, y + 46.0, (bw * ratio).max(14.0), 14.0, 7.0, Color::new(0.30, 0.65, 1.0, 1.0));
        }
        let xp_txt = if max { "XP max".to_string() } else { format!("XP {} / {}", fmt_n(c.xp), fmt_n(self.jeu.xp_requise())) };
        rendu::ecrire(&xp_txt, bx, y + 78.0, 14.0, Color::new(0.7, 0.72, 0.78, 1.0));
        let pts = format!("Points a placer : {}", c.points);
        rendu::ecrire_style(&pts, x + w - 260.0, y + 50.0, 20.0, if c.points > 0 { C_ACCENT } else { GRAY }, Style::Gras);
        // fermer
        let fr = Rect::new(x + w - 50.0, y + 12.0, 36.0, 36.0);
        if bouton_taille(fr.x, fr.y, fr.w, fr.h, "X", false, 18.0) {
            self.ui.fenetre_commandant = false;
            return;
        }
        draw_line(x + 20.0, y + 96.0, x + w - 20.0, y + 96.0, 1.0, Color::new(1.0, 1.0, 1.0, 0.12));

        // gauche : le personnage et ses 5 emplacements
        let gw = w * 0.42;
        let (cx, pied) = (x + gw / 2.0, y + h - 60.0);
        let haut = (h - 200.0).min(420.0);
        crate::rendu::silhouette(cx, pied, haut, col);
        let t = 86.0;
        let u = haut / 10.0;
        let places = [
            (Emplacement::Casque, cx - gw * 0.34, pied - u * 9.2),
            (Emplacement::Plastron, cx - gw * 0.34, pied - u * 6.2),
            (Emplacement::Pantalon, cx - gw * 0.34, pied - u * 3.2),
            (Emplacement::Arme, cx + gw * 0.34, pied - u * 6.2),
            (Emplacement::Bottes, cx + gw * 0.34, pied - u * 1.4),
        ];
        let corps = [pied - u * 8.9, pied - u * 6.0, pied - u * 2.6, pied - u * 5.8, pied - u * 0.4];
        let mut info = None;
        for (k, (e, px, py)) in places.iter().enumerate() {
            let o = c.equipement[e.index()];
            let cote = if *px < cx { 1.0 } else { -1.0 };
            draw_line(*px + cote * t / 2.0, *py, cx - cote * 6.0, corps[k], 1.5, Color::new(1.0, 1.0, 1.0, 0.18));
            tuile(px - t / 2.0, py - t / 2.0, t, o, *e);
            let lbl = match o {
                Some(o) => format!("{} +{} % {}", e.nom(), o.bonus(), e.effet()),
                None => format!("{} (vide)", e.nom()),
            };
            rendu::texte_centre_style(&lbl, *px, py + t / 2.0 + 18.0, 14.0, Color::new(0.8, 0.82, 0.88, 1.0), Style::Normal);
            if survole(Rect::new(px - t / 2.0, py - t / 2.0, t, t)) {
                info = o.map(|o| o.nom());
            }
        }
        draw_line(x + gw, y + 110.0, x + gw, y + h - 30.0, 1.0, Color::new(1.0, 1.0, 1.0, 0.12));

        // droite : onglets Stats / Inventaire
        let dx = x + gw + 24.0;
        let dw = w - gw - 48.0;
        let inv = format!("Inventaire ({})", c.inventaire.len());
        if bouton_taille(dx, y + 112.0, 150.0, 36.0, "Stats", !self.ui.onglet_inventaire, 18.0) {
            self.ui.onglet_inventaire = false;
        }
        if bouton_taille(dx + 160.0, y + 112.0, 190.0, 36.0, &inv, self.ui.onglet_inventaire, 18.0) {
            self.ui.onglet_inventaire = true;
        }
        let y0 = y + 166.0;
        if !self.ui.onglet_inventaire {
            let lh = ((h - 190.0) / 7.0).min(64.0);
            for (k, s) in STATS.iter().enumerate() {
                let ly = y0 + k as f32 * lh;
                if k % 2 == 0 {
                    rect_arrondi(dx - 8.0, ly - 4.0, dw + 16.0, lh - 4.0, 8.0, Color::new(1.0, 1.0, 1.0, 0.03));
                }
                let val = self.jeu.stat(*s);
                let objet = match s {
                    Stat::Attaque => c.bonus_objet(Emplacement::Arme),
                    Stat::Defense => c.bonus_objet(Emplacement::Plastron),
                    Stat::Revenus => c.bonus_objet(Emplacement::Pantalon),
                    Stat::Vitesse => c.bonus_objet(Emplacement::Bottes),
                    Stat::Xp => c.bonus_objet(Emplacement::Casque),
                    _ => 0,
                };
                rendu::ecrire_style(s.nom(), dx, ly + 20.0, 19.0, WHITE, Style::Gras);
                rendu::ecrire(s.description(), dx, ly + 40.0, 13.0, Color::new(0.62, 0.64, 0.70, 1.0));
                let mut v = s.texte(val, &cfgc);
                if objet > 0 {
                    v += &format!("  (+{} % objet)", objet);
                }
                let vx = dx + dw * 0.48;
                rendu::ecrire_style(&v, vx, ly + 20.0, 17.0, C_ACCENT, Style::Gras);
                // jauge des points places
                let pm = s.points_max(&cfgc) as f32;
                let pp = c.points_places[s.index()] as f32;
                let jw = dw * 0.36;
                rect_arrondi(vx, ly + 30.0, jw, 8.0, 4.0, Color::new(0.2, 0.22, 0.27, 1.0));
                if pp > 0.0 {
                    rect_arrondi(vx, ly + 30.0, (jw * pp / pm).max(8.0), 8.0, 4.0, Color::new(0.95, 0.65, 0.2, 1.0));
                }
                let possible = c.points > 0 && pp < pm;
                if bouton_taille(dx + dw - 46.0, ly + 4.0, 44.0, 34.0, "+", possible, 22.0) {
                    if let Err(e) = self.jeu.depenser_point(*s) {
                        self.msg(e);
                    }
                }
            }
        } else {
            // pieces orange et achat d'un coffre
            let gris = Color::new(0.62, 0.64, 0.70, 1.0);
            piece(dx + 14.0, y0 + 18.0, 13.0);
            rendu::ecrire_style(&format!("{} pieces", c.pieces), dx + 36.0, y0 + 26.0, 22.0, Color::new(1.0, 0.62, 0.18, 1.0), Style::Gras);
            let prix = self.jeu.prix_coffre();
            let peut = c.pieces >= prix;
            let bw = 270.0_f32.min(dw * 0.55);
            if bouton_taille(dx + dw - bw, y0, bw, 38.0, &format!("Acheter un coffre : {prix}"), peut, 17.0) {
                match self.jeu.acheter_coffre() {
                    Ok(_) => son::jouer(Son::Point),
                    Err(e) => self.msg(e),
                }
            }
            if survole(Rect::new(dx + dw - bw, y0, bw, 38.0)) {
                let suite = if c.coffres_achetes == 0 { String::new() } else { format!(" ({} deja achete(s))", c.coffres_achetes) };
                info = Some(format!("Le prix monte a chaque achat, jusqu'a 100{suite}"));
            }
            // recycler tout ce qui ne bat pas l'objet porte
            let en_trop = c.en_trop();
            let gain: u32 = en_trop.iter().map(|k| crate::commandant::valeur_recyclage(c.inventaire[*k].rarete, &self.jeu.cfg.coffres)).sum();
            rendu::ecrire("Clic : equiper     Clic droit : recycler", dx, y0 + 70.0, 15.0, gris);
            if !en_trop.is_empty() {
                let txt = format!("Recycler le surplus ({}) : +{gain}", en_trop.len());
                if bouton_taille(dx + dw - bw, y0 + 48.0, bw, 34.0, &txt, false, 15.0) {
                    let (_, g) = self.jeu.recycler_en_trop();
                    son::jouer(Son::Clic);
                    self.msg(format!("Recyclage : +{g} pieces"));
                }
                if survole(Rect::new(dx + dw - bw, y0 + 48.0, bw, 34.0)) {
                    info = Some("Recycle les objets qui ne battent pas celui que tu portes".to_string());
                }
            }
            let yg = y0 + 100.0;
            if c.inventaire.is_empty() {
                rendu::ecrire("Pas encore d'objet en reserve.", dx, yg + 30.0, 18.0, Color::new(0.8, 0.82, 0.88, 1.0));
                rendu::ecrire("Prends les lieux avec un coffre : l'objet est equipe s'il est meilleur,", dx, yg + 60.0, 15.0, gris);
                rendu::ecrire("sinon il arrive ici. Recycle-le en pieces pour acheter des coffres.", dx, yg + 82.0, 15.0, gris);
            }
            let t = 78.0;
            let par_ligne = ((dw + 10.0) / (t + 10.0)).floor().max(1.0) as usize;
            let (mut a_equiper, mut a_recycler) = (None, None);
            let mut caches = 0;
            for (k, o) in c.inventaire.iter().enumerate() {
                let (ix, iy) = (dx + (k % par_ligne) as f32 * (t + 10.0), yg + (k / par_ligne) as f32 * (t + 10.0));
                if iy + t > y + h - 24.0 {
                    caches += 1;
                    continue;
                }
                tuile(ix, iy, t, Some(*o), o.emplacement);
                // ce que rapporte le recyclage, en haut a droite
                let v = crate::commandant::valeur_recyclage(o.rarete, &self.jeu.cfg.coffres);
                piece(ix + t - 12.0, iy + 12.0, 10.0);
                rendu::texte_centre_style(&v.to_string(), ix + t - 12.0, iy + 17.0, 13.0, WHITE, Style::Gras);
                let r = Rect::new(ix, iy, t, t);
                if survole(r) {
                    rect_arrondi_contour(ix - 2.0, iy - 2.0, t + 4.0, t + 4.0, 12.0, 2.0, WHITE);
                    info = Some(format!("{}  -  clic : equiper, clic droit : recycler (+{v})", o.nom()));
                    if clic_gauche() {
                        a_equiper = Some(k);
                    } else if clic_droit() {
                        a_recycler = Some(k);
                    }
                }
            }
            if caches > 0 {
                rendu::ecrire(&format!("+ {caches} autre(s) : recycle le surplus pour les voir"), dx, y + h - 30.0, 14.0, gris);
            }
            if let Some(k) = a_equiper {
                son::jouer(Son::Amelioration);
                self.jeu.commandant.equiper(k);
            } else if let Some(k) = a_recycler {
                if let Some(g) = self.jeu.recycler(k) {
                    son::jouer(Son::Clic);
                    self.msg(format!("Recycle : +{g} piece(s)"));
                }
            }
        }
        // infobulle
        if let Some(txt) = info {
            let m = Vec2::from(mouse_position());
            let d = rendu::mesurer(&txt, 15.0);
            rect_arrondi(m.x + 14.0, m.y + 10.0, d.width + 20.0, 28.0, 6.0, Color::new(0.02, 0.02, 0.04, 0.95));
            rendu::ecrire(&txt, m.x + 24.0, m.y + 29.0, 15.0, WHITE);
        }
        rendu::texte_centre_style("Le jeu est en pause.  Echap ou C : fermer", x + w / 2.0, y + h - 14.0, 13.0, Color::new(0.55, 0.57, 0.62, 1.0), Style::Normal);
    }

    // ------------------------------------------------------------ ouverture d'un coffre

    fn dessiner_ouverture(&mut self) {
        let Some(o) = self.ui.ouverture.as_mut() else { return };
        ecran_assombri();
        let n = o.objets.len();
        let w = (screen_width() - 80.0).min(780.0);
        let h = 316.0 + n as f32 * (CARTE_T + 22.0);
        let (x, y) = ((screen_width() - w) / 2.0, (screen_height() - h) / 2.0);
        fenetre(x, y, w, h);
        rendu::titre_lumineux("COFFRE", x + w / 2.0, y + 48.0, 34.0, Color::new(1.0, 0.82, 0.3, 1.0));
        let t = get_time() - o.debut;
        // le coffre : il tremble, puis s'ouvre
        let k = (t / DUREE_COUVERCLE).clamp(0.0, 1.0) as f32;
        let tremble = if k < 0.6 { (t as f32 * 60.0).sin() * 3.0 * (1.0 - k) } else { 0.0 };
        crate::rendu::coffre(x + w / 2.0 + tremble, y + 124.0, 46.0, ((k - 0.5) * 2.0).clamp(0.0, 1.0), 0.4 + k * 0.6);
        // les bandes qui defilent
        let bw = w - 60.0;
        let bx = x + 30.0;
        for b in 0..n {
            let by = y + 196.0 + b as f32 * (CARTE_T + 22.0);
            rect_arrondi(bx, by - 8.0, bw, CARTE_T + 16.0, 10.0, Color::new(0.0, 0.0, 0.0, 0.5));
            if t >= DUREE_COUVERCLE {
                // les cartes sont decoupees au bord de la bande
                // SAFETY : appel macroquad ordinaire sur le contexte de dessin du thread principal
                unsafe { get_internal_gl() }.quad_gl.scissor(Some((bx as i32, (by - 10.0) as i32, bw as i32, (CARTE_T + 20.0) as i32)));
                let pos = o.position(b);
                let centre = bx + bw / 2.0;
                let premiere = ((pos - bw / CARTE_PAS / 2.0 - 1.0).floor().max(0.0)) as usize;
                for i in premiere..(premiere + (bw / CARTE_PAS) as usize + 3).min(o.bandes[b].len()) {
                    let cx = centre + (i as f32 - pos) * CARTE_PAS;
                    if cx < bx - CARTE_T || cx > bx + bw + CARTE_T {
                        continue;
                    }
                    tuile(cx - CARTE_T / 2.0, by, CARTE_T, Some(o.bandes[b][i]), Emplacement::Arme);
                }
                unsafe { get_internal_gl() }.quad_gl.scissor(None);
                // tic a chaque carte qui passe sous le repere
                let courante = (pos + 0.5).floor() as i32;
                if courante != o.derniere_carte[b] {
                    o.derniere_carte[b] = courante;
                    son::jouer(Son::Clic);
                }
            }
            // caches sur les bords (les cartes disparaissent derriere)
            // ombre sur les bords : les cartes arrivent et repartent dans le noir
            for k in 0..12 {
                let a = 0.5 * (1.0 - k as f32 / 12.0);
                draw_rectangle(bx + k as f32 * 4.0, by - 8.0, 4.0, CARTE_T + 16.0, Color::new(0.0, 0.0, 0.0, a));
                draw_rectangle(bx + bw - (k + 1) as f32 * 4.0, by - 8.0, 4.0, CARTE_T + 16.0, Color::new(0.0, 0.0, 0.0, a));
            }
            // repere central
            let mx = bx + bw / 2.0;
            draw_line(mx, by - 12.0, mx, by + CARTE_T + 12.0, 3.0, Color::new(1.0, 0.85, 0.3, 0.95));
            draw_triangle(vec2(mx - 9.0, by - 16.0), vec2(mx + 9.0, by - 16.0), vec2(mx, by - 4.0), Color::new(1.0, 0.85, 0.3, 1.0));
            draw_triangle(vec2(mx - 9.0, by + CARTE_T + 16.0), vec2(mx + 9.0, by + CARTE_T + 16.0), vec2(mx, by + CARTE_T + 4.0), Color::new(1.0, 0.85, 0.3, 1.0));
        }
        // resultat
        if o.finie() {
            if !o.fin_sonnee {
                o.fin_sonnee = true;
                son::jouer(Son::Point);
            }
            let ry = y + 206.0 + n as f32 * (CARTE_T + 22.0);
            for (k, (obj, rang)) in o.objets.iter().enumerate() {
                let ou = if *rang == Rangement::Equipe { "equipe" } else { "dans l'inventaire" };
                let txt = format!("{}  -  {}", obj.nom(), ou);
                let c = if obj.rarete == Rarete::Noir { Color::new(0.85, 0.75, 1.0, 1.0) } else { couleur_rarete(obj.rarete) };
                rendu::texte_centre_style(&txt, x + w / 2.0, ry + k as f32 * 24.0, 18.0, c, Style::Gras);
            }
            let reste = if self.jeu.coffres_a_montrer.is_empty() { String::new() } else { format!("  ({} autre(s) coffre(s))", self.jeu.coffres_a_montrer.len()) };
            rendu::texte_centre_style(&format!("Clic ou Entree pour continuer{reste}"), x + w / 2.0, y + h - 18.0, 14.0, Color::new(0.65, 0.67, 0.72, 1.0), Style::Normal);
            if clic_gauche() {
                self.ui.ouverture = None;
            }
        }
    }
}
