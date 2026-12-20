//! Reseau de liaisons commun a l'archipel et aux echelles de l'espace :
//! des lieux relies par des routes droites (ponts, routes spatiales) qui ne se croisent pas,
//! 6 max par lieu, qui ne frolent ni un autre lieu ni un obstacle (soleil, nebuleuse...).

use crate::alea::Alea;
use crate::carte::{Carte, Case, Terrain};
use crate::echelle::{Liaison, Liaisons};

/// Distance monde entre deux cases voisines (taille 1).
pub const CASE: f32 = 1.732_050_8;

/// Position monde d'une case (taille 1).
pub fn pos(c: Case) -> (f32, f32) {
    c.centre(1.0)
}

fn orient(a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> f32 {
    (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
}

/// Vrai si les segments [a,b] et [c,d] se croisent (hors extremites communes).
fn se_croisent(a: (f32, f32), b: (f32, f32), c: (f32, f32), d: (f32, f32)) -> bool {
    let (o1, o2) = (orient(a, b, c), orient(a, b, d));
    let (o3, o4) = (orient(c, d, a), orient(c, d, b));
    o1 * o2 < 0.0 && o3 * o4 < 0.0
}

pub(crate) fn dist_point_segment(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l2 = dx * dx + dy * dy;
    let t = if l2 == 0.0 { 0.0 } else { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0) };
    let (x, y) = (a.0 + dx * t, a.1 + dy * t);
    ((p.0 - x).powi(2) + (p.1 - y).powi(2)).sqrt()
}

/// Angle (en degres) entre deux routes qui partent du meme point.
fn angle(o: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (ux, uy) = (a.0 - o.0, a.1 - o.1);
    let (vx, vy) = (b.0 - o.0, b.1 - o.1);
    let c = (ux * vx + uy * vy) / ((ux * ux + uy * uy).sqrt() * (vx * vx + vy * vy).sqrt()).max(1e-6);
    c.clamp(-1.0, 1.0).acos().to_degrees()
}

pub fn connexe(n: usize, aretes: &[(usize, usize)]) -> bool {
    let mut vu = vec![false; n];
    let mut pile = vec![0];
    vu[0] = true;
    while let Some(i) = pile.pop() {
        for &(a, b) in aretes {
            let v = if a == i { b } else if b == i { a } else { continue };
            if !vu[v] {
                vu[v] = true;
                pile.push(v);
            }
        }
    }
    vu.into_iter().all(|x| x)
}

/// Met les IA (lieux 1..=nb_ia) le plus loin possible de toi (lieu 0) et entre elles.
pub fn eloigner_ia(centres: &mut [Case], nb_ia: usize) {
    let n = centres.len();
    for k in 1..=nb_ia.min(n.saturating_sub(1)) {
        let loin = (k..n).max_by_key(|&i| (0..k).map(|j| centres[j].distance(centres[i])).min().unwrap_or(0)).unwrap();
        centres.swap(k, loin);
    }
}

/// Choisit les routes : de la plus courte a la plus longue (jusqu'a `dmax`, distance monde),
/// sans croisement, `ponts_max` par lieu, sans frôler un autre lieu ni un obstacle,
/// et pas deux routes collees. Puis on en retire `retires_pct` % au hasard
/// (en gardant tout relie et 2 routes min par lieu). None si le reseau n'est pas relie.
pub fn relier(
    centres: &[Case],
    rayons: &[i32],
    obstacles: &[(Case, i32)],
    dmax: f32,
    ponts_max: usize,
    retires_pct: f32,
    alea: &mut Alea,
) -> Option<Vec<(usize, usize)>> {
    let n = centres.len();
    let p: Vec<(f32, f32)> = centres.iter().map(|c| pos(*c)).collect();
    let mut paires: Vec<(f32, usize, usize)> = Vec::new();
    for i in 0..n {
        for j in i + 1..n {
            let d = ((p[i].0 - p[j].0).powi(2) + (p[i].1 - p[j].1).powi(2)).sqrt();
            if d <= dmax {
                paires.push((d, i, j));
            }
        }
    }
    paires.sort_by(|a, b| a.0.total_cmp(&b.0));
    let ponts_max = ponts_max.clamp(1, 6);
    let mut aretes: Vec<(usize, usize)> = Vec::new();
    let degre = |aretes: &[(usize, usize)], i: usize| aretes.iter().filter(|(a, b)| *a == i || *b == i).count();
    for &(_, i, j) in &paires {
        if degre(&aretes, i) >= ponts_max || degre(&aretes, j) >= ponts_max {
            continue;
        }
        if aretes.iter().any(|&(a, b)| a != i && a != j && b != i && b != j && se_croisent(p[i], p[j], p[a], p[b])) {
            continue;
        }
        if (0..n).any(|k| k != i && k != j && dist_point_segment(p[k], p[i], p[j]) < (rayons[k] as f32 + 1.5) * CASE) {
            continue;
        }
        if obstacles.iter().any(|&(o, r)| dist_point_segment(pos(o), p[i], p[j]) < (r as f32 + 1.5) * CASE) {
            continue;
        }
        let trop_serre = aretes.iter().any(|&(a, b)| {
            let partage = |x: usize| (x == a || x == b).then(|| if x == a { b } else { a });
            [(i, j), (j, i)].iter().any(|&(o, autre)| partage(o).is_some_and(|v| angle(p[o], p[autre], p[v]) < 28.0))
        });
        if trop_serre {
            continue;
        }
        aretes.push((i, j));
    }
    if !connexe(n, &aretes) {
        return None;
    }
    let a_retirer = (aretes.len() as f32 * retires_pct.clamp(0.0, 80.0) / 100.0) as usize;
    let mut ordre: Vec<usize> = (0..aretes.len()).collect();
    alea.melanger(&mut ordre);
    let mut retires = vec![false; aretes.len()];
    let mut n_retires = 0;
    for k in ordre {
        if n_retires >= a_retirer {
            break;
        }
        retires[k] = true;
        let reste: Vec<(usize, usize)> = (0..aretes.len()).filter(|&x| !retires[x]).map(|x| aretes[x]).collect();
        let (a, b) = aretes[k];
        if connexe(n, &reste) && degre(&reste, a) >= 2 && degre(&reste, b) >= 2 {
            n_retires += 1;
        } else {
            retires[k] = false;
        }
    }
    Some((0..aretes.len()).filter(|&x| !retires[x]).map(|x| aretes[x]).collect())
}

/// Pose les routes en hexagones de plaine (sur l'ocean / le vide) et renvoie les liaisons,
/// plus le masque des cases de route posees sur le vide (pour les dessiner a part).
pub fn poser_routes(carte: &mut Carte, centres: &[Case], aretes: &[(usize, usize)]) -> (Liaisons, Vec<bool>) {
    let mut route = vec![false; carte.cases.len()];
    let liens: Vec<Liaison> = aretes.iter().map(|&(a, b)| Liaison { a, b, cases: centres[a].ligne(centres[b]) }).collect();
    for l in &liens {
        for &c in &l.cases {
            if !carte.dans(c) {
                continue;
            }
            if carte.terrain(c) != Terrain::Plaine {
                route[(c.row * carte.largeur + c.col) as usize] = true;
            }
            carte.poser(c, Terrain::Plaine);
        }
    }
    (Liaisons { liens, libre: false }, route)
}
