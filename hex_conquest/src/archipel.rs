//! Echelle 2 : l'archipel.
//!
//! Quand toute l'ile est conquise, on "dezoome" : l'ile entiere devient UNE ile d'un archipel,
//! reliee aux autres iles par des ponts (6 max par ile, un par cote de l'hexagone).
//!
//! - Chaque ile se joue comme une ville (niveau, soldats, production, rempart).
//! - Les armees ne passent QUE par les ponts, et seulement a travers TES iles :
//!   pour attaquer une ile il faut un pont depuis une ile a toi.
//! - Le passage d'une echelle a l'autre (rendement garde, meme ratio) est dans `echelle.rs`.

use crate::alea::Alea;
use crate::carte::{Carte, Case, Terrain};
use crate::config::ArchipelConfig;
use crate::echelle::{Empreinte, Liaison, Liaisons};

/// Distance monde entre deux cases voisines (taille 1).
const CASE: f32 = 1.732_050_8;

/// Position monde d'une case (taille 1), pour la geometrie des ponts.
fn pos(c: Case) -> (f32, f32) {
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

fn dist_point_segment(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l2 = dx * dx + dy * dy;
    let t = if l2 == 0.0 { 0.0 } else { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0) };
    let (x, y) = (a.0 + dx * t, a.1 + dy * t);
    ((p.0 - x).powi(2) + (p.1 - y).powi(2)).sqrt()
}

/// Angle (en degres) entre deux ponts qui partent du meme point.
fn angle(o: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (ux, uy) = (a.0 - o.0, a.1 - o.1);
    let (vx, vy) = (b.0 - o.0, b.1 - o.1);
    let c = (ux * vx + uy * vy) / ((ux * ux + uy * uy).sqrt() * (vx * vx + vy * vy).sqrt()).max(1e-6);
    c.clamp(-1.0, 1.0).acos().to_degrees()
}

