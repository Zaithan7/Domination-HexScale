//! Habillage graphique : polices, relief des cases, eau animee, arbres, montagnes,
//! chateaux et astres, armees, effets de combat, vignette, panneaux arrondis.
//! Tout est dessine avec des formes simples (pas d'images) : ca reste net a tous les zooms.

use std::cell::RefCell;

use macroquad::prelude::*;

// ---------------------------------------------------------------- polices

thread_local! {
    // &'static : les polices ne sont jamais liberees (les liberer apres la fermeture de la fenetre fait planter)
    static POLICES: RefCell<Option<&'static [Font; 3]>> = const { RefCell::new(None) };
}

/// Style de texte : courant, gras, ou titre (lettres capitales decorees).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Normal,
    Gras,
    Titre,
}

/// Charge les polices integrees a l'exe (licence OFL, voir assets/polices/CREDITS.md).
pub fn charger_polices() {
    if std::env::var("HEXC_SANS_POLICE").is_ok() {
        return;
    }
    let charge = |octets: &[u8]| {
        load_ttf_font_from_bytes(octets).ok()
    };
    let p = (
        charge(include_bytes!("../assets/polices/Rajdhani-SemiBold.ttf")),
        charge(include_bytes!("../assets/polices/Rajdhani-Bold.ttf")),
        charge(include_bytes!("../assets/polices/CinzelDecorative-Bold.ttf")),
    );
    if let (Some(a), Some(b), Some(c)) = p {
        let fixe: &'static [Font; 3] = Box::leak(Box::new([a, b, c]));
        POLICES.with(|x| *x.borrow_mut() = Some(fixe));
        crate::journal("polices chargees : 3/3");
    } else {
        crate::journal("polices illisibles : police par defaut");
    }
}

/// Rajdhani est etroite : on la grossit un peu pour garder la lisibilite de l'ancienne police.
const ECHELLE_POLICE: f32 = 1.12;

fn avec_police<R>(style: Style, f: impl FnOnce(Option<&Font>) -> R) -> R {
    POLICES.with(|p| {
        let p = p.borrow();
        let font = p.as_ref().map(|t| match style {
            Style::Normal => &t[0],
            Style::Gras => &t[1],
            Style::Titre => &t[2],
        });
        f(font)
    })
}

fn taille_px(taille: f32, style: Style) -> u16 {
    let k = if style == Style::Titre { 1.0 } else { ECHELLE_POLICE };
    (taille * k).round().clamp(6.0, 220.0) as u16
}

pub fn mesurer_style(txt: &str, taille: f32, style: Style) -> TextDimensions {
    avec_police(style, |f| measure_text(txt, f, taille_px(taille, style), 1.0))
}

pub fn mesurer(txt: &str, taille: f32) -> TextDimensions {
    mesurer_style(txt, taille, Style::Normal)
}

pub fn ecrire_style(txt: &str, x: f32, y: f32, taille: f32, col: Color, style: Style) {
    avec_police(style, |f| {
        draw_text_ex(txt, x, y, TextParams { font: f, font_size: taille_px(taille, style), color: col, ..Default::default() });
    });
}

/// Remplace `draw_text` : meme signature, mais avec la police du jeu.
pub fn ecrire(txt: &str, x: f32, y: f32, taille: f32, col: Color) {
    ecrire_style(txt, x, y, taille, col, Style::Normal);
}

/// Texte centre avec une ombre portee douce.
pub fn texte_centre_style(txt: &str, x: f32, y: f32, taille: f32, col: Color, style: Style) {
    let d = mesurer_style(txt, taille, style);
    let x0 = x - d.width / 2.0;
    ecrire_style(txt, x0 + 1.5, y + 2.0, taille, Color::new(0.0, 0.0, 0.0, 0.55 * col.a), style);
    ecrire_style(txt, x0, y, taille, col, style);
}

/// Titre avec halo lumineux de la couleur donnee.
pub fn titre_lumineux(txt: &str, x: f32, y: f32, taille: f32, col: Color) {
    let d = mesurer_style(txt, taille, Style::Titre);
    let x0 = x - d.width / 2.0;
    for (k, a) in [(6.0, 0.06), (4.0, 0.10), (2.0, 0.16)] {
        for (dx, dy) in [(-k, 0.0), (k, 0.0), (0.0, -k), (0.0, k)] {
            ecrire_style(txt, x0 + dx, y + dy, taille, Color::new(col.r, col.g, col.b, a), Style::Titre);
        }
    }
    ecrire_style(txt, x0 + 3.0, y + 4.0, taille, Color::new(0.0, 0.0, 0.0, 0.7), Style::Titre);
    ecrire_style(txt, x0, y, taille, col, Style::Titre);
}

