//! Echelle finale de la demo : la galaxie.
//!
//! Pas de dezoom « en reduit » cette fois : ton secteur conquis est garde tel quel
//! (systemes, niveaux, soldats), et il est copie 5 fois autour du noyau galactique,
//! comme les 5 bras d'une spirale. Les 4 autres copies sont neutres (memes niveaux que les tiens).
//! Au centre : le **boss**, une seule IA, dont la capitale (le noyau) monte jusqu'au niveau 125.
//! C'est un 1 contre 1 : prends le noyau et la galaxie capitule.

use std::f32::consts::TAU;

use crate::carte::{Carte, Case, Terrain};
use crate::echelle::{Echelle, Liaison, Liaisons};
use crate::jeu::{Jeu, Proprio, Ton, Ville};
use crate::reseau::CASE;

/// Nombre de copies du secteur (la tienne + 4 neutres).
pub const COPIES: usize = 5;
/// Reduction du secteur dans la galaxie (les distances, donc les trajets, raccourcissent un peu).
const REDUCTION: f32 = 0.6;
const CHIFFRES: [&str; COPIES] = ["", "II", "III", "IV", "V"];

/// Ce qu'il faut pour dessiner la galaxie en fond.
#[derive(Clone, Copy, Debug)]
pub struct FondGalaxie {
    /// Noyau (monde, taille 1).
    pub noyau: (f32, f32),
    /// Distance noyau -> centre de chaque copie (monde, taille 1).
    pub rayon: f32,
    /// Rayon d'une copie (monde, taille 1).
    pub rayon_copie: f32,
}

impl FondGalaxie {
    /// Angle (radians, 0 = vers la droite) de la copie k : la tienne en haut, puis tous les 72°.
    pub fn angle(k: usize) -> f32 {
        -TAU / 4.0 + k as f32 * TAU / COPIES as f32
    }
}

fn tourner(p: (f32, f32), a: f32) -> (f32, f32) {
    let (s, c) = a.sin_cos();
    (p.0 * c - p.1 * s, p.0 * s + p.1 * c)
}

