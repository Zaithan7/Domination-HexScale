//! Le commandant du joueur : 7 stats a monter (1 point par niveau), 5 emplacements d'equipement,
//! et les coffres (tirage d'un objet selon la chance). Spec : Gestion de projet, fiche
//! « Commandant, equipement et coffres ».

use crate::alea::Alea;
use crate::config::{CoffresConfig, CommandantConfig};

// ---------------------------------------------------------------- stats

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stat {
    Attaque,
    Defense,
    Xp,
    Recuperation,
    Revenus,
    Vitesse,
    Chance,
}

pub const STATS: [Stat; 7] = [Stat::Attaque, Stat::Defense, Stat::Xp, Stat::Recuperation, Stat::Revenus, Stat::Vitesse, Stat::Chance];

impl Stat {
    pub fn index(self) -> usize {
        STATS.iter().position(|s| *s == self).unwrap()
    }

    pub fn nom(self) -> &'static str {
        match self {
            Stat::Attaque => "Attaque",
            Stat::Defense => "Defense",
            Stat::Xp => "XP",
            Stat::Recuperation => "Recuperation",
            Stat::Revenus => "Revenus",
            Stat::Vitesse => "Vitesse",
            Stat::Chance => "Chance",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Stat::Attaque => "+5 % de puissance d'attaque",
            Stat::Defense => "+5 % de defense de tes villes",
            Stat::Xp => "+1 XP par soldat mort",
            Stat::Recuperation => "+5 % des morts reviennent a ta capitale",
            Stat::Revenus => "+5 % d'or et de soldats produits",
            Stat::Vitesse => "+5 % de vitesse de marche",
            Stat::Chance => "+5 de chance : meilleurs objets",
        }
    }

    /// Gain par point place.
    pub fn pas(self, cfg: &CommandantConfig) -> u32 {
        match self {
            Stat::Xp => 1,
            Stat::Chance => cfg.chance_par_point.max(1),
            _ => cfg.pct_par_point.max(1),
        }
    }

    /// Valeur maximale de la stat (en %, en XP par soldat en plus, ou en chance).
    pub fn plafond(self, cfg: &CommandantConfig) -> u32 {
        match self {
            Stat::Xp => cfg.xp_max_par_soldat.saturating_sub(1),
            Stat::Chance => cfg.chance_max,
            _ => cfg.bonus_max,
        }
    }

    pub fn points_max(self, cfg: &CommandantConfig) -> u32 {
        self.plafond(cfg) / self.pas(cfg)
    }

    /// Texte de la valeur actuelle (« +25 % », « 6 XP / soldat », « 40 »).
    pub fn texte(self, valeur: u32, cfg: &CommandantConfig) -> String {
        match self {
            Stat::Xp => format!("{} XP / soldat", cfg.xp_par_soldat_tue as u32 + valeur),
            Stat::Chance => format!("{valeur} / {}", cfg.chance_max),
            Stat::Recuperation => format!("{valeur} %"),
            _ => format!("+{valeur} %"),
        }
    }
}

// ---------------------------------------------------------------- equipement

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Rarete {
    Blanc,
    Vert,
    Bleu,
    Jaune,
    Rose,
    Violet,
    Rouge,
    Noir,
}

pub const RARETES: [Rarete; 8] = [Rarete::Blanc, Rarete::Vert, Rarete::Bleu, Rarete::Jaune, Rarete::Rose, Rarete::Violet, Rarete::Rouge, Rarete::Noir];

impl Rarete {
    pub fn pct(self) -> u32 {
        match self {
            Rarete::Blanc => 5,
            Rarete::Vert => 10,
            Rarete::Bleu => 15,
            Rarete::Jaune => 20,
            Rarete::Rose => 30,
            Rarete::Violet => 45,
            Rarete::Rouge => 65,
            Rarete::Noir => 100,
        }
    }