fn connexe(n: usize, aretes: &[(usize, usize)]) -> bool {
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

/// Genere la carte de l'archipel : `nb_iles` iles (la 0 au joueur, les 1..=nb_ia aux IA,
/// le plus loin possible), reliees par des ponts qui ne se croisent pas.
/// Renvoie None si la generation echoue (on reessaie avec un autre tirage).
///
/// Ton ile (la 0) est au milieu, plus grande (`rayon_capitale`) et, avec une `empreinte`,
/// a la forme de l'ile que tu viens de conquerir.
pub fn generer(cfg: &ArchipelConfig, nb_iles: usize, nb_ia: usize, empreinte: Option<&Empreinte>, alea: &mut Alea) -> Option<(Carte, Vec<Case>, Liaisons)> {
    let (l, h) = (cfg.largeur.max(20), cfg.hauteur.max(16));
    let dmin = cfg.distance_min_iles.max(7);
    let r0 = cfg.rayon_capitale.clamp(2, 8);
    let marge = 4;
    // rayon max de chaque ile (pour l'ecart entre les ponts et les iles)
    let rayon_ile = |i: usize| if i == 0 { r0 } else { 3 };

    // 1. Centres des iles : la tienne au milieu, les autres assez loin d'elle et entre elles.
    let milieu = Case::new(l / 2, h / 2);
    let mut centres: Vec<Case> = vec![milieu];
    let mut essais = 0;
    while centres.len() < nb_iles {
        essais += 1;
        if essais > 4000 {
            return None;
        }
        let c = Case::new(
            marge + (alea.u64() % (l - 2 * marge) as u64) as i32,
            marge + (alea.u64() % (h - 2 * marge) as u64) as i32,
        );
        if centres.iter().all(|o| o.distance(c) >= dmin) && milieu.distance(c) >= r0 + 3 + 2 {
            centres.push(c);
        }
    }
    // Les IA le plus loin possible de toi et entre elles.
    for k in 1..=nb_ia {
        let loin = (k..nb_iles)
            .max_by_key(|&i| (0..k).map(|j| centres[j].distance(centres[i])).min().unwrap_or(0))
            .unwrap();
        centres.swap(k, loin);
    }

    // 2. Ponts : du plus court au plus long, sans croisement, 6 max par ile,
    //    sans frôler une autre ile, et pas deux ponts colles l'un a l'autre.
    let p: Vec<(f32, f32)> = centres.iter().map(|c| pos(*c)).collect();
    let mut paires: Vec<(f32, usize, usize)> = Vec::new();
    for i in 0..nb_iles {
        for j in i + 1..nb_iles {
            let d = ((p[i].0 - p[j].0).powi(2) + (p[i].1 - p[j].1).powi(2)).sqrt();
            if d <= 3.0 * dmin as f32 * CASE {
                paires.push((d, i, j));
            }
        }
    }
    paires.sort_by(|a, b| a.0.total_cmp(&b.0));
    let ponts_max = cfg.ponts_max.clamp(1, 6);
    let mut aretes: Vec<(usize, usize)> = Vec::new();
    let degre = |aretes: &[(usize, usize)], i: usize| aretes.iter().filter(|(a, b)| *a == i || *b == i).count();
    for &(_, i, j) in &paires {
        if degre(&aretes, i) >= ponts_max || degre(&aretes, j) >= ponts_max {
            continue;
        }
        if aretes.iter().any(|&(a, b)| a != i && a != j && b != i && b != j && se_croisent(p[i], p[j], p[a], p[b])) {
            continue;
        }
        if (0..nb_iles).any(|k| k != i && k != j && dist_point_segment(p[k], p[i], p[j]) < (rayon_ile(k) as f32 + 1.5) * CASE) {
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
    if !connexe(nb_iles, &aretes) {
        return None;
    }
    // On retire quelques ponts au hasard (en gardant tout relie et 2 ponts min par ile) :
    // ca cree des passages obliges et des iles "coffre-fort".
    let a_retirer = (aretes.len() as f32 * cfg.ponts_retires_pct.clamp(0.0, 80.0) / 100.0) as usize;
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
        if connexe(nb_iles, &reste) && degre(&reste, a) >= 2 && degre(&reste, b) >= 2 {
            n_retires += 1;
        } else {
            retires[k] = false;
        }
    }
    let aretes: Vec<(usize, usize)> = (0..aretes.len()).filter(|&x| !retires[x]).map(|x| aretes[x]).collect();

    // 3. Terre de chaque ile : la case centrale + un anneau, puis des bords irreguliers.
    //    Ton ile : l'ile conquise en reduit (memes cotes, memes montagnes).
    let mut cases = vec![Terrain::Ocean; (l * h) as usize];
    let mut ile_de_case = vec![None; (l * h) as usize];
    if let Some(e) = empreinte {
        let c = centres[0];
        let s = e.echelle_pour(r0 as f32);
        let (cx, cy) = c.centre(1.0);
        for row in (c.row - r0)..=(c.row + r0) {
            for col in (c.col - r0 - 1)..=(c.col + r0 + 1) {
                let x = Case::new(col, row);
                if x.distance(c) > r0 || col < 1 || row < 1 || col >= l - 1 || row >= h - 1 {
                    continue;
                }
                let (px, py) = x.centre(1.0);
                let t = if x.distance(c) <= 1 { Terrain::Plaine } else { e.terrain_a(px - cx, py - cy, s) };
                if t != Terrain::Ocean {
                    let k = (row * l + col) as usize;
                    cases[k] = t;
                    ile_de_case[k] = Some(0);
                }
            }
        }
    }
    for (i, &c) in centres.iter().enumerate() {
        if i == 0 && empreinte.is_some() {
            continue;
        }
        let rayon = if i == 0 { 3 } else { 2 + (alea.f32() < 0.5) as i32 };
        for row in (c.row - rayon)..=(c.row + rayon) {
            for col in (c.col - rayon - 1)..=(c.col + rayon + 1) {
                let x = Case::new(col, row);
                let d = x.distance(c);
                if d > rayon || col < 1 || row < 1 || col >= l - 1 || row >= h - 1 {
                    continue;
                }
                if d <= 1 || alea.f32() < if d == rayon { 0.6 } else { 0.9 } {
                    let k = (row * l + col) as usize;
                    cases[k] = Terrain::Plaine;
                    ile_de_case[k] = Some(i);
                }
            }
        }
    }

    let ponts: Vec<Liaison> = aretes.into_iter().map(|(a, b)| Liaison { a, b, cases: centres[a].ligne(centres[b]) }).collect();
    // Les ponts sont des hexagones de terre (verts) poses sur l'ocean, hors des iles.
    for p in &ponts {
        for c in &p.cases {
            let k = (c.row * l + c.col) as usize;
            // pont sur l'ocean, ou passage a travers une montagne de l'ile
            if ile_de_case[k].is_none() || cases[k] == Terrain::Montagne {
                cases[k] = Terrain::Plaine;
            }
        }
    }
    let carte = Carte { largeur: l, hauteur: h, cases };
    Some((carte, centres, Liaisons { liens: ponts }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::echelle::Echelle;
    use crate::jeu::{Jeu, Proprio};

    /// Une ile entierement conquise, prete pour le dezoom.
    fn ile_gagnee(seed: u64, nb_ia: usize) -> Jeu {
        let (mut cfg, _) = Config::charger();
        cfg.carte.seed = seed;
        let mut j = Jeu::nouveau(cfg, nb_ia);
        for (i, v) in j.villes.iter_mut().enumerate() {
            v.proprio = Proprio::Joueur;
            v.level = 1 + (i as u32 % 8);
        }
        j
    }

    #[test]
    fn archipel_genere_ponts_valides() {
        for seed in 1..40 {
            let nb_ia = crate::jeu::CHOIX_IA[(seed % 4) as usize];
            let mut j = ile_gagnee(seed, nb_ia);
            assert_eq!(j.passer_echelle_suivante().unwrap(), Echelle::Archipel);
            let a = j.liaisons.as_ref().unwrap();
            assert_eq!(j.villes.len(), 25);
            assert_eq!(j.nb_villes(Proprio::Joueur), 1);
            for id in 0..nb_ia {
                assert_eq!(j.villes[id + 1].proprio, Proprio::Ia(id));
            }
            let aretes: Vec<(usize, usize)> = a.liens.iter().map(|p| (p.a, p.b)).collect();
            assert!(connexe(j.villes.len(), &aretes), "tout l'archipel doit etre relie");
            for i in 0..j.villes.len() {
                let n = a.nb(i);
                assert!((1..=6).contains(&n), "ile {i} : {n} ponts (1 a 6)");
            }
            for p in &a.liens {
                assert_eq!(p.cases[0], j.villes[p.a].case);
                assert_eq!(*p.cases.last().unwrap(), j.villes[p.b].case);
                assert!(p.cases.windows(2).all(|w| w[0].distance(w[1]) == 1), "pont continu");
            }
        }
    }

    #[test]
    fn rendement_garde_et_ratio() {
        let mut j = ile_gagnee(5, 2);
        let (u_avant, g_avant) = j.prod_totale();
        let troupes: f64 = j.villes.iter().map(|v| v.soldats).sum();
        assert_eq!(j.attaque_min_ia, 1000.0, "sur l'ile : 1000 minimum");
        assert_eq!(j.passer_echelle_suivante().unwrap(), Echelle::Archipel);
        assert_eq!(j.attaque_min_ia, troupes.floor(), "sur l'archipel : total des troupes a la fin de l'ile");
        let (u_apres, g_apres) = j.prod_totale();
        assert!((u_avant - u_apres).abs() < 1e-6, "meme production de soldats ({u_avant} -> {u_apres})");
        assert!((g_avant - g_apres).abs() < 1e-6, "meme production d'or");
        // meme ratio qu'au debut de l'ile : 2500 soldats contre 1000 par neutre, 2500 pour l'IA
        let m = j.mult;
        assert!(m > 1.0);
        assert!((j.villes[0].soldats - 2500.0 * m).abs() < 1e-6);
        assert!((j.villes[1].soldats - 2500.0 * m).abs() < 1e-6);
        assert!((j.or - 2500.0 * m).abs() < 1e-6);
        let neutre = j.villes.iter().find(|v| v.proprio == Proprio::Neutre).unwrap();
        assert!((neutre.soldats - 1000.0 * m).abs() < 1e-6);
        assert_eq!(j.cout_amelioration(0), Some(50.0 * m));
    }

    #[test]
    fn armees_seulement_par_les_ponts_et_tes_iles() {
        let mut j = ile_gagnee(9, 1);
        assert_eq!(j.passer_echelle_suivante().unwrap(), Echelle::Archipel);
        let a = j.liaisons.as_ref().unwrap();
        let voisins: Vec<usize> = a.liens.iter().filter_map(|p| p.autre(0)).collect();
        // une ile voisine : chemin = le pont
        let v = voisins[0];
        let ch = j.chemin(0, v).expect("pont direct");
        assert_eq!(ch.len(), a.liens.iter().find(|p| p.autre(0) == Some(v)).unwrap().cases.len());
        // une ile sans pont direct : impossible tant qu'on ne possede pas d'ile intermediaire
        let loin = (1..j.villes.len()).find(|i| !voisins.contains(i)).expect("une ile non voisine");
        assert!(j.chemin(0, loin).is_none(), "on ne traverse pas les iles des autres");
        // on possede toutes les iles sauf la cible : le chemin existe et reste continu
        for (i, v) in j.villes.iter_mut().enumerate() {
            if i != loin {
                v.proprio = Proprio::Joueur;
            }
        }
        let ch = j.chemin(0, loin).expect("passage par tes iles");
        assert!(ch.windows(2).all(|w| w[0].distance(w[1]) == 1));
        assert_eq!(ch[0], j.villes[0].case);
        assert_eq!(*ch.last().unwrap(), j.villes[loin].case);
    }

    #[test]
    fn ia_joue_sur_l_archipel() {
        let mut j = ile_gagnee(11, 5);
        assert_eq!(j.passer_echelle_suivante().unwrap(), Echelle::Archipel);
        let min = j.attaque_min_ia;
        for _ in 0..(64 * 600) {
            j.tick();
            assert!(j.armees.iter().all(|a| a.proprio == Proprio::Joueur || a.soldats >= min));
        }
        let prises = (0..5).map(|id| j.nb_villes(Proprio::Ia(id))).sum::<usize>();
        assert!(prises > 5, "les IA doivent conquerir des iles ({prises})");
    }
}