// ---------------------------------------------------------------- couleurs

pub fn melanger(a: Color, b: Color, k: f32) -> Color {
    Color::new(a.r + (b.r - a.r) * k, a.g + (b.g - a.g) * k, a.b + (b.b - a.b) * k, a.a + (b.a - a.a) * k)
}

pub fn eclaircir(c: Color, k: f32) -> Color {
    melanger(c, Color::new(1.0, 1.0, 1.0, c.a), k)
}

pub fn assombrir(c: Color, k: f32) -> Color {
    Color::new(c.r * (1.0 - k), c.g * (1.0 - k), c.b * (1.0 - k), c.a)
}

pub fn alpha(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, a)
}

/// Bruit fixe par case (meme valeur a chaque image).
pub fn hachage(col: i32, row: i32) -> u32 {
    let mut h = (col as u32).wrapping_mul(73_856_093) ^ (row as u32).wrapping_mul(19_349_663);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^ (h >> 15)
}

/// Legere variation de teinte d'une case a l'autre (+-5 %) : la carte n'a plus l'air d'un damier.
pub fn varier(c: Color, h: u32) -> Color {
    let k = ((h % 1000) as f32 / 1000.0 - 0.5) * 0.10;
    Color::new((c.r * (1.0 + k)).min(1.0), (c.g * (1.0 + k)).min(1.0), (c.b * (1.0 + k)).min(1.0), c.a)
}

// ---------------------------------------------------------------- cases

/// Coins d'un hexagone pointe en haut (meme orientation que `draw_poly(.., 6, r, 30.0, ..)`).
pub fn coin(x: f32, y: f32, r: f32, i: usize) -> Vec2 {
    let a = (30.0 + 60.0 * i as f32).to_radians();
    vec2(x + r * a.cos(), y + r * a.sin())
}

/// Case en relief : bord sombre en bas, facette claire en haut (lumiere venant d'en haut).
pub fn hex_relief(x: f32, y: f32, r: f32, fond: Color) {
    draw_poly(x, y, 6, r, 30.0, assombrir(fond, 0.22));
    draw_poly(x, y - r * 0.07, 6, r * 0.90, 30.0, fond);
    if r > 7.0 {
        draw_poly(x, y - r * 0.16, 6, r * 0.62, 30.0, alpha(eclaircir(fond, 0.5), 0.10));
    }
}

/// Eau : la couleur ondule doucement ; pres des cotes, eau claire et ecume sur les bords qui touchent la terre.
/// `cotes[i]` = le voisin dans la direction du bord i est de la terre.
pub fn eau(x: f32, y: f32, r: f32, fond: Color, temps: f32, cotes: [bool; 6], h: u32) {
    let onde = (temps * 0.9 + x * 0.018 + y * 0.025).sin() * 0.5 + (temps * 0.55 - x * 0.011 + y * 0.009).sin() * 0.5;
    let cote = cotes.iter().any(|c| *c);
    let base = if cote { melanger(fond, Color::new(0.20, 0.55, 0.66, 1.0), 0.45) } else { fond };
    let c = eclaircir(base, 0.05 + onde * 0.04);
    draw_poly(x, y, 6, r, 30.0, c);
    // reflets
    if r > 8.0 && h % 9 == 0 {
        let k = ((temps * 0.8 + (h % 100) as f32).sin() * 0.5 + 0.5) * 0.18;
        let dx = ((h >> 8) % 100) as f32 / 100.0 - 0.5;
        draw_line(x + dx * r - r * 0.25, y, x + dx * r + r * 0.25, y, (r * 0.08).max(1.0), Color::new(1.0, 1.0, 1.0, k));
    }
    if cote && r > 3.0 {
        let ecume = 0.35 + 0.25 * (temps * 1.6 + h as f32 * 0.01).sin();
        for (i, terre) in cotes.iter().enumerate() {
            if *terre {
                let a = coin(x, y, r * 0.97, (i + 5) % 6);
                let b = coin(x, y, r * 0.97, i);
                draw_line(a.x, a.y, b.x, b.y, (r * 0.14).max(1.2), Color::new(0.92, 0.97, 1.0, ecume));
            }
        }
    }
}

