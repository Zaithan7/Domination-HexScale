//! Les echelles du jeu : l'ile, puis l'archipel, puis le continent (puis la planete...).
//!
//! Quand tout est conquis, Entree = "dezoom" vers l'echelle suivante :
//! - tout ce que tu possedes devient UN seul lieu (ta capitale) de la nouvelle carte ;
//! - ce lieu produit autant que tous tes lieux d'avant (rendement garde) ;
//! - tout le reste (neutres, IA, or, couts) est multiplie par ce meme facteur :
//!   meme ratio qu'au debut, d'ou la sensation de recommencer ;
//! - meme nombre d'IA, toutes de retour.
//!
//! A partir de l'archipel, les armees ne passent que par des **liaisons**
//! (ponts sur l'archipel, frontieres communes sur le continent), et seulement a travers tes lieux.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::alea::Alea;
use crate::carte::{Carte, Case, Terrain};
use crate::jeu::{Jeu, Proprio, Ton, Ville, NOMS};

/// Distance monde entre deux cases voisines (taille 1).
const CASE: f32 = 1.732_050_8;

/// L'empreinte de la carte que tu viens de conquerir : sa forme et ses lieux.
/// Elle sert a dessiner ta nouvelle capitale a la forme de ta conquete, et a l'animation.
#[derive(Clone)]
pub struct Empreinte {
    pub carte: Carte,
    pub lieux: Vec<Case>,
    /// Centre de la terre (monde, taille 1).
    pub centre: (f32, f32),
    /// Plus grande dimension de la terre (monde, taille 1).
    pub etendue: f32,
}

impl Empreinte {
    pub fn depuis(carte: &Carte, lieux: &[Case]) -> Empreinte {
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for c in carte.toutes_les_cases().filter(|c| carte.terrain(*c) != Terrain::Ocean) {
            let (x, y) = c.centre(1.0);
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
        }
        if x0 > x1 {
            (x0, y0, x1, y1) = (0.0, 0.0, 1.0, 1.0);
        }
        Empreinte {
            carte: carte.clone(),
            lieux: lieux.to_vec(),
            centre: ((x0 + x1) / 2.0, (y0 + y1) / 2.0),
            etendue: (x1 - x0).max(y1 - y0) + CASE,
        }
    }

    /// Facteur de reduction pour que l'empreinte tienne dans un rayon de `rayon` cases.
    pub fn echelle_pour(&self, rayon: f32) -> f32 {
        2.0 * rayon * CASE / self.etendue
    }

    /// Terrain de l'ancienne carte sous le point (dx, dy) de la nouvelle carte
    /// (monde, taille 1, relatif au centre de ta capitale), reduite d'un facteur `s`.
    pub fn terrain_a(&self, dx: f32, dy: f32, s: f32) -> Terrain {
        let (x, y) = (self.centre.0 + dx / s, self.centre.1 + dy / s);
        self.carte.terrain(Case::depuis_monde(x, y, 1.0))
    }

    /// Ou tombe un point de l'ancienne carte (monde, taille 1) dans la nouvelle.
    pub fn vers_nouveau(&self, p: (f32, f32), centre_nouveau: (f32, f32), s: f32) -> (f32, f32) {
        (centre_nouveau.0 + (p.0 - self.centre.0) * s, centre_nouveau.1 + (p.1 - self.centre.1) * s)
    }
}

/// Le dernier dezoom : l'ancienne carte, et ou elle tombe dans la nouvelle (ta capitale).
pub struct Transition {
    pub empreinte: Empreinte,
    /// Centre de ta capitale dans la nouvelle carte (monde, taille 1).
    pub centre_nouveau: (f32, f32),
    /// Facteur de reduction ancienne carte -> nouvelle.
    pub echelle: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Echelle {
    Ile,
    Archipel,
    Continent,
}

impl Echelle {
    pub fn numero(self) -> u32 {
        match self {
            Echelle::Ile => 1,
            Echelle::Archipel => 2,
            Echelle::Continent => 3,
        }
    }

    /// "l'ile", "l'archipel", "le continent"
    pub fn nom(self) -> &'static str {
        match self {
            Echelle::Ile => "l'ile",
            Echelle::Archipel => "l'archipel",
            Echelle::Continent => "le continent",
        }
    }

