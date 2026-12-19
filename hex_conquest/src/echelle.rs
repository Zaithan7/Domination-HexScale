//! Les echelles du jeu : l'ile, puis l'archipel, puis le continent (puis la planete...).
//!
//! Quand tout est conquis, Entree = "dezoom" vers l'echelle suivante :
//! - tout ce que tu possedes devient UN seul lieu (ta capitale) de la nouvelle carte ;
//! - ce lieu produit autant que tous tes lieux d'avant (rendement garde) ;
//! - tout le reste (neutres, IA, or, couts) est multiplie par ce meme facteur :
//!   meme ratio qu'au debut, d'ou la sensation de recommencer ;
//! - meme nombre d'IA, toutes de retour.
//!
//! Ou passent les armees :
//! - ile et continent : partout sur la terre (on attaque n'importe quel lieu) ;
//! - archipel : seulement par les ponts, et a travers tes iles ;
//! - systeme solaire : en ligne droite vers n'importe quelle planete (sauf a travers le soleil) ;
//! - secteur et galaxie : par les routes spatiales, et a travers tes lieux.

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
    /// Liaisons de l'ancienne carte (ponts, routes) : redessinees en reduit pour que tout reste relie.
    pub liens: Vec<(usize, usize)>,
    /// Centre de la terre (monde, taille 1).
    pub centre: (f32, f32),
    /// Plus grande dimension de la terre (monde, taille 1).
    pub etendue: f32,
}

impl Empreinte {
    pub fn depuis(carte: &Carte, lieux: &[Case], liens: &[(usize, usize)]) -> Empreinte {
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
            liens: liens.to_vec(),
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

    /// Pose l'ancienne carte en reduit dans le disque de `rayon` cases autour de `centre`
    /// (sa terre ET son eau / son vide), avec ses liaisons et ses lieux en plaine pour que tout
    /// reste relie a la capitale. Renvoie le noyau : les cases du disque.
    pub fn tamponner(&self, carte: &mut Carte, centre: Case, rayon: i32) -> Vec<Case> {
        let s = self.echelle_pour(rayon as f32);
        let c0 = centre.centre(1.0);
        let disque = centre.disque(rayon);
        for &x in &disque {
            let (px, py) = x.centre(1.0);
            carte.poser(x, self.terrain_a(px - c0.0, py - c0.1, s));
        }
        let proj = |v: Case| {
            let (x, y) = self.vers_nouveau(v.centre(1.0), c0, s);
            Case::depuis_monde(x, y, 1.0)
        };
        let mut plaine = |c: Case| {
            if c.distance(centre) <= rayon {
                carte.poser(c, Terrain::Plaine);
            }
        };
        for &(a, b) in &self.liens {
            for c in proj(self.lieux[a]).ligne(proj(self.lieux[b])) {
                plaine(c);
            }
        }
        for &v in &self.lieux {
            plaine(proj(v));
        }
        if let Some(&cap) = self.lieux.first() {
            for c in centre.ligne(proj(cap)) {
                plaine(c);
            }
        }
        for c in centre.disque(1) {
            plaine(c);
        }
        disque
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

/// Une carte generee pour une echelle.
pub struct Monde {
    pub carte: Carte,
    /// Capitales des lieux : la 0 a toi, 1..=nb_ia aux IA.
    pub centres: Vec<Case>,
    pub liaisons: Liaisons,
    /// Le disque de ta capitale ou l'ancienne carte est posee en reduit.
    pub noyau: Vec<Case>,
    /// Son rayon (en cases).
    pub rayon: i32,
    /// Cases de route posees sur le vide (espace) : dessinees en fines routes.
    pub routes: Vec<bool>,
    /// Centre du systeme solaire (pour dessiner les orbites).
    pub etoile: Option<Case>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Echelle {
    Ile,
    Archipel,
    Continent,
    Systeme,
    Secteur,
    Galaxie,
    /// Pas dans la demo (la galaxie est la fin) : garde pour le futur mode Infini.
    #[allow(dead_code)]
    Univers,
}

impl Echelle {
    pub fn numero(self) -> u32 {
        match self {
            Echelle::Ile => 1,
            Echelle::Archipel => 2,
            Echelle::Continent => 3,
            Echelle::Systeme => 4,
            Echelle::Secteur => 5,
            Echelle::Galaxie => 6,
            Echelle::Univers => 7,
        }
    }

    /// Echelle dans l'espace (vide etoile, routes spatiales).
    pub fn spatiale(self) -> bool {
        self.numero() >= 4
    }

    /// "l'ile", "l'archipel", "le continent"...
    pub fn nom(self) -> &'static str {
        match self {
            Echelle::Ile => "l'ile",
            Echelle::Archipel => "l'archipel",
            Echelle::Continent => "le continent",
            Echelle::Systeme => "le systeme solaire",
            Echelle::Secteur => "le secteur",
            Echelle::Galaxie => "la galaxie",
            Echelle::Univers => "l'univers",
        }
    }

    /// Pour la barre du haut : "ILE", "ARCHIPEL"...
    pub fn titre(self) -> &'static str {
        match self {
            Echelle::Ile => "ILE",
            Echelle::Archipel => "ARCHIPEL",
            Echelle::Continent => "CONTINENT",
            Echelle::Systeme => "SYSTEME SOLAIRE",
            Echelle::Secteur => "SECTEUR",
            Echelle::Galaxie => "GALAXIE",
            Echelle::Univers => "UNIVERS",
        }
    }

    /// Les lieux qu'on conquiert : "Villes", "Iles"...
    pub fn lieux(self) -> &'static str {
        match self {
            Echelle::Ile => "Villes",
            Echelle::Archipel => "Iles",
            Echelle::Continent => "Territoires",
            Echelle::Systeme => "Planetes",
            // la galaxie : ton secteur x5, donc toujours des systemes
            Echelle::Secteur | Echelle::Galaxie => "Systemes",
            Echelle::Univers => "Galaxies",
        }
    }

    /// "une de tes villes", "une de tes iles"...
    pub fn un_des_tiens(self) -> &'static str {
        match self {
            Echelle::Ile => "une de tes villes",
            Echelle::Archipel => "une de tes iles",
            Echelle::Continent => "un de tes territoires",
            Echelle::Systeme => "une de tes planetes",
            Echelle::Secteur | Echelle::Galaxie => "un de tes systemes",
            Echelle::Univers => "une de tes galaxies",
        }
    }