/// Petit bosquet (2 ou 3 arbres) sur une plaine.
pub fn arbres(x: f32, y: f32, r: f32, h: u32, feuillage: Color) {
    if r < 6.0 {
        return;
    }
    let n = 2 + (h % 2) as usize;
    for k in 0..n {
        let hk = h.wrapping_mul(2_654_435_761).wrapping_add(k as u32 * 97);
        let dx = ((hk % 100) as f32 / 100.0 - 0.5) * r * 0.9;
        let dy = (((hk >> 8) % 100) as f32 / 100.0 - 0.5) * r * 0.6;
        let s = r * (0.17 + ((hk >> 16) % 50) as f32 / 600.0);
        let (px, py) = (x + dx, y + dy);
        draw_circle(px + s * 0.3, py + s * 0.55, s * 0.9, Color::new(0.0, 0.0, 0.0, 0.18));
        draw_rectangle(px - s * 0.12, py, s * 0.24, s * 0.7, Color::new(0.35, 0.24, 0.14, 1.0));
        draw_circle(px, py - s * 0.15, s, assombrir(feuillage, 0.30));
        draw_circle(px - s * 0.2, py - s * 0.35, s * 0.62, assombrir(feuillage, 0.12));
    }
}

/// Montagne a deux sommets : face eclairee a gauche, face a l'ombre a droite, neige au sommet.
pub fn montagne(x: f32, y: f32, r: f32, roche: Color, neige: bool) {
    let pic = |cx: f32, h: f32, l: f32| {
        let top = vec2(cx, y + r * 0.45 - h);
        let g = vec2(cx - l, y + r * 0.45);
        let d = vec2(cx + l, y + r * 0.45);
        let bas = vec2(cx + l * 0.1, y + r * 0.45);
        draw_triangle(top, g, bas, eclaircir(roche, 0.12));
        draw_triangle(top, bas, d, assombrir(roche, 0.28));
        if neige {
            let k = 0.32;
            let n1 = top + (g - top) * k;
            let n2 = top + (bas - top) * k;
            let n3 = top + (d - top) * k;
            draw_triangle(top, n1, n2, Color::new(0.97, 0.97, 1.0, 1.0));
            draw_triangle(top, n2, n3, Color::new(0.80, 0.84, 0.92, 1.0));
        }
    };
    pic(x + r * 0.28, r * 0.62, r * 0.38);
    pic(x - r * 0.12, r * 0.85, r * 0.52);
}

// ---------------------------------------------------------------- lieux

/// Un chateau a la couleur de son proprietaire : plus de tours quand le niveau monte.
pub fn chateau(x: f32, y: f32, s: f32, col: Color, niveau: u32) {
    let pierre = Color::new(0.80, 0.78, 0.72, 1.0);
    let pierre_ombre = Color::new(0.58, 0.56, 0.52, 1.0);
    let toit = assombrir(col, 0.15);
    // ombre au sol
    draw_ellipse(x + s * 0.08, y + s * 0.55, s * 1.05, s * 0.28, 0.0, Color::new(0.0, 0.0, 0.0, 0.35));
    // muraille
    let (mw, mh) = (s * 1.5, s * 0.55);
    draw_rectangle(x - mw / 2.0, y + s * 0.5 - mh, mw, mh, pierre);
    draw_rectangle(x + mw * 0.1, y + s * 0.5 - mh, mw * 0.4, mh, pierre_ombre);
    for k in 0..5 {
        let cx = x - mw / 2.0 + k as f32 * mw / 4.5;
        draw_rectangle(cx, y + s * 0.5 - mh - s * 0.12, mw / 9.0, s * 0.12, pierre);
    }
    // tours : 2 au niveau 1, 3 au niveau 5, 4 au niveau 10
    let tours = if niveau >= 10 { 4 } else if niveau >= 5 { 3 } else { 2 };
    let positions: &[f32] = match tours {
        2 => &[-0.62, 0.62],
        3 => &[-0.68, 0.0, 0.68],
        _ => &[-0.72, -0.26, 0.26, 0.72],
    };
    for (k, px) in positions.iter().enumerate() {
        let centre = tours == 3 && k == 1;
        let th = if centre { s * 1.15 } else { s * 0.85 };
        let tw = s * 0.36;
        let tx = x + px * s;
        let base = y + s * 0.5;
        draw_rectangle(tx - tw / 2.0, base - th, tw, th, pierre);
        draw_rectangle(tx, base - th, tw / 2.0, th, pierre_ombre);
        // toit pointu a la couleur de la nation
        draw_triangle(vec2(tx - tw * 0.65, base - th), vec2(tx + tw * 0.65, base - th), vec2(tx, base - th - s * 0.42), toit);
        draw_triangle(vec2(tx, base - th), vec2(tx + tw * 0.65, base - th), vec2(tx, base - th - s * 0.42), assombrir(toit, 0.25));
    }
    // porte
    draw_rectangle(x - s * 0.13, y + s * 0.5 - s * 0.3, s * 0.26, s * 0.3, Color::new(0.20, 0.14, 0.10, 1.0));
    // drapeau sur la tour la plus haute
    let fx = x + positions[positions.len() / 2] * s;
    let haut = y + s * 0.5 - (if tours == 3 { s * 1.15 } else { s * 0.85 }) - s * 0.42;
    draw_line(fx, haut, fx, haut - s * 0.45, (s * 0.06).max(1.0), Color::new(0.2, 0.2, 0.2, 1.0));
    draw_triangle(vec2(fx, haut - s * 0.45), vec2(fx, haut - s * 0.22), vec2(fx + s * 0.38, haut - s * 0.34), eclaircir(col, 0.1));
}