impl Jeu {
    /// Secteur -> galaxie : ton secteur x5 autour du noyau du boss.
    pub(crate) fn passer_en_galaxie(&mut self) -> Result<Echelle, String> {
        let n = self.villes.len();
        // ton armee entiere a la fin du secteur : le boss part avec autant
        let troupes_fin: f64 = self.villes.iter().filter(|v| v.proprio == Proprio::Joueur).map(|v| v.soldats).sum::<f64>()
            + self.armees.iter().filter(|a| a.proprio == Proprio::Joueur).map(|a| a.soldats).sum::<f64>();

        // 1. Ton secteur, centre et reduit.
        let p: Vec<(f32, f32)> = self.villes.iter().map(|v| v.case.centre(1.0)).collect();
        let m = (p.iter().map(|x| x.0).sum::<f32>() / n as f32, p.iter().map(|x| x.1).sum::<f32>() / n as f32);
        let v: Vec<(f32, f32)> = p.iter().map(|x| ((x.0 - m.0) * REDUCTION, (x.1 - m.1) * REDUCTION)).collect();
        let rho = v.iter().map(|x| (x.0 * x.0 + x.1 * x.1).sqrt()).fold(0.0, f32::max) + 2.0 * CASE;
        // assez loin du noyau pour que deux copies voisines ne se touchent pas
        let d = ((rho + 4.0 * CASE) / (TAU / COPIES as f32 / 2.0).sin()).max(rho + 12.0 * CASE);

        // 2. Les 5 copies autour du noyau (0, 0), la tienne en haut sans rotation.
        let mut pos: Vec<(f32, f32)> = Vec::with_capacity(n * COPIES + 1);
        for k in 0..COPIES {
            let a = FondGalaxie::angle(k) + TAU / 4.0; // 0 pour ta copie
            for x in &v {
                pos.push(tourner((x.0, x.1 - d), a));
            }
        }
        pos.push((0.0, 0.0)); // le noyau

        // 3. La carte : assez grande pour tout, avec une marge.
        let marge = 6.0 * CASE;
        let (x0, y0) = pos.iter().fold((f32::MAX, f32::MAX), |a, x| (a.0.min(x.0), a.1.min(x.1)));
        let (x1, y1) = pos.iter().fold((f32::MIN, f32::MIN), |a, x| (a.0.max(x.0), a.1.max(x.1)));
        let largeur = ((x1 - x0 + 2.0 * marge) / CASE).ceil() as i32 + 2;
        let hauteur = ((y1 - y0 + 2.0 * marge) / 1.5).ceil() as i32 + 2;
        let decale = |x: (f32, f32)| (x.0 - x0 + marge, x.1 - y0 + marge);
        let centres: Vec<Case> = pos.iter().map(|x| {
            let (a, b) = decale(*x);
            Case::depuis_monde(a, b, 1.0)
        }).collect();
        let noyau = *centres.last().unwrap();
        for i in 0..centres.len() {
            if centres[..i].contains(&centres[i]) {
                return Err("Galaxie : deux systemes tombent sur la meme case".into());
            }
        }
        let mut carte = Carte { largeur, hauteur, cases: vec![Terrain::Ocean; (largeur * hauteur) as usize] };
        for &c in &centres {
            carte.poser(c, Terrain::Plaine);
        }
        for c in noyau.disque(1) {
            carte.poser(c, Terrain::Plaine);
        }

        // 4. Les routes : celles de ton secteur dans chaque copie, plus des ponts entre copies
        //    voisines et vers le noyau.
        let anciennes: Vec<(usize, usize)> = self.liaisons.as_ref().map(|l| l.liens.iter().map(|x| (x.a, x.b)).collect()).unwrap_or_default();
        let mut aretes: Vec<(usize, usize)> = Vec::new();
        for k in 0..COPIES {
            aretes.extend(anciennes.iter().map(|&(a, b)| (a + k * n, b + k * n)));
        }
        let dist = |a: usize, b: usize| centres[a].distance(centres[b]);
        let plus_proches = |a: std::ops::Range<usize>, b: std::ops::Range<usize>, combien: usize| {
            let mut paires: Vec<(i32, usize, usize)> = a.clone().flat_map(|i| b.clone().map(move |j| (0, i, j))).map(|(_, i, j)| (dist(i, j), i, j)).collect();
            paires.sort();
            let mut pris: Vec<(usize, usize)> = Vec::new();
            for (_, i, j) in paires {
                if pris.iter().all(|&(x, y)| x != i && y != j) {
                    pris.push((i, j));
                    if pris.len() == combien {
                        break;
                    }
                }
            }
            pris
        };
        let ic = n * COPIES; // le noyau
        for k in 0..COPIES {
            let suiv = (k + 1) % COPIES;
            aretes.extend(plus_proches(k * n..(k + 1) * n, suiv * n..(suiv + 1) * n, 2));
            aretes.extend(plus_proches(k * n..(k + 1) * n, ic..ic + 1, 1));
            // un 2e acces au noyau, par un autre systeme
            let mut proches: Vec<usize> = (k * n..(k + 1) * n).collect();
            proches.sort_by_key(|&i| dist(i, ic));
            if let Some(&i) = proches.get(1) {
                aretes.push((i, ic));
            }
        }
        aretes.sort();
        aretes.dedup();
        let liens: Vec<Liaison> = aretes.iter().map(|&(a, b)| Liaison { a, b, cases: centres[a].ligne(centres[b]) }).collect();

        // 5. Les lieux : ta copie telle quelle, 4 copies neutres (memes niveaux), le noyau du boss.
        let mut villes: Vec<Ville> = Vec::with_capacity(ic + 1);
        for k in 0..COPIES {
            for (i, src) in self.villes.iter().enumerate() {
                let case = centres[k * n + i];
                if k == 0 {
                    villes.push(Ville { case, ..src.clone() });
                } else {
                    let base = src.nom.split(" (").next().unwrap_or(&src.nom);
                    let level = src.level.max(1);
                    villes.push(Ville {
                        nom: format!("{base} {}", CHIFFRES[k]),
                        case,
                        proprio: Proprio::Neutre,
                        level,
                        soldats: self.cfg.niveau(level).soldats_neutre * self.mult,
                    });
                }
            }
        }
        // le boss : deja haut niveau, une garnison plus grosse que toute ton armee
        let niveau_boss = self.cfg.ia.boss_niveau_depart.clamp(1, self.cfg.jeu.niveau_max_boss);
        let garnison = troupes_fin.max(1.0) * self.cfg.ia.boss_garnison.max(0.1);
        villes.push(Ville { nom: "Noyau galactique (boss)".into(), case: noyau, proprio: Proprio::Ia(0), level: niveau_boss, soldats: garnison });

        let (xn, yn) = decale((0.0, 0.0));
        self.fond_galaxie = Some(FondGalaxie { noyau: (xn, yn), rayon: d, rayon_copie: rho });
        self.regions = carte.regions(&centres);
        self.souvenirs.clear();
        self.transition = None;
        self.zone_capitale = None;
        self.routes = vec![false; carte.cases.len()];
        self.etoile = None;
        self.carte = carte;
        self.villes = villes;
        self.liaisons = Some(Liaisons { liens, libre: false });
        self.echelle = Echelle::Galaxie;
        // un seul adversaire : le boss
        self.nb_ia = 1;
        self.or_ia = vec![self.cfg.ia.or_depart * self.mult];
        self.ia_eliminees = vec![false];
        self.ia_capitales = vec![ic];
        self.noyau_boss = Some(ic);
        self.ia_chrono = 0.0;
        self.ia_chrono_niveau = 0.0;
        self.capitulation_a = None;
        self.armees.clear();
        self.impacts.clear();
        self.coffre = None;
        self.coffre_chrono = 0.0;
        self.rapport(
            format!("GALAXIE : ton secteur est copie 5 fois autour du noyau. Le boss t'attend au centre : prends le Noyau galactique ({} lieux)", self.villes.len()),
            Ton::Bon,
        );
        Ok(Echelle::Galaxie)
    }

