//! Echelle 2 : l'archipel.
//!
//! Quand toute l'ile est conquise, on "dezoome" : l'ile entiere devient UNE ile d'un archipel,
//! reliee aux autres iles par des ponts (6 max par ile, un par cote de l'hexagone).
//!
//! - Chaque ile se joue comme une ville (niveau, soldats, production, rempart).
//! - Les armees ne passent QUE par les ponts, et seulement a travers TES iles :
//!   pour attaquer une ile il faut un pont depuis une ile a toi.
//! - Le rendement est garde : ton ile de depart produit autant que toutes tes villes reunies.
//!   Pour garder la sensation de recommencer, TOUT est multiplie par ce meme facteur
//!   (soldats neutres, depart des IA, or, couts d'amelioration) : meme ratio qu'au debut de l'ile.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::alea::Alea;
use crate::carte::{Carte, Case, Terrain};
use crate::config::ArchipelConfig;
use crate::jeu::{Jeu, Proprio, Ton, Ville, NOMS};

/// Un pont entre deux iles (index dans `Jeu::villes`).
pub struct Pont {
    pub a: usize,
    pub b: usize,
    /// Cases de la capitale de `a` a celle de `b` (incluses) : le trajet des armees.
    pub cases: Vec<Case>,
}

impl Pont {
    pub fn longueur(&self) -> usize {
        self.cases.len().saturating_sub(1)
    }

    pub fn autre(&self, ile: usize) -> Option<usize> {
        if self.a == ile {
            Some(self.b)
        } else if self.b == ile {
            Some(self.a)
        } else {
            None
        }
    }
}

pub struct Archipel {
    pub ponts: Vec<Pont>,
}

impl Archipel {
    pub fn nb_ponts(&self, ile: usize) -> usize {
        self.ponts.iter().filter(|p| p.autre(ile).is_some()).count()
    }