/// Un astre (planete, systeme, galaxie) : sphere ombree, anneau au-dela du niveau 5.
pub fn astre(x: f32, y: f32, s: f32, col: Color, niveau: u32, temps: f32) {
    draw_circle(x, y, s * 1.35, alpha(col, 0.10));
    draw_circle(x, y, s * 1.12, alpha(col, 0.16));
    if niveau >= 5 {
        let a = temps * 0.4;
        draw_ellipse_lines(x, y, s * 1.7, s * 0.45, a.sin() * 8.0, (s * 0.12).max(1.2), alpha(eclaircir(col, 0.4), 0.8));
    }
    draw_circle(x, y, s, assombrir(col, 0.35));
    draw_circle(x - s * 0.12, y - s * 0.12, s * 0.86, col);
    draw_circle(x - s * 0.32, y - s * 0.34, s * 0.38, alpha(eclaircir(col, 0.6), 0.55));
    if niveau >= 10 {
        let a = temps * 1.2;
        draw_circle(x + a.cos() * s * 1.5, y + a.sin() * s * 0.5, (s * 0.18).max(1.5), Color::new(0.9, 0.9, 0.95, 1.0));
    }
}

/// Pastille arrondie avec un nombre (soldats, niveau...).
pub fn pastille(txt: &str, x: f32, y: f32, taille: f32, fond: Color, texte: Color) {
    let d = mesurer_style(txt, taille, Style::Gras);
    let h = taille * 0.95;
    let w = d.width + h * 0.7;
    rect_arrondi(x - w / 2.0, y - h / 2.0, w, h, h / 2.0, fond);
    ecrire_style(txt, x - d.width / 2.0, y + d.offset_y / 2.0 - 1.0, taille, texte, Style::Gras);
}

/// Badge rond du niveau.
pub fn badge_niveau(x: f32, y: f32, s: f32, niveau: u32, col: Color) {
    draw_circle(x, y, s + 1.5, Color::new(0.05, 0.05, 0.07, 1.0));
    draw_circle(x, y, s, col);
    draw_circle(x - s * 0.25, y - s * 0.3, s * 0.45, alpha(WHITE, 0.25));
    let t = format!("{niveau}");
    let taille = s * 1.45;
    let d = mesurer_style(&t, taille, Style::Gras);
    let lum = col.r * 0.3 + col.g * 0.59 + col.b * 0.11;
    let ct = if lum > 0.55 { Color::new(0.05, 0.05, 0.07, 1.0) } else { WHITE };
    ecrire_style(&t, x - d.width / 2.0, y + d.offset_y / 2.0 - 0.5, taille, ct, Style::Gras);
}

/// Armee en marche : ecusson a la couleur de la nation (ou vaisseau dans l'espace).
pub fn armee(x: f32, y: f32, s: f32, col: Color, dir: Vec2, espace: bool) {
    draw_ellipse(x + 2.0, y + s * 0.9, s * 0.8, s * 0.25, 0.0, Color::new(0.0, 0.0, 0.0, 0.3));
    if espace {
        let d = if dir.length() > 0.0 { dir.normalize() } else { vec2(1.0, 0.0) };
        let p = vec2(-d.y, d.x);
        let c = vec2(x, y);
        let nez = c + d * s * 1.2;
        let g = c - d * s * 0.8 + p * s * 0.75;
        let dr = c - d * s * 0.8 - p * s * 0.75;
        draw_circle(c.x - d.x * s, c.y - d.y * s, s * 0.45, Color::new(1.0, 0.75, 0.3, 0.6));
        draw_triangle(nez, g, dr, Color::new(0.05, 0.05, 0.07, 1.0));
        draw_triangle(c + d * s * 0.95, c - d * s * 0.6 + p * s * 0.55, c - d * s * 0.6 - p * s * 0.55, col);
    } else {
        draw_circle(x, y, s + 2.0, Color::new(0.05, 0.05, 0.07, 1.0));
        draw_triangle(vec2(x - s - 2.0, y), vec2(x + s + 2.0, y), vec2(x, y + s * 1.6 + 2.0), Color::new(0.05, 0.05, 0.07, 1.0));
        draw_circle(x, y, s, col);
        draw_triangle(vec2(x - s, y), vec2(x + s, y), vec2(x, y + s * 1.6), col);
        draw_circle(x - s * 0.3, y - s * 0.3, s * 0.4, alpha(WHITE, 0.3));
    }
}