    /// Galaxie : le noyau du boss est a toi -> tout capitule, tu as gagne.
    pub(crate) fn verifier_noyau(&mut self) -> bool {
        let Some(c) = self.noyau_boss else { return false };
        if self.villes[c].proprio != Proprio::Joueur {
            return false;
        }
        if !self.gagne() {
            for v in &mut self.villes {
                v.proprio = Proprio::Joueur;
            }
            self.armees.retain(|a| a.proprio == Proprio::Joueur);
            self.capitulation_a = Some(self.temps_total);
            self.evenements.push(crate::jeu::Evenement::Capitulation);
            self.rapport("Le Noyau galactique est tombe : toute la galaxie capitule !".to_string(), Ton::Bon);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::espace::tests::jusqu_a;
    use crate::reseau::connexe;

    #[test]
    fn galaxie_secteur_copie_5_fois_avec_le_boss_au_centre() {
        for seed in [5u64, 23] {
            let mut j = jusqu_a(seed, 10, Echelle::Secteur);
            for (i, v) in j.villes.iter_mut().enumerate() {
                v.proprio = Proprio::Joueur;
                v.level = 1 + (i as u32 % 7);
            }
            let avant: Vec<(String, u32, f64)> = j.villes.iter().map(|v| (v.nom.clone(), v.level, v.soldats)).collect();
            let (u, _) = j.prod_totale();
            let armee: f64 = j.villes.iter().map(|v| v.soldats).sum();
            assert_eq!(j.passer_echelle_suivante().unwrap(), Echelle::Galaxie);
            let n = avant.len();
            assert_eq!(j.villes.len(), n * COPIES + 1, "125 systemes + le noyau");
            assert_eq!(j.nb_villes(Proprio::Joueur), n, "tu commences avec ton secteur entier");
            assert_eq!(j.nb_villes(Proprio::Ia(0)), 1, "le boss : une seule IA, au noyau");
            assert_eq!(j.nb_ia, 1);
            // ton secteur est garde tel quel
            for (i, (nom, lv, s)) in avant.iter().enumerate() {
                assert_eq!((&j.villes[i].nom, j.villes[i].level, j.villes[i].soldats), (nom, *lv, *s));
            }
            assert!((j.prod_totale().0 - u).abs() < 1e-6 * u, "meme production");
            // les copies neutres ont les memes niveaux
            for k in 1..COPIES {
                for i in 0..n {
                    let c = &j.villes[k * n + i];
                    assert_eq!(c.proprio, Proprio::Neutre);
                    assert_eq!(c.level, avant[i].1);
                }
            }
            // le noyau est au centre, et monte jusqu'a 125
            let ic = j.noyau_boss.unwrap();
            let f = j.fond_galaxie.unwrap();
            let (x, y) = j.villes[ic].case.centre(1.0);
            assert!((x - f.noyau.0).abs() < 2.0 && (y - f.noyau.1).abs() < 2.0);
            assert_eq!(j.niveau_max_ville(ic), 125);
            // le boss part fort : niveau 50, garnison 2x ton armee
            assert_eq!(j.villes[ic].level, 50);
            assert!((j.villes[ic].soldats - 2.0 * armee).abs() < 1e-6 * armee);
            // tout est relie, et on ne passe que par ses lieux
            let l = j.liaisons.as_ref().unwrap();
            assert!(connexe(j.villes.len(), &l.liens.iter().map(|p| (p.a, p.b)).collect::<Vec<_>>()));
            assert!(j.chemin(0, ic).is_none() || l.liens.iter().any(|p| p.autre(ic).is_some_and(|o| o < n)), "noyau atteint seulement par un pont");
            assert!(l.liens.iter().filter(|p| p.autre(ic).is_some()).count() >= COPIES, "chaque bras mene au noyau");
            for (i, v) in j.villes.iter().enumerate() {
                assert_eq!(j.region_de(v.case), Some(i));
            }
            assert!(j.passer_echelle_suivante().is_err(), "la galaxie est la fin de la demo");
        }
    }

    #[test]
    fn prendre_le_noyau_fait_capituler_la_galaxie() {
        let mut j = jusqu_a(9, 3, Echelle::Galaxie);
        let ic = j.noyau_boss.unwrap();
        // 80 % des lieux ne suffit pas : il faut le noyau
        let total = j.villes.len();
        for v in j.villes.iter_mut().take(total * 9 / 10) {
            v.proprio = Proprio::Joueur;
        }
        j.tick();
        assert!(!j.gagne(), "pas de capitulation a 80 % en galaxie");
        j.villes[ic].proprio = Proprio::Joueur;
        j.tick();
        assert!(j.gagne(), "le noyau est pris : tout capitule");
    }

    /// Le noyau produit 10x plus qu'un lieu normal du meme niveau.
    #[test]
    fn le_noyau_produit_comme_un_secteur() {
        let mut j = jeu_test_galaxie();
        let ic = j.noyau_boss.unwrap();
        let neutre = (0..j.villes.len()).find(|&i| j.villes[i].proprio == Proprio::Neutre).unwrap();
        j.villes[neutre].proprio = Proprio::Ia(0);
        j.villes[neutre].level = j.villes[ic].level;
        let (a0, b0) = (j.villes[ic].soldats, j.villes[neutre].soldats);
        j.tick();
        let (da, db) = (j.villes[ic].soldats - a0, j.villes[neutre].soldats - b0);
        assert!((da / db - 10.0).abs() < 1e-6, "x{}", da / db);
    }

    fn jeu_test_galaxie() -> Jeu {
        jusqu_a(9, 1, Echelle::Galaxie)
    }

    #[test]
    fn le_boss_joue() {
        let mut j = jusqu_a(14, 3, Echelle::Galaxie);
        let ic = j.noyau_boss.unwrap();
        for _ in 0..(64 * 400) {
            j.tick();
            assert!(j.armees.iter().filter(|a| a.proprio == Proprio::Ia(0)).count() <= 3, "boss : 3 attaques max");
        }
        assert!(j.villes[ic].level > 50, "le noyau monte (niveau {})", j.villes[ic].level);
        assert!(j.nb_villes(Proprio::Ia(0)) > 1, "le boss conquiert");
    }
}