    /// Prefixe des noms de lieux : "Aldria", "Ile Aldria", "Terres d'Aldria", "Planete Aldria"...
    fn nommer(self, nom: &str) -> String {
        match self {
            Echelle::Ile => nom.to_string(),
            Echelle::Archipel => format!("Ile {nom}"),
            Echelle::Continent => {
                let voyelle = nom.chars().next().is_some_and(|c| "AEIOUYaeiouy".contains(c));
                if voyelle { format!("Terres d'{nom}") } else { format!("Terres de {nom}") }
            }
            Echelle::Systeme => format!("Planete {nom}"),
            Echelle::Secteur => format!("Systeme {nom}"),
            Echelle::Galaxie => format!("Secteur {nom}"),
            Echelle::Univers => format!("Galaxie {nom}"),
        }
    }

    pub fn victoire(self) -> &'static str {
        match self {
            Echelle::Ile => "L'ILE EST A TOI !",
            Echelle::Archipel => "L'ARCHIPEL EST A TOI !",
            Echelle::Continent => "LE CONTINENT EST A TOI !",
            Echelle::Systeme => "LE SYSTEME SOLAIRE EST A TOI !",
            Echelle::Secteur => "LE SECTEUR EST A TOI !",
            Echelle::Galaxie => "LA GALAXIE EST A TOI !",
            Echelle::Univers => "L'UNIVERS EST A TOI !",
        }
    }

    /// Message quand une armee n'a pas de chemin.
    pub fn sans_chemin(self) -> &'static str {
        match self {
            Echelle::Ile => "Aucun chemin libre (ocean, montagnes ou villes)",
            Echelle::Archipel => "Pas de pont : il faut un pont depuis une de tes iles",
            Echelle::Continent => "Aucun chemin libre sur la terre (mer, montagnes ou capitales)",
            Echelle::Systeme => "Le soleil barre la route : passe par une autre planete",
            _ => "Pas de route : il faut une route depuis un de tes lieux",
        }
    }

    /// L'echelle d'avant (None pour l'ile).
    pub fn precedente(self) -> Option<Echelle> {
        [Echelle::Ile, Echelle::Archipel, Echelle::Continent, Echelle::Systeme, Echelle::Secteur, Echelle::Galaxie].into_iter().find(|e| e.suivante() == Some(self))
    }

    /// Numero de la derniere echelle de la demo (la galaxie).
    pub const FINALE: u32 = 6;

    /// L'echelle suivante (None = la galaxie, la derniere de la demo).
    pub fn suivante(self) -> Option<Echelle> {
        match self {
            Echelle::Ile => Some(Echelle::Archipel),
            Echelle::Archipel => Some(Echelle::Continent),
            Echelle::Continent => Some(Echelle::Systeme),
            Echelle::Systeme => Some(Echelle::Secteur),
            Echelle::Secteur => Some(Echelle::Galaxie),
            Echelle::Galaxie | Echelle::Univers => None,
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
    /// vrai = on peut passer par n'importe quel lieu (systeme solaire : on attaque partout),
    /// faux = seulement par TES lieux (archipel, secteur, galaxie)
    pub libre: bool,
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
            // on ne traverse que ses propres iles (sauf si les liaisons sont libres)
            if !self.libre && ile != depart && villes[ile].proprio != moi {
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
    /// Nombre de lieux d'une echelle superieure (toujours au moins 2 de plus que les nations).
    pub fn lieux_voulus(&self, e: Echelle) -> usize {
        match e {
            Echelle::Ile => self.cfg.jeu.villes_total,
            Echelle::Archipel => self.cfg.archipel.iles_total,
            Echelle::Continent => self.cfg.continent.territoires_total,
            // ton secteur x5, plus le noyau du boss
            Echelle::Galaxie => self.cfg.espace.lieux_total.max(self.nb_ia + 2) * crate::galaxie::COPIES + 1,
            _ => self.cfg.espace.lieux_total,
        }
        .max(self.nb_ia + 2)
    }

    pub fn passer_echelle_suivante(&mut self) -> Result<Echelle, String> {
        let Some(suivante) = self.echelle.suivante() else {
            return Err(format!("{} est la derniere echelle", self.echelle.nom()));
        };
        if !self.gagne() {
            return Err(format!("Conquiers d'abord tout {}", self.echelle.nom()));
        }
        if suivante == Echelle::Galaxie {
            return self.passer_en_galaxie();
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
        let nb = self.lieux_voulus(suivante);
        // la carte conquise : ta capitale en reprend la forme, l'animation la reduit dedans
        let liens: Vec<(usize, usize)> = self.liaisons.as_ref().map(|l| l.liens.iter().map(|p| (p.a, p.b)).collect()).unwrap_or_default();
        let empreinte = Empreinte::depuis(&self.carte, &self.villes.iter().map(|v| v.case).collect::<Vec<_>>(), &liens);
        let mut tirage = None;
        for _ in 0..200 {
            tirage = match suivante {
                Echelle::Ile => None,
                Echelle::Archipel => crate::archipel::generer(&self.cfg.archipel, nb, nb_ia, Some(&empreinte), &mut alea),
                Echelle::Continent => crate::continent::generer(&self.cfg.continent, nb, nb_ia, Some(&empreinte), &mut alea),
                _ => crate::espace::generer(suivante, &self.cfg.espace, nb, nb_ia, Some(&empreinte), &mut alea),
            };
            if tirage.is_some() {
                break;
            }
        }
        let monde = tirage.ok_or(format!("Impossible de generer {} (carte trop petite ?)", suivante.nom()))?;
        let Monde { carte, centres, liaisons, noyau, rayon, routes, etoile } = monde;

        // ta nation garde le nom de sa toute premiere capitale
        let mut noms: Vec<&str> = NOMS.iter().copied().filter(|n| *n != self.nom_capitale).collect();
        alea.melanger(&mut noms);
        noms.insert(0, &self.nom_capitale);

        // Ou tombe l'ancienne carte : le disque de ta capitale (le noyau).
        let mut regions = carte.regions_noyau(&centres, &noyau);
        let idx = |c: Case| (c.row * carte.largeur + c.col) as usize;
        // dans l'espace, soleil / nebuleuses / noyau galactique n'appartiennent a personne
        if suivante.spatiale() {
            for c in carte.toutes_les_cases() {
                if carte.terrain(c) == Terrain::Montagne && c.distance(centres[0]) > rayon {
                    regions[idx(c)] = None;
                }
            }
        }
        let s = empreinte.echelle_pour(rayon as f32);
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
        let centres_0 = centres[0];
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
        self.zone_capitale = Some((centres_0, rayon));
        self.routes = routes;
        self.etoile = etoile;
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
        self.capitulation_a = None;
        self.impacts.clear();
        self.coffre = None;
        self.coffre_chrono = 0.0;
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