// ---------------------------------------------------------------- interface

pub fn rect_arrondi(x: f32, y: f32, w: f32, h: f32, r: f32, col: Color) {
    let r = r.min(w / 2.0).min(h / 2.0);
    draw_rectangle(x + r, y, w - 2.0 * r, h, col);
    draw_rectangle(x, y + r, r, h - 2.0 * r, col);
    draw_rectangle(x + w - r, y + r, r, h - 2.0 * r, col);
    for (cx, cy) in [(x + r, y + r), (x + w - r, y + r), (x + r, y + h - r), (x + w - r, y + h - r)] {
        // quart de disque : un disque entier serait double-teinte la ou les rectangles le recouvrent
        draw_sector(cx, cy, r, col, quart(cx, cy, x, y, w, h));
    }
}

fn quart(cx: f32, cy: f32, x: f32, y: f32, w: f32, h: f32) -> f32 {
    let gauche = cx < x + w / 2.0;
    let haut = cy < y + h / 2.0;
    match (gauche, haut) {
        (true, true) => 180.0,
        (false, true) => 270.0,
        (false, false) => 0.0,
        (true, false) => 90.0,
    }
}

fn draw_sector(cx: f32, cy: f32, r: f32, col: Color, debut_deg: f32) {
    let n = 6;
    for k in 0..n {
        let a0 = (debut_deg + 90.0 * k as f32 / n as f32).to_radians();
        let a1 = (debut_deg + 90.0 * (k + 1) as f32 / n as f32).to_radians();
        draw_triangle(vec2(cx, cy), vec2(cx + r * a0.cos(), cy + r * a0.sin()), vec2(cx + r * a1.cos(), cy + r * a1.sin()), col);
    }
}

pub fn rect_arrondi_contour(x: f32, y: f32, w: f32, h: f32, r: f32, ep: f32, col: Color) {
    let r = r.min(w / 2.0).min(h / 2.0);
    draw_line(x + r, y, x + w - r, y, ep, col);
    draw_line(x + r, y + h, x + w - r, y + h, ep, col);
    draw_line(x, y + r, x, y + h - r, ep, col);
    draw_line(x + w, y + r, x + w, y + h - r, ep, col);
    for (cx, cy) in [(x + r, y + r), (x + w - r, y + r), (x + r, y + h - r), (x + w - r, y + h - r)] {
        let d = quart(cx, cy, x, y, w, h);
        for k in 0..6 {
            let a0 = (d + 15.0 * k as f32).to_radians();
            let a1 = (d + 15.0 * (k + 1) as f32).to_radians();
            draw_line(cx + r * a0.cos(), cy + r * a0.sin(), cx + r * a1.cos(), cy + r * a1.sin(), ep, col);
        }
    }
}

/// Degrade vertical (haut -> bas) sur un rectangle.
pub fn degrade(x: f32, y: f32, w: f32, h: f32, haut: Color, bas: Color) {
    let v = |px: f32, py: f32, c: Color| Vertex::new(px, py, 0.0, 0.0, 0.0, c);
    let mesh = Mesh {
        vertices: vec![v(x, y, haut), v(x + w, y, haut), v(x + w, y + h, bas), v(x, y + h, bas)],
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: None,
    };
    draw_mesh(&mesh);
}

/// Assombrit les bords de l'ecran : l'oeil va au centre.
pub fn vignette(x: f32, y: f32, w: f32, h: f32, force: f32) {
    let noir = Color::new(0.0, 0.0, 0.0, force);
    let rien = Color::new(0.0, 0.0, 0.0, 0.0);
    let b = (w.min(h) * 0.22).max(40.0);
    let v = |px: f32, py: f32, c: Color| Vertex::new(px, py, 0.0, 0.0, 0.0, c);
    // 4 bandes en trapeze, opaques au bord, transparentes vers l'interieur
    let (x1, y1) = (x + w, y + h);
    let mesh = Mesh {
        vertices: vec![
            v(x, y, noir),
            v(x1, y, noir),
            v(x1, y1, noir),
            v(x, y1, noir),
            v(x + b, y + b, rien),
            v(x1 - b, y + b, rien),
            v(x1 - b, y1 - b, rien),
            v(x + b, y1 - b, rien),
        ],
        indices: vec![0, 1, 5, 0, 5, 4, 1, 2, 6, 1, 6, 5, 2, 3, 7, 2, 7, 6, 3, 0, 4, 3, 4, 7],
        texture: None,
    };
    draw_mesh(&mesh);
}

