//! Chargement du fichier `config/config.toml`.
//! Si le fichier est absent ou invalide, la config embarquee dans l'exe est utilisee.

use serde::Deserialize;

const CONFIG_EMBARQUEE: &str = include_str!("../config/config.toml");

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub jeu: JeuConfig,
    pub carte: CarteConfig,
    #[serde(default)]
    pub ia: IaConfig,
    #[serde(default)]
    pub commandant: CommandantConfig,
    #[serde(default)]
    pub archipel: ArchipelConfig,
    #[serde(default)]
    pub continent: ContinentConfig,
    #[serde(default)]
    pub espace: EspaceConfig,
    #[serde(default)]
    pub coffres: CoffresConfig,
    #[serde(default)]
    pub amelioration: AmeliorationConfig,
    pub niveaux: Vec<NiveauConfig>,
}

/// Rythme des ameliorations : temps pour qu'une ville SEULE (avec son or a elle, sans bonus)
/// passe au niveau suivant, en secondes de jeu. Le cout en or de chaque niveau en est tire :
/// cout du niveau L+1 = temps(L) x or produit par seconde au niveau L.
/// Comme le facteur d'echelle multiplie la production ET les couts, le rythme est le meme
/// pour une ville, une ile, un territoire ou une planete.
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct AmeliorationConfig {
    /// Niveau du palier (10).
    pub palier: u32,
    /// Du niveau 1 au palier : ce temps en tout (5 s), chaque niveau 2x plus long que le precedent.
    pub duree_jusqu_au_palier_s: f64,
    /// palier -> palier + 1 (5 s).
    pub duree_palier_s: f64,
    /// palier + 1 -> palier + 2 (7 s).
    pub duree_apres_palier_s: f64,
    /// Puis + pas_s a chaque niveau (8 s, 9 s, ...).
    pub pas_s: f64,
}

impl Default for AmeliorationConfig {
    fn default() -> Self {
        AmeliorationConfig { palier: 10, duree_jusqu_au_palier_s: 5.0, duree_palier_s: 5.0, duree_apres_palier_s: 7.0, pas_s: 1.0 }
    }
}