    /// Chemin d'une ile a une autre, par les ponts uniquement.
    /// Les iles traversees en route doivent appartenir au meme proprietaire que l'ile de depart.
    pub fn chemin(&self, villes: &[Ville], depart: usize, cible: usize) -> Option<Vec<Case>> {
        if depart == cible {
            return None;
        }
        let moi = villes[depart].proprio;
        let n = villes.len();
        let mut cout = vec![usize::MAX; n];
        let mut parent: Vec<Option<(usize, usize)>> = vec![None; n]; // (ile precedente, pont)
        let mut tas = BinaryHeap::new();
        cout[depart] = 0;
        tas.push(Reverse((0usize, depart)));
        while let Some(Reverse((g, ile))) = tas.pop() {
            if ile == cible {
                break;
            }
            if g > cout[ile] {
                continue;
            }
            // on ne traverse que ses propres iles
            if ile != depart && villes[ile].proprio != moi {
                continue;
            }
            for (k, p) in self.ponts.iter().enumerate() {
                let Some(v) = p.autre(ile) else { continue };
                let ng = g + p.longueur();
                if ng < cout[v] {
                    cout[v] = ng;
                    parent[v] = Some((ile, k));
                    tas.push(Reverse((ng, v)));
                }
            }
        }
        if cout[cible] == usize::MAX {
            return None;
        }
        // reconstruction : liste des ponts, puis cases bout a bout
        let mut etapes = Vec::new();
        let mut cur = cible;
        while let Some((prec, k)) = parent[cur] {
            etapes.push((prec, k));
            cur = prec;
        }
        etapes.reverse();
        let mut res: Vec<Case> = Vec::new();
        for (prec, k) in etapes {
            let p = &self.ponts[k];
            let mut cases = p.cases.clone();
            if p.a != prec {
                cases.reverse();
            }
            let debut = if res.is_empty() { 0 } else { 1 };
            res.extend_from_slice(&cases[debut..]);
        }
        Some(res)
    }
}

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
pub fn generer(cfg: &ArchipelConfig, nb_iles: usize, nb_ia: usize, alea: &mut Alea) -> Option<(Carte, Vec<Case>, Archipel)> {
    let (l, h) = (cfg.largeur.max(20), cfg.hauteur.max(16));
    let dmin = cfg.distance_min_iles.max(7);
    let marge = 4;

    // 1. Centres des iles, assez espaces.
    let mut centres: Vec<Case> = Vec::new();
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
        if centres.iter().all(|o| o.distance(c) >= dmin) {
            centres.push(c);
        }
    }
    // Le joueur au plus pres du centre (il a le plus de ponts), les IA le plus loin possible.
    let milieu = Case::new(l / 2, h / 2);
    let proche = (0..nb_iles).min_by_key(|&i| centres[i].distance(milieu)).unwrap();
    centres.swap(0, proche);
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
        if (0..nb_iles).any(|k| k != i && k != j && dist_point_segment(p[k], p[i], p[j]) < 4.5 * CASE) {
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
    let mut cases = vec![Terrain::Ocean; (l * h) as usize];
    let mut ile_de_case = vec![None; (l * h) as usize];
    for (i, &c) in centres.iter().enumerate() {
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

    let ponts: Vec<Pont> = aretes.into_iter().map(|(a, b)| Pont { a, b, cases: centres[a].ligne(centres[b]) }).collect();
    // Les ponts sont des hexagones de terre (verts) poses sur l'ocean, hors des iles.
    for p in &ponts {
        for c in &p.cases {
            let k = (c.row * l + c.col) as usize;
            if ile_de_case[k].is_none() {
                cases[k] = Terrain::Plaine;
            }
        }
    }
    let carte = Carte { largeur: l, hauteur: h, cases };
    Some((carte, centres, Archipel { ponts }))
}

impl Jeu {
    pub fn est_archipel(&self) -> bool {
        self.archipel.is_some()
    }

    /// Dezoom : de l'ile conquise a l'archipel.
    /// Le rendement (or et soldats par seconde) de toutes tes villes est garde dans ton ile,
    /// et tout le reste est multiplie par le meme facteur (meme ratio qu'au debut).
    pub fn passer_archipel(&mut self) -> Result<(), String> {
        if self.est_archipel() {
            return Err("Tu es deja sur l'archipel".into());
        }
        if !self.gagne() {
            return Err("Conquiers d'abord toute l'ile".into());
        }
        let nb_villes = self.nb_villes_joueur();
        // total des troupes du joueur a la fin de l'ile (villes + armees en route)
        let troupes_fin: f64 = self.villes.iter().filter(|v| v.proprio == Proprio::Joueur).map(|v| v.soldats).sum::<f64>()
            + self.armees.iter().filter(|a| a.proprio == Proprio::Joueur).map(|a| a.soldats).sum::<f64>();
        let prod_base: f64 = self
            .villes
            .iter()
            .filter(|v| v.proprio == Proprio::Joueur)
            .map(|v| self.cfg.niveau(v.level).prod_unite)
            .sum();
        let depart = self.cfg.jeu.niveau_ville_depart;
        let mult = (prod_base * self.mult / self.cfg.niveau(depart).prod_unite.max(1e-9)).max(1.0);

        let mut alea = Alea::new(self.seed ^ 0xA5A5_5A5A_1234_5678);
        let nb_ia = self.nb_ia;
        let nb_iles = self.cfg.archipel.iles_total.max(nb_ia + 2);
        let mut tirage = None;
        for _ in 0..200 {
            tirage = generer(&self.cfg.archipel, nb_iles, nb_ia, &mut alea);
            if tirage.is_some() {
                break;
            }
        }
        let (carte, centres, archipel) = tirage.ok_or("Impossible de generer l'archipel (trop d'iles pour la carte ?)")?;

        let mut noms: Vec<&str> = NOMS.to_vec();
        alea.melanger(&mut noms);
        let niv_neutre = self.cfg.jeu.niveau_neutre.max(1);
        let villes: Vec<Ville> = centres
            .into_iter()
            .enumerate()
            .map(|(i, case)| {
                let nom = noms.get(i).map(|s| s.to_string()).unwrap_or(format!("{i}"));
                if i == 0 {
                    Ville { nom: format!("Ile {nom} (capitale)"), case, proprio: Proprio::Joueur, level: depart, soldats: self.cfg.jeu.soldats_depart * mult }
                } else if i <= nb_ia {
                    Ville { nom: format!("Ile {nom} ({})", self.nom_ia(i - 1)), case, proprio: Proprio::Ia(i - 1), level: 1, soldats: self.cfg.ia.soldats_depart * mult }
                } else {
                    Ville { nom: format!("Ile {nom}"), case, proprio: Proprio::Neutre, level: niv_neutre, soldats: self.cfg.niveau(niv_neutre).soldats_neutre * mult }
                }
            })
            .collect();

        self.regions = carte.regions(&villes.iter().map(|v: &Ville| v.case).collect::<Vec<_>>());
        self.carte = carte;
        self.villes = villes;
        self.archipel = Some(archipel);
        self.mult = mult;
        self.attaque_min_ia = troupes_fin.floor().max(1.0);
        self.armees.clear();
        self.or = self.cfg.jeu.or_depart * mult;
        self.or_ia = vec![self.cfg.ia.or_depart * mult; nb_ia];
        self.ia_eliminees = vec![false; nb_ia];
        self.ia_capitales = (1..=nb_ia).collect();
        self.ia_chrono = 0.0;
        self.rapport(
            format!("DEZOOM : l'archipel ! Ton ile produit autant que tes {nb_villes} villes (echelle x{})", mult.round()),
            Ton::Bon,
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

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
            j.passer_archipel().unwrap();
            let a = j.archipel.as_ref().unwrap();
            assert_eq!(j.villes.len(), 25);
            assert_eq!(j.nb_villes(Proprio::Joueur), 1);
            for id in 0..nb_ia {
                assert_eq!(j.villes[id + 1].proprio, Proprio::Ia(id));
            }
            let aretes: Vec<(usize, usize)> = a.ponts.iter().map(|p| (p.a, p.b)).collect();
            assert!(connexe(j.villes.len(), &aretes), "tout l'archipel doit etre relie");
            for i in 0..j.villes.len() {
                let n = a.nb_ponts(i);
                assert!((1..=6).contains(&n), "ile {i} : {n} ponts (1 a 6)");
            }
            for p in &a.ponts {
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
        j.passer_archipel().unwrap();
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
        j.passer_archipel().unwrap();
        let a = j.archipel.as_ref().unwrap();
        let voisins: Vec<usize> = a.ponts.iter().filter_map(|p| p.autre(0)).collect();
        // une ile voisine : chemin = le pont
        let v = voisins[0];
        let ch = j.chemin(0, v).expect("pont direct");
        assert_eq!(ch.len(), a.ponts.iter().find(|p| p.autre(0) == Some(v)).unwrap().cases.len());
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
        j.passer_archipel().unwrap();
        let min = j.attaque_min_ia;
        for _ in 0..(64 * 600) {
            j.tick();
            assert!(j.armees.iter().all(|a| a.proprio == Proprio::Joueur || a.soldats >= min));
        }
        let prises = (0..5).map(|id| j.nb_villes(Proprio::Ia(id))).sum::<usize>();
        assert!(prises > 5, "les IA doivent conquerir des iles ({prises})");
    }
}