// ---------------------------------------------------------------- effets

struct Particule {
    pos: Vec2,
    vit: Vec2,
    vie: f32,
    duree: f32,
    col: Color,
    taille: f32,
}

struct Onde {
    pos: Vec2,
    vie: f32,
    duree: f32,
    col: Color,
    rayon: f32,
}

/// Etincelles et ondes de choc, en coordonnees du monde (elles suivent la camera).
#[derive(Default)]
pub struct Effets {
    particules: Vec<Particule>,
    ondes: Vec<Onde>,
    graine: u32,
}

impl Effets {
    fn alea(&mut self) -> f32 {
        self.graine = self.graine.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.graine >> 8) as f32 / (1u32 << 24) as f32
    }

    /// Un combat : des etincelles ; une capture : en plus une onde et des confettis a la couleur du vainqueur.
    pub fn combat(&mut self, pos: Vec2, col: Color, capture: bool, echelle: f32) {
        let n = if capture { 26 } else { 12 };
        for _ in 0..n {
            let a = self.alea() * std::f32::consts::TAU;
            let v = (20.0 + self.alea() * 60.0) * echelle;
            let c = if self.alea() < 0.5 { Color::new(1.0, 0.85, 0.4, 1.0) } else { col };
            let duree = 0.5 + self.alea() * 0.5;
            let taille = (1.5 + self.alea() * 2.0) * echelle;
            self.particules.push(Particule { pos, vit: vec2(a.cos(), a.sin()) * v, vie: 0.0, duree, col: c, taille });
        }
        if capture {
            self.ondes.push(Onde { pos, vie: 0.0, duree: 0.9, col, rayon: 40.0 * echelle });
            self.ondes.push(Onde { pos, vie: -0.15, duree: 0.9, col: WHITE, rayon: 28.0 * echelle });
        }
        if self.particules.len() > 600 {
            let trop = self.particules.len() - 600;
            self.particules.drain(0..trop);
        }
    }

    pub fn avancer(&mut self, dt: f32) {
        for p in &mut self.particules {
            p.vie += dt;
            p.pos += p.vit * dt;
            p.vit *= 1.0 - (3.0 * dt).min(0.9);
        }
        self.particules.retain(|p| p.vie < p.duree);
        for o in &mut self.ondes {
            o.vie += dt;
        }
        self.ondes.retain(|o| o.vie < o.duree);
    }

    /// `vers_ecran` : monde -> ecran ; `zoom` : taille des effets a l'ecran.
    pub fn dessiner(&self, vers_ecran: impl Fn(Vec2) -> Vec2, zoom: f32) {
        for o in &self.ondes {
            if o.vie < 0.0 {
                continue;
            }
            let k = o.vie / o.duree;
            let p = vers_ecran(o.pos);
            draw_circle_lines(p.x, p.y, o.rayon * zoom * (0.3 + k), (4.0 * (1.0 - k)).max(0.5) * zoom.max(0.6), alpha(o.col, 0.9 * (1.0 - k)));
        }
        for q in &self.particules {
            let k = q.vie / q.duree;
            let p = vers_ecran(q.pos);
            draw_circle(p.x, p.y, q.taille * zoom.max(0.5) * (1.0 - k * 0.5), alpha(q.col, 1.0 - k));
        }
    }
}

// ---------------------------------------------------------------- commandant et objets

/// Portrait du commandant : buste casque, a la couleur de la nation.
pub fn portrait(x: f32, y: f32, s: f32, col: Color) {
    let peau = Color::new(0.93, 0.78, 0.62, 1.0);
    let metal = Color::new(0.72, 0.74, 0.80, 1.0);
    // epaules / cape
    draw_ellipse(x, y + s * 0.72, s * 0.78, s * 0.42, 0.0, assombrir(col, 0.2));
    draw_ellipse(x, y + s * 0.66, s * 0.62, s * 0.32, 0.0, metal);
    // visage
    draw_circle(x, y + s * 0.05, s * 0.34, peau);
    // casque
    draw_triangle(vec2(x - s * 0.40, y - s * 0.02), vec2(x + s * 0.40, y - s * 0.02), vec2(x, y - s * 0.55), metal);
    draw_rectangle(x - s * 0.40, y - s * 0.10, s * 0.80, s * 0.14, assombrir(metal, 0.15));
    draw_rectangle(x - s * 0.05, y - s * 0.10, s * 0.10, s * 0.30, assombrir(metal, 0.25));
    // panache a la couleur de la nation
    draw_triangle(vec2(x, y - s * 0.52), vec2(x + s * 0.12, y - s * 0.75), vec2(x + s * 0.30, y - s * 0.45), col);
    // yeux
    draw_circle(x - s * 0.12, y + s * 0.08, s * 0.035, Color::new(0.1, 0.1, 0.1, 1.0));
    draw_circle(x + s * 0.12, y + s * 0.08, s * 0.035, Color::new(0.1, 0.1, 0.1, 1.0));
}