    pub fn nom(self) -> &'static str {
        match self {
            Rarete::Blanc => "Blanc",
            Rarete::Vert => "Vert",
            Rarete::Bleu => "Bleu",
            Rarete::Jaune => "Jaune",
            Rarete::Rose => "Rose",
            Rarete::Violet => "Violet",
            Rarete::Rouge => "Rouge",
            Rarete::Noir => "Noir",
        }
    }

    /// Couleur d'affichage (r, g, b).
    pub fn rgb(self) -> (f32, f32, f32) {
        match self {
            Rarete::Blanc => (0.90, 0.90, 0.92),
            Rarete::Vert => (0.30, 0.80, 0.35),
            Rarete::Bleu => (0.25, 0.55, 0.98),
            Rarete::Jaune => (0.98, 0.82, 0.20),
            Rarete::Rose => (0.98, 0.50, 0.75),
            Rarete::Violet => (0.62, 0.35, 0.95),
            Rarete::Rouge => (0.92, 0.22, 0.22),
            Rarete::Noir => (0.10, 0.10, 0.12),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Emplacement {
    Casque,
    Plastron,
    Arme,
    Pantalon,
    Bottes,
}

pub const EMPLACEMENTS: [Emplacement; 5] = [Emplacement::Casque, Emplacement::Plastron, Emplacement::Arme, Emplacement::Pantalon, Emplacement::Bottes];

impl Emplacement {
    pub fn index(self) -> usize {
        EMPLACEMENTS.iter().position(|e| *e == self).unwrap()
    }

    pub fn nom(self) -> &'static str {
        match self {
            Emplacement::Casque => "Casque",
            Emplacement::Plastron => "Plastron",
            Emplacement::Arme => "Arme",
            Emplacement::Pantalon => "Pantalon",
            Emplacement::Bottes => "Bottes",
        }
    }

    /// Ce que l'objet augmente.
    pub fn effet(self) -> &'static str {
        match self {
            Emplacement::Casque => "XP",
            Emplacement::Plastron => "defense",
            Emplacement::Arme => "degats",
            Emplacement::Pantalon => "revenus",
            Emplacement::Bottes => "vitesse",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Objet {
    pub emplacement: Emplacement,
    pub rarete: Rarete,
}

impl Objet {
    pub fn bonus(&self) -> u32 {
        self.rarete.pct()
    }

    pub fn nom(&self) -> String {
        format!("{} {} (+{} % {})", self.emplacement.nom(), self.rarete.nom().to_lowercase(), self.bonus(), self.emplacement.effet())
    }
}

// ---------------------------------------------------------------- commandant

#[derive(Default, Clone, Debug)]
pub struct Commandant {
    /// points places dans chaque stat (ordre de `STATS`)
    pub points_places: [u32; 7],
    pub xp: f64,     // XP dans le niveau en cours
    pub niveau: u32, // nombre de points gagnes au total
    pub points: u32, // points pas encore places
    pub equipement: [Option<Objet>; 5],
    pub inventaire: Vec<Objet>,
    pub coffres_ouverts: u32,
    /// soldats revenus a la capitale grace a la recuperation
    pub recuperes: f64,
    /// pieces orange (gagnees en recyclant, depensees pour acheter des coffres)
    pub pieces: u32,
    pub coffres_achetes: u32,
    pub recycles: u32,
}

/// Ou un objet tire d'un coffre a ete range.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rangement {
    Equipe,
    Inventaire,
}

impl Commandant {
    /// Valeur d'une stat : points x pas, sans depasser le plafond.
    pub fn valeur(&self, s: Stat, cfg: &CommandantConfig) -> u32 {
        (self.points_places[s.index()] * s.pas(cfg)).min(s.plafond(cfg))
    }

    /// Bonus de l'objet porte a cet emplacement (0 si vide).
    pub fn bonus_objet(&self, e: Emplacement) -> u32 {
        self.equipement[e.index()].map_or(0, |o| o.bonus())
    }

    /// Range un objet : equipe s'il est meilleur que celui porte (l'ancien part a l'inventaire).
    pub fn ranger(&mut self, o: Objet) -> Rangement {
        let k = o.emplacement.index();
        match self.equipement[k] {
            Some(actuel) if actuel.rarete >= o.rarete => {
                self.inventaire.push(o);
                Rangement::Inventaire
            }
            Some(actuel) => {
                self.inventaire.push(actuel);
                self.equipement[k] = Some(o);
                Rangement::Equipe
            }
            None => {
                self.equipement[k] = Some(o);
                Rangement::Equipe
            }
        }
    }

    /// Recycle l'objet n de l'inventaire : il disparait et rapporte des pieces orange.
    pub fn recycler(&mut self, n: usize, cfg: &CoffresConfig) -> Option<u32> {
        if n >= self.inventaire.len() {
            return None;
        }
        let o = self.inventaire.remove(n);
        let gain = valeur_recyclage(o.rarete, cfg);
        self.pieces += gain;
        self.recycles += 1;
        Some(gain)
    }

    /// Objets de l'inventaire qui ne battent pas celui porte au meme emplacement.
    pub fn en_trop(&self) -> Vec<usize> {
        let porte = |o: &Objet| self.equipement[o.emplacement.index()].is_some_and(|e| e.rarete >= o.rarete);
        self.inventaire.iter().enumerate().filter(|(_, o)| porte(o)).map(|(k, _)| k).collect()
    }

    /// Recycle tous les objets en trop : (nombre d'objets, pieces gagnees).
    pub fn recycler_en_trop(&mut self, cfg: &CoffresConfig) -> (u32, u32) {
        let (mut n, mut gain) = (0, 0);
        for k in self.en_trop().into_iter().rev() {
            if let Some(g) = self.recycler(k, cfg) {
                n += 1;
                gain += g;
            }
        }
        (n, gain)
    }

    /// Equipe l'objet n de l'inventaire (echange avec celui porte).
    pub fn equiper(&mut self, n: usize) {
        if n >= self.inventaire.len() {
            return;
        }
        let o = self.inventaire.remove(n);
        let k = o.emplacement.index();
        if let Some(ancien) = self.equipement[k].replace(o) {
            self.inventaire.insert(n, ancien);
        }
    }
}

/// Probabilite de chaque rarete (en %) pour une chance donnee : melange lineaire entre
/// le tableau « chance 0 » et le tableau « chance max ».
pub fn probas(chance: u32, cfg_c: &CommandantConfig, cfg: &CoffresConfig) -> [f64; 8] {
    let k = (chance as f64 / cfg_c.chance_max.max(1) as f64).clamp(0.0, 1.0);
    let mut p = [0.0; 8];
    for (i, v) in p.iter_mut().enumerate() {
        let a = cfg.proba_chance_0.get(i).copied().unwrap_or(0.0);
        let b = cfg.proba_chance_max.get(i).copied().unwrap_or(0.0);
        *v = a + (b - a) * k;
    }
    p
}

/// Pieces orange que rapporte un objet recycle.
pub fn valeur_recyclage(r: Rarete, cfg: &CoffresConfig) -> u32 {
    cfg.recyclage.get(r as usize).copied().unwrap_or(0)
}

/// Prix du prochain coffre quand on en a deja achete `achetes`.
pub fn prix_coffre(achetes: u32, cfg: &CoffresConfig) -> u32 {
    cfg.prix.get(achetes as usize).or(cfg.prix.last()).copied().unwrap_or(100)
}

pub fn tirer_rarete(chance: u32, cfg_c: &CommandantConfig, cfg: &CoffresConfig, alea: &mut Alea) -> Rarete {
    let p = probas(chance, cfg_c, cfg);
    let total: f64 = p.iter().sum();
    let mut x = (alea.u64() % 1_000_000) as f64 / 1_000_000.0 * total;
    for (i, v) in p.iter().enumerate() {
        if x < *v {
            return RARETES[i];
        }
        x -= v;
    }
    RARETES[p.iter().rposition(|v| *v > 0.0).unwrap_or(0)]
}

pub fn tirer_objet(chance: u32, cfg_c: &CommandantConfig, cfg: &CoffresConfig, alea: &mut Alea) -> Objet {
    let emplacement = EMPLACEMENTS[(alea.u64() % 5) as usize];
    Objet { emplacement, rarete: tirer_rarete(chance, cfg_c, cfg, alea) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probas_de_la_spec() {
        let (c, k) = (CommandantConfig::default(), CoffresConfig::default());
        assert_eq!(probas(0, &c, &k), [75.0, 15.0, 5.0, 4.0, 1.0, 0.0, 0.0, 0.0]);
        assert_eq!(probas(100, &c, &k), [0.0, 0.0, 0.0, 75.0, 15.0, 5.0, 4.0, 1.0]);
        let mi = probas(50, &c, &k);
        assert!((mi[3] - 39.5).abs() < 1e-9, "jaune a chance 50 : 4/2 + 75/2");
        for ch in [0, 35, 50, 100] {
            assert!((probas(ch, &c, &k).iter().sum::<f64>() - 100.0).abs() < 1e-9);
        }
    }

    #[test]
    fn tirage_suit_les_probas() {
        let (c, k) = (CommandantConfig::default(), CoffresConfig::default());
        let mut alea = Alea::new(7);
        let n = 20_000;
        let mut compte = [0usize; 8];
        for _ in 0..n {
            compte[tirer_rarete(0, &c, &k, &mut alea) as usize] += 1;
        }
        let blanc = compte[0] as f64 / n as f64 * 100.0;
        assert!((blanc - 75.0).abs() < 1.5, "blanc ~75 % : {blanc}");
        assert_eq!(compte[5] + compte[6] + compte[7], 0, "pas de violet/rouge/noir a chance 0");
        let mut compte = [0usize; 8];
        for _ in 0..n {
            compte[tirer_rarete(100, &c, &k, &mut alea) as usize] += 1;
        }
        assert_eq!(compte[0] + compte[1] + compte[2], 0, "plus de blanc/vert/bleu a chance 100");
        let jaune = compte[3] as f64 / n as f64 * 100.0;
        assert!((jaune - 75.0).abs() < 1.5, "jaune ~75 % : {jaune}");
    }

    #[test]
    fn plafonds_des_stats() {
        let c = CommandantConfig::default();
        let pts: Vec<u32> = STATS.iter().map(|s| s.points_max(&c)).collect();
        assert_eq!(pts, vec![10, 10, 10, 10, 10, 10, 20]);
        assert_eq!(pts.iter().sum::<u32>(), 80);
        let mut cmd = Commandant::default();
        cmd.points_places[Stat::Xp.index()] = 10;
        assert_eq!(cmd.valeur(Stat::Xp, &c), 10, "1 de base + 10 = 11 XP par soldat");
    }

    #[test]
    fn recyclage_et_prix() {
        let k = CoffresConfig::default();
        let vals: Vec<u32> = RARETES.iter().map(|r| valeur_recyclage(*r, &k)).collect();
        assert_eq!(vals, vec![1, 2, 3, 4, 5, 6, 7, 8]);
        let prix: Vec<u32> = (0..16).map(|n| prix_coffre(n, &k)).collect();
        assert_eq!(prix, vec![10, 13, 15, 17, 20, 25, 30, 35, 50, 60, 75, 90, 100, 100, 100, 100], "reste a 100");
        let mut c = Commandant::default();
        let o = |e, r| Objet { emplacement: e, rarete: r };
        c.ranger(o(Emplacement::Arme, Rarete::Bleu));
        c.ranger(o(Emplacement::Arme, Rarete::Blanc)); // en trop
        c.ranger(o(Emplacement::Arme, Rarete::Vert)); // en trop
        c.ranger(o(Emplacement::Casque, Rarete::Jaune));
        c.inventaire.push(o(Emplacement::Bottes, Rarete::Rose)); // rien de porte : on le garde
        assert_eq!(c.en_trop(), vec![0, 1]);
        assert_eq!(c.recycler_en_trop(&k), (2, 3), "blanc 1 + vert 2");
        assert_eq!(c.pieces, 3);
        assert_eq!(c.inventaire.len(), 1, "les bottes roses restent");
        assert_eq!(c.recycler(0, &k), Some(5));
        assert_eq!(c.recycler(0, &k), None, "inventaire vide");
        assert_eq!((c.pieces, c.recycles), (8, 3));
    }

    #[test]
    fn ranger_garde_le_meilleur() {
        let mut c = Commandant::default();
        let o = |r| Objet { emplacement: Emplacement::Arme, rarete: r };
        assert_eq!(c.ranger(o(Rarete::Vert)), Rangement::Equipe);
        assert_eq!(c.ranger(o(Rarete::Blanc)), Rangement::Inventaire);
        assert_eq!(c.ranger(o(Rarete::Rouge)), Rangement::Equipe);
        assert_eq!(c.bonus_objet(Emplacement::Arme), 65);
        assert_eq!(c.inventaire.len(), 2, "le blanc et l'ancien vert");
        c.equiper(0);
        assert_eq!(c.equipement[Emplacement::Arme.index()].unwrap().rarete, Rarete::Blanc);
        assert!(c.inventaire.iter().any(|x| x.rarete == Rarete::Rouge), "le rouge retourne a l'inventaire");
    }
}