impl AmeliorationConfig {
    /// Temps (secondes de jeu) pour qu'une ville seule passe du niveau `de` au niveau `de + 1`.
    pub fn duree(&self, de: u32) -> f64 {
        let p = self.palier.clamp(2, 40);
        let de = de.max(1);
        if de < p {
            // poids 1, 2, 4 ... 2^(p-2) : leur somme fait 2^(p-1) - 1
            let total = (1u64 << (p - 1)) as f64 - 1.0;
            self.duree_jusqu_au_palier_s * (1u64 << (de - 1)) as f64 / total
        } else if de == p {
            self.duree_palier_s
        } else {
            self.duree_apres_palier_s + (de - p - 1) as f64 * self.pas_s
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct IaConfig {
    pub active: bool,
    pub or_depart: f64,
    pub soldats_depart: f64,
    pub reflexion_s: f64,    // l'IA decide toutes les X secondes de jeu
    pub amelioration_s: f64, // toutes les X s, chaque IA gagne 1 niveau sur une ville (gratuit)
    pub marge_attaque: f64,  // n'attaque que si ses soldats >= defense x marge
    pub fractions: Vec<f64>, // parts de la ville envoyees : la plus petite qui suffit (0.1 puis 0.5)
    pub attaque_min: f64,    // une attaque d'IA fait au moins ce nombre de soldats (echelle ile)
    /// armees max en route en meme temps par IA, a chaque echelle (la derniere valeur ensuite)
    pub attaques_max_par_echelle: Vec<usize>,
    /// L'IA depense aussi son or pour ameliorer ses villes, comme ton auto level up
    /// (en plus de son niveau gratuit a rythme fixe).
    pub depense_or: bool,
    /// ... a partir de cette echelle (1 = l'ile, 2 = l'archipel...).
    pub depense_or_des_echelle: u32,
    /// Prix des niveaux pour l'IA, x celui que tu paies (2 = elle monte 2x moins vite que toi avec son or).
    pub cout_or_ia: f64,
    /// Coalition : quand tu tiens le plus de lieux, les IA t'attaquent en premier.
    pub coalition: bool,
    /// Le boss de la galaxie : niveau de depart du noyau,
    pub boss_niveau_depart: u32,
    /// sa garnison au depart (x ton armee entiere a la fin du secteur),
    pub boss_garnison: f64,
    /// et sa production (x celle d'un lieu normal du meme niveau).
    pub boss_production: f64,
}

impl Default for IaConfig {
    fn default() -> Self {
        IaConfig {
            active: true,
            or_depart: 0.0,
            soldats_depart: 2500.0,
            reflexion_s: 1.5,
            amelioration_s: 3.0,
            marge_attaque: 1.15,
            fractions: vec![0.1, 0.5],
            attaque_min: 1000.0,
            attaques_max_par_echelle: vec![1, 1, 2, 2, 2, 3],
            depense_or: true,
            depense_or_des_echelle: 2,
            cout_or_ia: 1.0,
            coalition: true,
            boss_niveau_depart: 50,
            boss_garnison: 2.0,
            boss_production: 10.0,
        }
    }
}

/// Echelle 2 : l'archipel (apres avoir conquis toute l'ile).
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct ArchipelConfig {
    pub largeur: i32,            // colonnes d'hexagones de la carte de l'archipel
    pub hauteur: i32,            // lignes
    pub iles_total: usize,       // nombre total d'iles (toi + IA + neutres)
    pub distance_min_iles: i32,  // distance minimale (en cases) entre deux iles
    pub ponts_max: usize,        // ponts max par ile (6 = un par cote de l'hexagone)
    pub ponts_retires_pct: f32,  // % de ponts retires au hasard (plus de passages obliges)
    pub rayon_capitale: i32,     // rayon (en cases) de ton ile de depart, a la forme de l'ile conquise
}

impl Default for ArchipelConfig {
    fn default() -> Self {
        ArchipelConfig { largeur: 82, hauteur: 54, iles_total: 25, distance_min_iles: 8, ponts_max: 6, ponts_retires_pct: 30.0, rayon_capitale: 6 }
    }
}

/// Echelle 3 : le continent (apres avoir conquis tout l'archipel).
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct ContinentConfig {
    pub largeur: i32,                  // colonnes d'hexagones de la carte du continent
    pub hauteur: i32,                  // lignes
    pub territoires_total: usize,      // nombre TOTAL de territoires (toi + IA + neutres)
    pub distance_min_territoires: i32, // distance minimale entre deux capitales (en cases)
    pub montagnes_pct: f32,            // % de montagnes (elles peuvent fermer des frontieres)
    pub rayon_mer: i32,                // rayon de la mer interieure ou tombe ton archipel (en cases)
}

/// Echelles 4 a 7 : systeme solaire, secteur, galaxie, univers.
#[derive(Deserialize, Clone, Debug)]
#[serde(default)]
pub struct EspaceConfig {
    pub largeur: i32,
    pub hauteur: i32,
    pub lieux_total: usize,      // planetes / systemes / secteurs / galaxies au total (toi + IA + neutres)
    pub distance_min: i32,       // distance minimale entre deux lieux (en cases)
    pub ponts_max: usize,        // routes max par lieu (6 max)
    pub ponts_retires_pct: f32,  // % de routes retirees au hasard (passages obliges)
    pub rayon_capitale: i32,     // rayon de ta capitale, ou l'echelle d'avant est posee en reduit
}

impl Default for EspaceConfig {
    fn default() -> Self {
        EspaceConfig { largeur: 100, hauteur: 66, lieux_total: 25, distance_min: 7, ponts_max: 6, ponts_retires_pct: 30.0, rayon_capitale: 6 }
    }
}

impl Default for ContinentConfig {
    fn default() -> Self {
        ContinentConfig { largeur: 96, hauteur: 64, territoires_total: 25, distance_min_territoires: 8, montagnes_pct: 10.0, rayon_mer: 9 }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct CommandantConfig {
    pub xp_base: f64,           // XP pour le 1er point
    pub xp_facteur: f64,        // chaque point suivant coute xp_facteur fois plus
    pub pct_par_point: u32,     // 1 point = +5%
    pub bonus_max: u32,         // max par bonus (en %)
    pub xp_par_soldat_tue: f64, // XP par soldat mort (les tiens et ceux d'en face) dans un combat ou tu es
    pub xp_par_conquete: f64,   // XP par conquete (x niveau de la ville)
    pub xp_max_par_soldat: u32, // stat XP : +1 par point, jusqu'a 11 XP par soldat au total
    pub chance_par_point: u32,  // stat Chance : +5 par point
    pub chance_max: u32,        // chance max (100 = coffres a 3 lignes)
}

impl Default for CommandantConfig {
    fn default() -> Self {
        CommandantConfig {
            xp_base: 100.0,
            xp_facteur: 1.5,
            pct_par_point: 5,
            bonus_max: 50,
            xp_par_soldat_tue: 1.0,
            xp_par_conquete: 0.0,
            xp_max_par_soldat: 11,
            chance_par_point: 5,
            chance_max: 100,
        }
    }
}

/// Coffres : apparition sur la carte et probabilites des raretes
/// (Blanc, Vert, Bleu, Jaune, Rose, Violet, Rouge, Noir).
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct CoffresConfig {
    pub actifs: bool,
    pub intervalle_s: f64,          // un coffre apparait toutes les X s de jeu (un seul a la fois)
    pub proba_chance_0: Vec<f64>,   // % par rarete a chance 0
    pub proba_chance_max: Vec<f64>, // % par rarete a chance max
    pub lignes_chance_max: u32,     // objets par coffre quand la chance est au max
    pub recyclage: Vec<u32>,        // pieces orange gagnees en recyclant un objet, par rarete
    pub prix: Vec<u32>,             // prix du 1er, 2e, 3e... coffre achete ; le dernier prix reste ensuite
}

impl Default for CoffresConfig {
    fn default() -> Self {
        CoffresConfig {
            actifs: true,
            intervalle_s: 90.0,
            proba_chance_0: vec![75.0, 15.0, 5.0, 4.0, 1.0, 0.0, 0.0, 0.0],
            proba_chance_max: vec![0.0, 0.0, 0.0, 75.0, 15.0, 5.0, 4.0, 1.0],
            lignes_chance_max: 3,
            recyclage: vec![1, 2, 3, 4, 5, 6, 7, 8],
            prix: vec![10, 13, 15, 17, 20, 25, 30, 35, 50, 60, 75, 90, 100],
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct JeuConfig {
    pub ticks_par_seconde: u32,
    pub or_depart: f64,
    pub soldats_depart: f64,
    pub niveau_ville_depart: u32,
    /// Nombre total de villes sur l'ile (toi + IA + neutres).
    #[serde(alias = "villes_neutres")]
    pub villes_total: usize,
    pub secondes_par_case: f64,
    pub neutres_produisent: bool,
    #[serde(default = "un")]
    pub niveau_neutre: u32,
    /// Niveau max de tes villes (iles, territoires, planetes...), a toutes les echelles.
    #[serde(default = "cent")]
    pub niveau_max_joueur: u32,
    /// Niveau max des villes des IA a chaque echelle : ile, archipel, continent,
    /// systeme solaire, secteur, galaxie. Au-dela du tableau, la derniere valeur.
    #[serde(default = "niveaux_max_defaut", alias = "niveau_max_par_echelle")]
    pub niveau_max_ia_par_echelle: Vec<u32>,
    /// Niveau max de la capitale du boss (le noyau de la galaxie).
    #[serde(default = "cent_vingt_cinq")]
    pub niveau_max_boss: u32,
    /// Niveaux perdus par une ville quand elle est capturee (par n'importe qui), niveau 1 minimum.
    #[serde(default = "trois", alias = "niveaux_perdus_par_attaque")]
    pub niveaux_perdus_a_la_capture: u32,
    /// Quand tu tiens ce % des lieux, tous les autres capitulent (0 = jamais).
    #[serde(default = "quatre_vingts")]
    pub capitulation_pct: f64,
}

fn quatre_vingts() -> f64 {
    80.0
}

fn un() -> u32 {
    1
}
fn niveaux_max_defaut() -> Vec<u32> {
    vec![10, 15, 25, 50, 75, 100]
}
fn cent() -> u32 {
    100
}
fn cent_vingt_cinq() -> u32 {
    125
}
fn trois() -> u32 {
    3
}

#[derive(Debug, Clone, Deserialize)]
pub struct CarteConfig {
    pub largeur: i32,
    pub hauteur: i32,
    pub taille_hex: f32,
    pub distance_min_villes: i32,
    pub seed: u64,
    #[serde(default = "montagnes_defaut")]
    pub montagnes_pct: f32,
}

fn montagnes_defaut() -> f32 {
    12.0
}

#[derive(Debug, Clone, Deserialize)]
pub struct NiveauConfig {
    pub level: u32,
    pub prod_unite: f64,
    pub prod_gold: f64,
    pub rempart: f64,
    /// Calcule a partir de `[amelioration]` (voir `Config::valider`) : la valeur du fichier est ignoree.
    #[serde(default)]
    pub min_gold_update: f64,
    pub soldats_neutre: f64,
}

impl NiveauConfig {
    /// Rempart = bonus de defense en pourcentage : rempart 10 -> x1.10.
    pub fn multiplicateur_defense(&self) -> f64 {
        (1.0 + self.rempart / 100.0).max(0.0001)
    }
}

/// Dossier `config/` utilise : a cote de l'exe s'il y a un config.toml, sinon le dossier courant.
pub fn dossier_config() -> std::path::PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let d = dir.join("config");
            if d.join("config.toml").exists() {
                return d;
            }
        }
    }
    std::path::PathBuf::from("config")
}

impl Config {
    /// Cherche `config/config.toml` a cote de l'exe puis dans le dossier courant.
    pub fn charger() -> (Config, String) {
        let mut chemins = vec![std::path::PathBuf::from("config/config.toml")];
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                chemins.insert(0, dir.join("config").join("config.toml"));
            }
        }
        for c in chemins {
            if let Ok(txt) = std::fs::read_to_string(&c) {
                match toml::from_str::<Config>(&txt) {
                    Ok(cfg) => return (cfg.valider(), format!("Config : {}", c.display())),
                    Err(e) => eprintln!("Config invalide ({}) : {e}", c.display()),
                }
            }
        }
        let cfg: Config = toml::from_str(CONFIG_EMBARQUEE).expect("config embarquee invalide");
        (cfg.valider(), "Config : embarquee (fichier introuvable)".to_string())
    }

    fn valider(mut self) -> Config {
        self.niveaux.sort_by_key(|n| n.level);
        assert!(!self.niveaux.is_empty(), "il faut au moins un niveau dans la config");
        // au-dela du dernier niveau ecrit, la suite continue avec le meme ecart (jusqu'au boss)
        let voulu = self.jeu.niveau_max_ia_par_echelle.iter().copied().max().unwrap_or(1).max(self.jeu.niveau_max_boss).max(self.jeu.niveau_max_joueur);
        while self.niveaux.last().unwrap().level < voulu {
            let n = self.niveaux.len();
            let b = self.niveaux[n - 1].clone();
            let a = if n >= 2 { self.niveaux[n - 2].clone() } else { b.clone() };
            self.niveaux.push(NiveauConfig {
                level: b.level + 1,
                prod_unite: b.prod_unite + (b.prod_unite - a.prod_unite),
                prod_gold: b.prod_gold + (b.prod_gold - a.prod_gold),
                rempart: b.rempart + (b.rempart - a.rempart),
                min_gold_update: b.min_gold_update + (b.min_gold_update - a.min_gold_update),
                soldats_neutre: b.soldats_neutre + (b.soldats_neutre - a.soldats_neutre),
            });
        }
        // cout de chaque niveau = temps voulu pour une ville seule x l'or qu'elle produit
        for i in 0..self.niveaux.len() {
            self.niveaux[i].min_gold_update = if i == 0 {
                0.0
            } else {
                let avant = &self.niveaux[i - 1];
                self.amelioration.duree(avant.level) * avant.prod_gold
            };
        }
        self.jeu.ticks_par_seconde = self.jeu.ticks_par_seconde.max(1);
        self
    }

    pub fn niveau_max(&self) -> u32 {
        self.niveaux.last().map(|n| n.level).unwrap_or(1)
    }

    /// Stats d'un niveau (le plus proche si absent).
    pub fn niveau(&self, level: u32) -> &NiveauConfig {
        self.niveaux
            .iter()
            .find(|n| n.level == level)
            .unwrap_or_else(|| {
                if level < self.niveaux[0].level {
                    &self.niveaux[0]
                } else {
                    self.niveaux.last().unwrap()
                }
            })
    }
}