/// Silhouette en pied du commandant (fenetre du commandant), hauteur `h`, pieds en `y`.
pub fn silhouette(x: f32, y: f32, h: f32, col: Color) {
    let c = Color::new(0.17, 0.19, 0.25, 1.0);
    let clair = Color::new(0.24, 0.27, 0.34, 1.0);
    let u = h / 10.0;
    // ombre au sol
    draw_ellipse(x, y, u * 2.6, u * 0.45, 0.0, Color::new(0.0, 0.0, 0.0, 0.35));
    // jambes et pieds
    rect_arrondi(x - u * 1.25, y - u * 4.3, u * 1.1, u * 4.0, u * 0.4, c);
    rect_arrondi(x + u * 0.15, y - u * 4.3, u * 1.1, u * 4.0, u * 0.4, c);
    rect_arrondi(x - u * 1.55, y - u * 0.75, u * 1.5, u * 0.75, u * 0.3, clair);
    rect_arrondi(x + u * 0.05, y - u * 0.75, u * 1.5, u * 0.75, u * 0.3, clair);
    // bras
    rect_arrondi(x - u * 2.45, y - u * 7.5, u * 0.95, u * 3.8, u * 0.45, c);
    rect_arrondi(x + u * 1.5, y - u * 7.5, u * 0.95, u * 3.8, u * 0.45, c);
    draw_circle(x - u * 1.97, y - u * 3.75, u * 0.5, clair);
    draw_circle(x + u * 1.97, y - u * 3.75, u * 0.5, clair);
    // torse et tabard aux couleurs de la nation
    rect_arrondi(x - u * 1.55, y - u * 7.9, u * 3.1, u * 4.0, u * 0.6, clair);
    rect_arrondi(x - u * 0.9, y - u * 7.4, u * 1.8, u * 3.9, u * 0.3, alpha(col, 0.55));
    draw_rectangle(x - u * 1.5, y - u * 4.5, u * 3.0, u * 0.35, Color::new(0.45, 0.33, 0.18, 1.0)); // ceinture
    // epaulieres
    draw_circle(x - u * 1.6, y - u * 7.5, u * 0.7, clair);
    draw_circle(x + u * 1.6, y - u * 7.5, u * 0.7, clair);
    // tete
    rect_arrondi(x - u * 0.35, y - u * 8.4, u * 0.7, u * 0.6, u * 0.2, c);
    draw_circle(x, y - u * 9.05, u * 0.85, clair);
}