    /// Pour la barre du haut : "ILE", "ARCHIPEL", "CONTINENT".
    pub fn titre(self) -> &'static str {
        match self {
            Echelle::Ile => "ILE",
            Echelle::Archipel => "ARCHIPEL",
            Echelle::Continent => "CONTINENT",
        }
    }

    /// Les lieux qu'on conquiert : "Villes", "Iles", "Territoires".
    pub fn lieux(self) -> &'static str {
        match self {
            Echelle::Ile => "Villes",
            Echelle::Archipel => "Iles",
            Echelle::Continent => "Territoires",
        }
    }

    /// "une de tes villes", "une de tes iles", "un de tes territoires".
    pub fn un_des_tiens(self) -> &'static str {
        match self {
            Echelle::Ile => "une de tes villes",
            Echelle::Archipel => "une de tes iles",
            Echelle::Continent => "un de tes territoires",
        }
    }

    /// Prefixe des noms de lieux : "Aldria", "Ile Aldria", "Terres d'Aldria".
    fn nommer(self, nom: &str) -> String {
        match self {
            Echelle::Ile => nom.to_string(),
            Echelle::Archipel => format!("Ile {nom}"),
            Echelle::Continent => {
                let voyelle = nom.chars().next().is_some_and(|c| "AEIOUYaeiouy".contains(c));
                if voyelle { format!("Terres d'{nom}") } else { format!("Terres de {nom}") }
            }
        }
    }

    pub fn victoire(self) -> &'static str {
        match self {
            Echelle::Ile => "L'ILE EST A TOI !",
            Echelle::Archipel => "L'ARCHIPEL EST A TOI !",
            Echelle::Continent => "LE CONTINENT EST A TOI !",
        }
    }

    /// L'echelle suivante (None = derniere echelle de la demo).
    pub fn suivante(self) -> Option<Echelle> {
        match self {
            Echelle::Ile => Some(Echelle::Archipel),
            Echelle::Archipel => Some(Echelle::Continent),
            Echelle::Continent => None,
        }
    }
}

/// Une liaison entre deux lieux (index dans `Jeu::villes`) :
/// un pont sur l'archipel, une frontiere commune sur le continent.
pub struct Liaison {
    pub a: usize,
    pub b: usize,
    /// Cases de la capitale de `a` a celle de `b` (incluses) : le trajet des armees.
    pub cases: Vec<Case>,
}

impl Liaison {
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

/// Toutes les liaisons d'une echelle : les armees ne passent que par elles.
pub struct Liaisons {
    pub liens: Vec<Liaison>,
}

impl Liaisons {
    /// Nombre de liaisons d'un lieu (ponts ou voisins).
    pub fn nb(&self, ile: usize) -> usize {
        self.liens.iter().filter(|p| p.autre(ile).is_some()).count()
    }