/// Icone d'un emplacement d'equipement (couleur = rarete, ou gris si vide).
pub fn icone_objet(e: crate::commandant::Emplacement, x: f32, y: f32, s: f32, col: Color) {
    use crate::commandant::Emplacement;
    let sombre = assombrir(col, 0.35);
    match e {
        Emplacement::Casque => {
            draw_circle(x, y + s * 0.05, s * 0.42, col);
            draw_rectangle(x - s * 0.42, y + s * 0.05, s * 0.84, s * 0.32, col);
            draw_rectangle(x - s * 0.30, y + s * 0.02, s * 0.60, s * 0.10, sombre);
            draw_rectangle(x - s * 0.05, y + s * 0.02, s * 0.10, s * 0.32, sombre);
        }
        Emplacement::Plastron => {
            draw_rectangle(x - s * 0.36, y - s * 0.30, s * 0.72, s * 0.70, col);
            draw_triangle(vec2(x - s * 0.36, y - s * 0.30), vec2(x - s * 0.55, y - s * 0.05), vec2(x - s * 0.36, y + s * 0.05), col);
            draw_triangle(vec2(x + s * 0.36, y - s * 0.30), vec2(x + s * 0.55, y - s * 0.05), vec2(x + s * 0.36, y + s * 0.05), col);
            draw_triangle(vec2(x - s * 0.15, y - s * 0.30), vec2(x + s * 0.15, y - s * 0.30), vec2(x, y - s * 0.10), sombre);
            draw_line(x, y - s * 0.1, x, y + s * 0.38, (s * 0.05).max(1.0), sombre);
        }
        Emplacement::Arme => {
            // epee en diagonale
            let a = vec2(x - s * 0.38, y + s * 0.38);
            let b = vec2(x + s * 0.40, y - s * 0.40);
            draw_line(a.x, a.y, b.x, b.y, s * 0.14, col);
            draw_triangle(b + vec2(-s * 0.07, -s * 0.07), b + vec2(s * 0.10, -s * 0.10), b + vec2(s * 0.07, s * 0.07), col);
            draw_line(x - s * 0.34, y + s * 0.10, x - s * 0.10, y + s * 0.34, s * 0.10, sombre);
            draw_circle(a.x, a.y, s * 0.08, sombre);
        }
        Emplacement::Pantalon => {
            draw_rectangle(x - s * 0.36, y - s * 0.36, s * 0.72, s * 0.20, col);
            draw_triangle(vec2(x - s * 0.36, y - s * 0.16), vec2(x, y - s * 0.16), vec2(x - s * 0.30, y + s * 0.42), col);
            draw_triangle(vec2(x - s * 0.36, y - s * 0.16), vec2(x - s * 0.30, y + s * 0.42), vec2(x - s * 0.44, y + s * 0.42), col);
            draw_triangle(vec2(x + s * 0.36, y - s * 0.16), vec2(x, y - s * 0.16), vec2(x + s * 0.30, y + s * 0.42), col);
            draw_triangle(vec2(x + s * 0.36, y - s * 0.16), vec2(x + s * 0.30, y + s * 0.42), vec2(x + s * 0.44, y + s * 0.42), col);
            draw_rectangle(x - s * 0.36, y - s * 0.36, s * 0.72, s * 0.06, sombre);
        }
        Emplacement::Bottes => {
            for dx in [-0.22, 0.22] {
                let bx = x + dx * s;
                draw_rectangle(bx - s * 0.13, y - s * 0.38, s * 0.26, s * 0.60, col);
                draw_rectangle(bx - s * 0.13, y + s * 0.16, s * 0.40, s * 0.20, col);
                draw_rectangle(bx - s * 0.13, y + s * 0.30, s * 0.40, s * 0.06, sombre);
            }
        }
    }
}

/// Coffre au tresor. `ouverture` : 0 = ferme, 1 = couvercle leve.
pub fn coffre(x: f32, y: f32, s: f32, ouverture: f32, lueur: f32) {
    let bois = Color::new(0.55, 0.33, 0.15, 1.0);
    let bois_sombre = Color::new(0.38, 0.22, 0.10, 1.0);
    let or = Color::new(0.98, 0.80, 0.25, 1.0);
    if lueur > 0.0 {
        for k in 0..4 {
            let r = s * (1.0 + k as f32 * 0.35);
            draw_circle(x, y - s * 0.1, r, Color::new(1.0, 0.85, 0.35, 0.10 * lueur));
        }
    }
    draw_ellipse(x, y + s * 0.55, s * 0.9, s * 0.2, 0.0, Color::new(0.0, 0.0, 0.0, 0.35));
    // caisse
    draw_rectangle(x - s * 0.75, y - s * 0.15, s * 1.5, s * 0.7, bois);
    draw_rectangle(x - s * 0.75, y + s * 0.35, s * 1.5, s * 0.2, bois_sombre);
    draw_rectangle(x - s * 0.08, y - s * 0.15, s * 0.16, s * 0.7, or);
    // couvercle (monte et recule quand il s'ouvre)
    let lev = ouverture * s * 0.55;
    if ouverture > 0.05 {
        draw_rectangle(x - s * 0.7, y - s * 0.2, s * 1.4, s * 0.08, Color::new(1.0, 0.95, 0.6, 0.9 * ouverture));
    }
    draw_rectangle(x - s * 0.78, y - s * 0.55 - lev, s * 1.56, s * 0.40, bois);
    draw_circle(x - s * 0.78 + s * 0.2, y - s * 0.35 - lev, s * 0.20, bois);
    draw_rectangle(x - s * 0.78, y - s * 0.55 - lev, s * 1.56, s * 0.08, bois_sombre);
    draw_rectangle(x - s * 0.08, y - s * 0.55 - lev, s * 0.16, s * 0.40, or);
    draw_rectangle(x - s * 0.14, y - s * 0.22 - lev * 0.2, s * 0.28, s * 0.18, or);
}