    /// Chemin d'un lieu a un autre, par les liaisons uniquement.
    /// Les lieux traverses en route doivent appartenir au meme proprietaire que l'ile de depart.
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
            for (k, p) in self.liens.iter().enumerate() {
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
        // reconstruction : liste des liaisons, puis cases bout a bout
        let mut etapes = Vec::new();
        let mut cur = cible;
        while let Some((prec, k)) = parent[cur] {
            etapes.push((prec, k));
            cur = prec;
        }
        etapes.reverse();
        let mut res: Vec<Case> = Vec::new();
        for (prec, k) in etapes {
            let p = &self.liens[k];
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


impl Jeu {
    /// Dezoom vers l'echelle suivante (toute la carte doit etre a toi).
    /// Le rendement (or et soldats par seconde) de tous tes lieux est garde dans ta nouvelle
    /// capitale, et tout le reste est multiplie par le meme facteur (meme ratio qu'au debut).
    pub fn passer_echelle_suivante(&mut self) -> Result<Echelle, String> {
        let Some(suivante) = self.echelle.suivante() else {
            return Err(format!("{} est la derniere echelle de la demo", self.echelle.nom()));
        };
        if !self.gagne() {
            return Err(format!("Conquiers d'abord tout {}", self.echelle.nom()));
        }
        let nb_lieux = self.nb_villes_joueur();
        // total des troupes du joueur a la fin de l'echelle (lieux + armees en route)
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

        let mut alea = Alea::new(self.seed ^ 0xA5A5_5A5A_1234_5678 ^ (suivante.numero() as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let nb_ia = self.nb_ia;
        let nb = match suivante {
            Echelle::Archipel => self.cfg.archipel.iles_total,
            _ => self.cfg.continent.territoires_total,
        }
        .max(nb_ia + 2);
        // la carte conquise : ta capitale en reprendra la forme (archipel), l'animation la reduira dedans
        let empreinte = Empreinte::depuis(&self.carte, &self.villes.iter().map(|v| v.case).collect::<Vec<_>>());
        let mut tirage = None;
        for _ in 0..200 {
            tirage = match suivante {
                Echelle::Archipel => crate::archipel::generer(&self.cfg.archipel, nb, nb_ia, Some(&empreinte), &mut alea),
                _ => crate::continent::generer(&self.cfg.continent, nb, nb_ia, &mut alea),
            };
            if tirage.is_some() {
                break;
            }
        }
        let (carte, centres, liaisons) = tirage.ok_or(format!("Impossible de generer {} (carte trop petite ?)", suivante.nom()))?;

        // ta nation garde le nom de sa toute premiere capitale
        let mut noms: Vec<&str> = NOMS.iter().copied().filter(|n| *n != self.nom_capitale).collect();
        alea.melanger(&mut noms);
        noms.insert(0, &self.nom_capitale);

        // Ou tombe l'ancienne carte : ton ile a la forme conquise (archipel),
        // ou le coeur de ton territoire (continent).
        let regions = carte.regions(&centres);
        let idx = |c: Case| (c.row * carte.largeur + c.col) as usize;
        let rayon = match suivante {
            Echelle::Archipel => self.cfg.archipel.rayon_capitale.max(2) as f32,
            _ => {
                let r = carte.toutes_les_cases().filter(|c| regions[idx(*c)] == Some(0)).map(|c| c.distance(centres[0])).max().unwrap_or(3);
                (r as f32 * 0.8).max(2.0)
            }
        };
        let s = empreinte.echelle_pour(rayon);
        let centre_nouveau = centres[0].centre(1.0);
        // souvenirs : tes anciens lieux, en points sur ta capitale
        let mut souvenirs: Vec<Case> = Vec::new();
        for &v in &empreinte.lieux {
            let (x, y) = empreinte.vers_nouveau(v.centre(1.0), centre_nouveau, s);
            let c = Case::depuis_monde(x, y, 1.0);
            if carte.dans(c) && regions[idx(c)] == Some(0) && c != centres[0] && !souvenirs.contains(&c) {
                souvenirs.push(c);
            }
        }
        let niv_neutre = self.cfg.jeu.niveau_neutre.max(1);
        let villes: Vec<Ville> = centres
            .into_iter()
            .enumerate()
            .map(|(i, case)| {
                let nom = suivante.nommer(noms.get(i).copied().unwrap_or("Sans-nom"));
                if i == 0 {
                    Ville { nom: format!("{nom} (capitale)"), case, proprio: Proprio::Joueur, level: depart, soldats: self.cfg.jeu.soldats_depart * mult }
                } else if i <= nb_ia {
                    Ville { nom: format!("{nom} ({})", self.nom_ia(i - 1)), case, proprio: Proprio::Ia(i - 1), level: 1, soldats: self.cfg.ia.soldats_depart * mult }
                } else {
                    Ville { nom, case, proprio: Proprio::Neutre, level: niv_neutre, soldats: self.cfg.niveau(niv_neutre).soldats_neutre * mult }
                }
            })
            .collect();

        let ancienne = self.echelle;
        self.regions = regions;
        self.souvenirs = souvenirs;
        self.transition = Some(Transition { empreinte, centre_nouveau, echelle: s });
        self.carte = carte;
        self.villes = villes;
        self.liaisons = Some(liaisons);
        self.echelle = suivante;
        self.mult = mult;
        self.attaque_min_ia = troupes_fin.floor().max(1.0);
        self.armees.clear();
        self.or = self.cfg.jeu.or_depart * mult;
        self.or_ia = vec![self.cfg.ia.or_depart * mult; nb_ia];
        self.ia_eliminees = vec![false; nb_ia];
        self.ia_capitales = (1..=nb_ia).collect();
        self.ia_chrono = 0.0;
        self.ia_chrono_niveau = 0.0;
        self.rapport(
            format!(
                "DEZOOM vers {} : tes {nb_lieux} {} deviennent {} (meme production, echelle x{})",
                suivante.nom(),
                ancienne.lieux().to_lowercase(),
                self.villes[0].nom.replace(" (capitale)", ""),
                mult.round()
            ),
            Ton::Bon,
        );
        Ok(suivante)
    }
}
