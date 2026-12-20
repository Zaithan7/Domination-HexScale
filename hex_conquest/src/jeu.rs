//! Etat du jeu et regles : villes, production, armees, combats, ameliorations,
//! commandant (XP) et IA (jusqu'a 4, en chacun pour soi, voir `ia.rs`).

use crate::alea::Alea;
use crate::echelle::{Echelle, Liaisons};
use crate::carte::{Carte, Case};
use crate::config::Config;
use crate::couleurs::{couleurs_ia, PALETTE};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Proprio {
    Joueur,
    Ia(usize), // numero de l'IA (0 a 9) ; sa couleur est dans Jeu::couleurs_ia
    Neutre,
}

pub const MAX_IA: usize = 10;
/// Nombres d'IA proposes dans le menu "Jouer".
pub const CHOIX_IA: [usize; 4] = [1, 3, 5, 10];

impl Proprio {
    #[allow(dead_code)]
    pub fn est_ia(self) -> bool {
        matches!(self, Proprio::Ia(_))
    }
}

/// "IA rouge", "IA jaune"... selon les couleurs donnees aux IA (voir `couleurs.rs`).
pub fn nom_couleur_ia(couleurs_ia: &[usize], id: usize) -> String {
    match couleurs_ia.get(id) {
        Some(&c) => format!("IA {}", PALETTE[c].nom_ia),
        None => format!("IA {}", id + 1),
    }
}

#[derive(Clone)]
pub struct Ville {
    pub nom: String,
    pub case: Case,
    pub proprio: Proprio,
    pub level: u32,
    pub soldats: f64,
}

/// Ce qui vient de se passer pour toi (pour les sons) : vide par l'affichage a chaque image.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Evenement {
    /// tu envoies une armee
    Envoi,
    /// un combat ou tu es, sans prise de ville
    Combat,
    /// tu prends une ville
    Capture,
    /// tu perds une ville
    Perte,
    /// une de tes villes monte de niveau
    Amelioration,
    /// ton commandant gagne un point
    Point,
    /// tu tiens assez de lieux : tous les autres se rendent
    Capitulation,
    /// tu as pris le lieu du coffre : il s'ouvre
    Coffre,
}

/// Un combat a montrer a l'ecran (etincelles, onde) : vide par l'affichage a chaque image.
#[derive(Clone, Copy, Debug)]
pub struct Impact {
    pub ville: usize,
    /// la ville a change de proprietaire
    pub capture: bool,
}

pub struct Armee {
    pub proprio: Proprio,
    pub soldats: f64,
    #[allow(dead_code)] // utile pour les rapports des versions suivantes
    pub depart: usize,
    pub cible: usize,
    pub chemin: Vec<Case>,
    pub temps: f64,        // secondes ecoulees depuis le depart
    pub bonus_degats: f64, // bonus du commandant au depart (0.2 = +20%)
    pub sec_par_case: f64, // vitesse fixee au depart (bonus du commandant inclus)
}

impl Armee {
    pub fn duree_totale(&self) -> f64 {
        (self.chemin.len().saturating_sub(1)) as f64 * self.sec_par_case
    }

    /// Puissance d'attaque = soldats x (1 + bonus degats).
    pub fn puissance(&self) -> f64 {
        self.soldats * (1.0 + self.bonus_degats)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ton {
    Bon,
    Mauvais,
    Info,
}

pub struct Rapport {
    pub texte: String,
    pub ton: Ton,
}

pub use crate::commandant::{Commandant, Objet, Rangement, Stat};

pub struct Jeu {
    pub cfg: Config,
    pub carte: Carte,
    pub villes: Vec<Ville>,
    pub armees: Vec<Armee>,
    pub or: f64,
    pub or_ia: Vec<f64>,           // or de chaque IA
    pub nb_ia: usize,
    pub ia_eliminees: Vec<bool>,
    pub rapports: Vec<Rapport>,
    pub temps_total: f64,
    pub seed: u64,
    pub ticks: u64,
    pub commandant: Commandant,
    pub auto_level: bool,
    pub(crate) ia_chrono: f64,
    /// Evenements a jouer en son (vides par l'affichage).
    pub evenements: Vec<Evenement>,
    /// combats recents pour les effets visuels (limite a 128 : le bot de mesure ne les vide jamais)
    pub impacts: Vec<Impact>,
    /// lieu ou se trouve le coffre (un seul a la fois)
    pub coffre: Option<usize>,
    pub(crate) coffre_chrono: f64,
    /// coffres ouverts a montrer (animation) : les objets et ou ils ont ete ranges
    pub coffres_a_montrer: Vec<Vec<(Objet, Rangement)>>,
    pub(crate) alea_coffres: Alea,
    pub(crate) ia_chrono_niveau: f64, // temps depuis la derniere amelioration gratuite des IA
    /// moment (temps_total) ou les derniers lieux ont capitule, pour l'afficher
    pub capitulation_a: Option<f64>,
    pub(crate) ia_capitales: Vec<usize>, // capitale de chaque IA (centre de son expansion)
    /// Echelle des valeurs : 1 sur l'ile. Sur l'archipel, production, soldats, or et couts
    /// sont multiplies par ce facteur (= le rendement de toutes tes villes de l'ile).
    pub mult: f64,
    /// Taille minimale d'une attaque d'IA : `ia.attaque_min` sur l'ile,
    /// puis le total des troupes du joueur a la fin de l'ile sur l'archipel.
    pub attaque_min_ia: f64,
    /// Echelle en cours : l'ile, l'archipel ou le continent.
    pub echelle: Echelle,
    /// A partir de l'archipel : les liaisons (ponts, frontieres) par ou passent les armees.
    pub liaisons: Option<Liaisons>,
    /// Nom de ta toute premiere capitale : ta nation le garde a chaque echelle ("Ile Drakmor"...).
    pub nom_capitale: String,
    /// Tes lieux de l'echelle d'avant, en petits points sur ta capitale (souvenir de ta conquete).
    pub souvenirs: Vec<Case>,
    /// Galaxie : la capitale du boss (le noyau). La prendre = gagner.
    pub noyau_boss: Option<usize>,
    /// Le dernier dezoom : l'ancienne carte et ou elle tombe dans la nouvelle (pour l'animation).
    pub transition: Option<crate::echelle::Transition>,
    /// Disque de ta capitale (centre, rayon) ou l'ancienne carte est posee en reduit.
    pub zone_capitale: Option<(Case, i32)>,
    /// Cases de route spatiale posees sur le vide (dessinees en fines routes).
    pub routes: Vec<bool>,
    /// Soleil du systeme solaire (pour dessiner les orbites).
    pub etoile: Option<Case>,
    /// Galaxie : ou dessiner la spirale en fond.
    pub fond_galaxie: Option<crate::galaxie::FondGalaxie>,
    /// Region de chaque case (index de la ville la plus proche par la terre), voir `Carte::regions`.
    pub regions: Vec<Option<usize>>,
    /// Couleur de nation du joueur (index dans `couleurs::PALETTE`).
    pub couleur_joueur: usize,
    /// Couleur de chaque IA : jamais celle du joueur, les plus differentes d'abord.
    pub couleurs_ia: Vec<usize>,
}

pub(crate) const NOMS: [&str; 40] = [
    "Aldria", "Brumeval", "Corvane", "Dunmoor", "Estrelle", "Faucombe", "Galdor", "Hautegarde",
    "Isenbrook", "Jorvik", "Karsten", "Lunemer", "Mirebois", "Norvale", "Orlande", "Pierrelune",
    "Quarnel", "Rochefer", "Sylvane", "Thalor", "Ulmeraie", "Valombre", "Westmark", "Xandre",
    "Ysaline", "Zephyrin", "Arvelle", "Boisclair", "Cendral", "Drakmor", "Elmira", "Fendor",
    "Glaive", "Havrelin", "Ironvale", "Jadis", "Korrin", "Lorvane", "Mordant", "Nivelle",
];

impl Jeu {
    /// Nouvelle partie (joueur en bleu royal), voir `nouveau_avec_couleur`.
    #[allow(dead_code)] // utilise par les tests
    pub fn nouveau(cfg: Config, nb_ia: usize) -> Jeu {
        Jeu::nouveau_avec_couleur(cfg, nb_ia, 0)
    }

    /// Nouvelle partie contre `nb_ia` IA (0 a 10), qui s'attaquent aussi entre elles.
    /// `couleur` = couleur de nation du joueur ; les IA prennent des couleurs differentes.
    pub fn nouveau_avec_couleur(cfg: Config, nb_ia: usize, couleur: usize) -> Jeu {
        let (mut alea, seed) = if cfg.carte.seed != 0 {
            (Alea::new(cfg.carte.seed), cfg.carte.seed)
        } else {
            Alea::depuis_horloge()
        };
        let nb_ia = if cfg.ia.active { nb_ia.min(MAX_IA) } else { 0 };
        let couleur = couleur.min(PALETTE.len() - 1);
        let couleurs = couleurs_ia(couleur, nb_ia);
        // villes_total au total : toi + les IA + le reste en neutres (au moins 1 neutre)
        let nb_villes = cfg.jeu.villes_total.max(nb_ia + 2);

        // On regenere tant que l'ile n'est pas assez grande pour placer toutes les villes.
        let mut essais = 0;
        loop {
            essais += 1;
            let carte = Carte::generer_ile(cfg.carte.largeur, cfg.carte.hauteur, cfg.carte.montagnes_pct, &mut alea);
            if carte.nb_plaines() < nb_villes * 6 && essais < 50 {
                continue;
            }
            let mut dist_min = cfg.carte.distance_min_villes.max(1);
            let cases = loop {
                if let Some(c) = placer_villes(&carte, nb_villes, dist_min, &mut alea) {
                    break Some(c);
                }
                if dist_min <= 1 {
                    break None;
                }
                dist_min -= 1;
            };
            let Some(mut cases) = cases else { continue };
            if !toutes_reliees(&carte, &cases) {
                continue;
            }
            // Capitales des IA (index 1..=nb_ia) : chacune le plus loin possible
            // du joueur et des autres capitales deja choisies.
            for k in 1..=nb_ia {
                let loin = (k..cases.len())
                    .max_by_key(|&i| (0..k).map(|j| cases[j].distance(cases[i])).min().unwrap_or(0))
                    .unwrap();
                cases.swap(k, loin);
            }

            let mut noms: Vec<&str> = NOMS.to_vec();
            alea.melanger(&mut noms);
            let niv_neutre = cfg.jeu.niveau_neutre.max(1);
            let mut villes = Vec::with_capacity(nb_villes);
            for (i, case) in cases.into_iter().enumerate() {
                let nom = noms.get(i).map(|s| s.to_string()).unwrap_or(format!("Ville {i}"));
                let ville = if i == 0 {
                    Ville {
                        nom: format!("{nom} (capitale)"),
                        case,
                        proprio: Proprio::Joueur,
                        level: cfg.jeu.niveau_ville_depart,
                        soldats: cfg.jeu.soldats_depart,
                    }
                } else if i <= nb_ia {
                    Ville {
                        nom: format!("{nom} ({})", nom_couleur_ia(&couleurs, i - 1)),
                        case,
                        proprio: Proprio::Ia(i - 1),
                        level: 1,
                        soldats: cfg.ia.soldats_depart,
                    }
                } else {
                    Ville {
                        nom,
                        case,
                        proprio: Proprio::Neutre,
                        level: niv_neutre,
                        soldats: cfg.niveau(niv_neutre).soldats_neutre,
                    }
                };
                villes.push(ville);
            }
            let or = cfg.jeu.or_depart;
            let attaque_min_ia = cfg.ia.attaque_min;
            let nom_capitale = noms.first().map(|s| s.to_string()).unwrap_or_default();
            let regions = carte.regions(&villes.iter().map(|v| v.case).collect::<Vec<_>>());
            let or_ia = vec![cfg.ia.or_depart; nb_ia];
            return Jeu {
                cfg,
                carte,
                villes,
                armees: Vec::new(),
                or,
                or_ia,
                nb_ia,
                ia_eliminees: vec![false; nb_ia],
                rapports: Vec::new(),
                temps_total: 0.0,
                seed,
                ticks: 0,
                commandant: Commandant::default(),
                auto_level: false,
                ia_chrono: 0.0,
                evenements: Vec::new(),
                ia_chrono_niveau: 0.0,
                capitulation_a: None,
                impacts: Vec::new(),
                coffre: None,
                coffre_chrono: 0.0,
                coffres_a_montrer: Vec::new(),
                alea_coffres: Alea::new(seed ^ 0xC0FF_EE00_C0FF_EE00),
                ia_capitales: (1..=nb_ia).collect(),
                attaque_min_ia,
                mult: 1.0,
                echelle: Echelle::Ile,
                liaisons: None,
                nom_capitale,
                souvenirs: Vec::new(),
                noyau_boss: None,
                transition: None,
                zone_capitale: None,
                routes: Vec::new(),
                etoile: None,
                fond_galaxie: None,
                regions,
                couleur_joueur: couleur,
                couleurs_ia: couleurs,
            };
        }
    }

    /// "IA rouge", "IA jaune"...
    pub fn nom_ia(&self, id: usize) -> String {
        nom_couleur_ia(&self.couleurs_ia, id)
    }

    /// Ville dont la region contient la case `c` (None pour l'ocean).
    pub fn region_de(&self, c: Case) -> Option<usize> {
        if !self.carte.dans(c) {
            return None;
        }
        self.regions[(c.row * self.carte.largeur + c.col) as usize]
    }

    pub fn dt_tick(&self) -> f64 {
        1.0 / self.cfg.jeu.ticks_par_seconde as f64
    }

    /// Une mise a jour de la simulation (appelee 64 fois par seconde).
    pub fn tick(&mut self) {
        let dt = self.dt_tick();
        self.ticks += 1;
        self.temps_total += dt;

        // Production (bonus revenus du commandant pour le joueur)
        let bonus_rev = 1.0 + self.bonus_revenus();
        let m = self.mult;
        let noyau = self.noyau_boss;
        for (i, v) in self.villes.iter_mut().enumerate() {
            let stats = self.cfg.niveau(v.level);
            match v.proprio {
                Proprio::Joueur => {
                    v.soldats += stats.prod_unite * m * bonus_rev * dt;
                    self.or += stats.prod_gold * m * bonus_rev * dt;
                }
                Proprio::Ia(id) => {
                    // le noyau du boss produit comme tout un secteur
                    let k = if noyau == Some(i) { self.cfg.ia.boss_production.max(1.0) } else { 1.0 };
                    v.soldats += stats.prod_unite * m * k * dt;
                    self.or_ia[id] += stats.prod_gold * m * k * dt;
                }
                Proprio::Neutre if self.cfg.jeu.neutres_produisent => {
                    v.soldats += stats.prod_unite * m * dt;
                }
                Proprio::Neutre => {}
            }
        }

        // Deplacement des armees
        let mut arrivees = Vec::new();
        for (i, a) in self.armees.iter_mut().enumerate() {
            a.temps += dt;
            if a.temps >= a.duree_totale() {
                arrivees.push(i);
            }
        }
        for i in arrivees.into_iter().rev() {
            let a = self.armees.remove(i);
            self.resoudre_arrivee(a);
        }

        if self.auto_level {
            self.ameliorer_tout(Proprio::Joueur);
        }

        self.verifier_capitulation();
        self.gerer_coffre(dt);

        // IA
        if self.nb_ia > 0 {
            // amelioration gratuite : 1 niveau par IA toutes les `amelioration_s` secondes
            self.ia_chrono_niveau += dt;
            let periode = self.cfg.ia.amelioration_s.max(0.1);
            if self.ia_chrono_niveau >= periode {
                self.ia_chrono_niveau -= periode;
                self.ia_monter_un_niveau();
            }
            self.ia_chrono += dt;
            if self.ia_chrono >= self.cfg.ia.reflexion_s {
                self.ia_chrono -= self.cfg.ia.reflexion_s;
                self.ia_penser();
            }
        }
    }

    pub(crate) fn resoudre_arrivee(&mut self, a: Armee) {
        let stats = self.cfg.niveau(self.villes[a.cible].level);
        let rempart = stats.rempart;
        let bonus_def = if self.villes[a.cible].proprio == Proprio::Joueur { 1.0 + self.bonus_defense() } else { 1.0 };
        let mult = stats.multiplicateur_defense() * bonus_def;
        // XP : chaque soldat mort dans un combat ou tu es (les tiens ET ceux d'en face) = 1 XP
        let xp_soldat = self.xp_par_soldat();
        let xp_conquete = self.cfg.commandant.xp_par_conquete;
        let joueur_implique = a.proprio == Proprio::Joueur || self.villes[a.cible].proprio == Proprio::Joueur;
        let morts;
        let morts_joueur;
        let def_proprio = self.villes[a.cible].proprio;
        let v = &mut self.villes[a.cible];
        let (nom, level) = (v.nom.clone(), v.level);

        if v.proprio == a.proprio {
            v.soldats += a.soldats;
            if a.proprio == Proprio::Joueur {
                self.rapport(format!("Renfort : +{} soldats a {}", a.soldats as i64, nom), Ton::Info);
            }
            return;
        }

        let attaque = a.puissance();
        let defense = v.soldats * mult;
        if attaque > defense {
            // Victoire de l'attaquant (strictement superieur).
            // Survivants : puissance restante ramenee en soldats.
            let survivants = (attaque - defense) / (1.0 + a.bonus_degats);
            let tues_def = v.soldats;
            morts = tues_def + (a.soldats - survivants).max(0.0);
            morts_joueur = if a.proprio == Proprio::Joueur { (a.soldats - survivants).max(0.0) } else if def_proprio == Proprio::Joueur { tues_def } else { 0.0 };
            v.proprio = a.proprio;
            v.soldats = survivants;
            match (a.proprio, def_proprio) {
                (Proprio::Joueur, _) => {
                    self.rapport(
                        format!(
                            "VICTOIRE a {nom} (niv {level}) : {} att vs {} def (+{rempart}% rempart = {}). Ville prise, {} survivants.",
                            attaque as i64, tues_def as i64, defense as i64, survivants as i64
                        ),
                        Ton::Bon,
                    );
                    self.gagner_xp(xp_conquete * level as f64);
                }
                (Proprio::Ia(k), Proprio::Joueur) => {
                    let txt = format!("L'{} a pris ta ville {nom} ({} att vs {} def)", self.nom_ia(k).to_uppercase(), attaque as i64, defense as i64);
                    self.rapport(txt, Ton::Mauvais);
                }
                (Proprio::Ia(k), Proprio::Ia(m)) => {
                    self.rapport(format!("L'{} a pris {nom} a l'{}", self.nom_ia(k), self.nom_ia(m)), Ton::Info);
                }
                (Proprio::Ia(k), _) => self.rapport(format!("L'{} a pris {nom} (neutre)", self.nom_ia(k)), Ton::Info),
                (Proprio::Neutre, _) => {}
            }
            if let Proprio::Ia(m) = def_proprio {
                self.verifier_elimination(m);
            }
        } else {
            // Egalite ou defense plus forte : victoire de la defense
            let pertes_def = (attaque / mult).min(v.soldats);
            let def_avant = v.soldats;
            v.soldats -= pertes_def;
            morts = pertes_def + a.soldats;
            morts_joueur = if a.proprio == Proprio::Joueur { a.soldats } else if def_proprio == Proprio::Joueur { pertes_def } else { 0.0 };
            match (a.proprio, def_proprio) {
                (Proprio::Joueur, _) => {
                    self.rapport(
                        format!(
                            "DEFAITE a {nom} (niv {level}) : {} att vs {} def (+{rempart}% rempart = {}). Armee detruite, {} def tues.",
                            attaque as i64,
                            def_avant as i64,
                            defense as i64,
                            pertes_def as i64
                        ),
                        Ton::Mauvais,
                    );
                }
                (Proprio::Ia(k), Proprio::Joueur) => {
                    self.rapport(format!("{nom} a repousse l'{} ({} att vs {} def)", self.nom_ia(k), attaque as i64, defense as i64), Ton::Bon);
                }
                _ => {}
            }
            // une IA sans ville dont la derniere armee vient de mourir
            if let Proprio::Ia(k) = a.proprio {
                self.verifier_elimination(k);
            }
        }
        // recuperation : une partie de tes morts revient a ta capitale
        let recup = morts_joueur * self.recuperation();
        if recup > 0.0 {
            if let Some(c) = self.capitale_joueur() {
                self.villes[c].soldats += recup;
                self.commandant.recuperes += recup;
            }
        }
        if self.impacts.len() < 128 {
            let capture = self.villes[a.cible].proprio != def_proprio;
            self.impacts.push(Impact { ville: a.cible, capture });
        }
        if joueur_implique {
            self.gagner_xp(morts * xp_soldat);
            let apres = self.villes[a.cible].proprio;
            self.evenements.push(if apres != def_proprio && apres == Proprio::Joueur {
                Evenement::Capture
            } else if apres != def_proprio && def_proprio == Proprio::Joueur {
                Evenement::Perte
            } else {
                Evenement::Combat
            });
        }
        // Ville capturee (par le joueur ou une IA, IA contre IA comprise) : -3 niveaux, niveau 1 minimum.
        // (les renforts sont sortis plus haut : si l'attaquant possede la ville, c'est une capture)
        if self.villes[a.cible].proprio == a.proprio {
            self.abimer(a.cible, level, a.proprio, def_proprio);
        }
    }

    /// La ville `i` vient d'etre capturee (niveau `avant`) : elle perd `niveaux_perdus_a_la_capture` niveaux.
    fn abimer(&mut self, i: usize, avant: u32, attaquant: Proprio, ancien: Proprio) {
        let perte = self.cfg.jeu.niveaux_perdus_a_la_capture;
        let apres = avant.saturating_sub(perte).max(1);
        if apres == avant {
            return;
        }
        self.villes[i].level = apres;
        // rapport seulement si le joueur est concerne (attaquant ou ville a lui)
        if attaquant == Proprio::Joueur || ancien == Proprio::Joueur {
            let nom = self.villes[i].nom.clone();
            self.rapport(format!("{nom} est abimee : niveau {avant} -> {apres}"), Ton::Info);
        }
    }

    /// Une IA sans ville ni armee est eliminee.
    fn verifier_elimination(&mut self, id: usize) {
        if self.ia_eliminees[id] {
            return;
        }
        let p = Proprio::Ia(id);
        if self.nb_villes(p) == 0 && !self.armees.iter().any(|a| a.proprio == p) {
            self.ia_eliminees[id] = true;
            self.rapport(format!("L'{} est eliminee !", self.nom_ia(id).to_uppercase()), Ton::Bon);
        }
    }

    pub(crate) fn rapport(&mut self, texte: String, ton: Ton) {
        self.rapports.push(Rapport { texte, ton });
        if self.rapports.len() > 50 {
            self.rapports.remove(0);
        }
    }

    // ------------------------------------------------------------ commandant

    /// XP necessaire pour gagner le prochain point : xp_base x facteur^niveau (exponentiel).
    pub fn xp_requise(&self) -> f64 {
        let c = &self.cfg.commandant;
        c.xp_base * c.xp_facteur.powi(self.commandant.niveau as i32)
    }

    /// Nombre de points pour tout maximiser (somme des 7 stats : 80 par defaut).
    pub fn points_max(&self) -> u32 {
        crate::commandant::STATS.iter().map(|s| s.points_max(&self.cfg.commandant)).sum()
    }

    /// Valeur d'une stat (sans l'equipement).
    pub fn stat(&self, s: Stat) -> u32 {
        self.commandant.valeur(s, &self.cfg.commandant)
    }

    /// Gagne de l'XP (le casque l'augmente).
    pub fn gagner_xp(&mut self, xp: f64) {
        if xp <= 0.0 || self.commandant.niveau >= self.points_max() {
            return;
        }
        let casque = 1.0 + self.commandant.bonus_objet(crate::commandant::Emplacement::Casque) as f64 / 100.0;
        self.commandant.xp += xp * casque;
        while self.commandant.niveau < self.points_max() && self.commandant.xp >= self.xp_requise() {
            self.commandant.xp -= self.xp_requise();
            self.commandant.niveau += 1;
            self.commandant.points += 1;
            self.evenements.push(Evenement::Point);
            let n = self.commandant.niveau;
            self.rapport(format!("Commandant niveau {n} : +1 point a placer"), Ton::Bon);
        }
        if self.commandant.niveau >= self.points_max() {
            self.commandant.xp = 0.0;
        }
    }

    /// Place 1 point dans une stat. Definitif.
    pub fn depenser_point(&mut self, s: Stat) -> Result<(), String> {
        let c = self.cfg.commandant.clone();
        if self.commandant.points == 0 {
            return Err("Pas de point : gagne de l'XP en combattant".into());
        }
        if self.commandant.points_places[s.index()] >= s.points_max(&c) {
            return Err(format!("{} deja au max", s.nom()));
        }
        self.commandant.points_places[s.index()] += 1;
        self.commandant.points -= 1;
        Ok(())
    }

    /// Bonus d'attaque : stat Attaque + Arme (0.2 = +20 %).
    pub fn bonus_degats(&self) -> f64 {
        (self.stat(Stat::Attaque) + self.commandant.bonus_objet(crate::commandant::Emplacement::Arme)) as f64 / 100.0
    }

    /// Bonus de defense de tes villes : stat Defense + Plastron.
    pub fn bonus_defense(&self) -> f64 {
        (self.stat(Stat::Defense) + self.commandant.bonus_objet(crate::commandant::Emplacement::Plastron)) as f64 / 100.0
    }

    /// Bonus de production : stat Revenus + Pantalon.
    pub fn bonus_revenus(&self) -> f64 {
        (self.stat(Stat::Revenus) + self.commandant.bonus_objet(crate::commandant::Emplacement::Pantalon)) as f64 / 100.0
    }

    /// Bonus de vitesse de marche : stat Vitesse + Bottes.
    pub fn bonus_vitesse(&self) -> f64 {
        (self.stat(Stat::Vitesse) + self.commandant.bonus_objet(crate::commandant::Emplacement::Bottes)) as f64 / 100.0
    }

    /// XP par soldat mort : 1 de base + 1 par point de la stat XP.
    pub fn xp_par_soldat(&self) -> f64 {
        self.cfg.commandant.xp_par_soldat_tue + self.stat(Stat::Xp) as f64
    }

    /// Part des soldats morts qui reviennent a ta capitale (0.25 = 25 %).
    pub fn recuperation(&self) -> f64 {
        self.stat(Stat::Recuperation) as f64 / 100.0
    }

    /// Secondes par case avec le bonus vitesse : +50% de vitesse -> 3 s / 1.5 = 2 s.
    pub fn sec_par_case(&self) -> f64 {
        self.cfg.jeu.secondes_par_case / (1.0 + self.bonus_vitesse())
    }

    /// Defense d'un lieu : soldats x rempart, et le bonus de defense si c'est le tien.
    pub fn defense_de(&self, i: usize) -> f64 {
        let v = &self.villes[i];
        let bonus = if v.proprio == Proprio::Joueur { 1.0 + self.bonus_defense() } else { 1.0 };
        v.soldats * self.cfg.niveau(v.level).multiplicateur_defense() * bonus
    }

    /// Ta capitale (le lieu 0) si elle est a toi, sinon ton lieu le plus garni.
    pub fn capitale_joueur(&self) -> Option<usize> {
        if self.villes.first().is_some_and(|v| v.proprio == Proprio::Joueur) {
            return Some(0);
        }
        (0..self.villes.len()).filter(|i| self.villes[*i].proprio == Proprio::Joueur).max_by(|a, b| self.villes[*a].soldats.total_cmp(&self.villes[*b].soldats))
    }

    // ------------------------------------------------------------- coffres

    /// Un coffre apparait toutes les `intervalle_s` sur un lieu qui n'est pas a toi ;
    /// il s'ouvre quand tu prends ce lieu.
    fn gerer_coffre(&mut self, dt: f64) {
        if !self.cfg.coffres.actifs {
            return;
        }
        match self.coffre {
            Some(i) if self.villes[i].proprio == Proprio::Joueur => {
                self.coffre = None;
                self.ouvrir_coffre();
                self.evenements.push(Evenement::Coffre);
            }
            Some(_) => {}
            None => {
                self.coffre_chrono += dt;
                if self.coffre_chrono >= self.cfg.coffres.intervalle_s && !self.gagne() {
                    self.coffre_chrono = 0.0;
                    let libres: Vec<usize> = (0..self.villes.len()).filter(|i| self.villes[*i].proprio != Proprio::Joueur).collect();
                    if !libres.is_empty() {
                        let i = libres[(self.alea_coffres.u64() % libres.len() as u64) as usize];
                        self.coffre = Some(i);
                        let nom = self.villes[i].nom.clone();
                        self.rapport(format!("Un coffre est apparu sur {nom} : prends-le !"), Ton::Bon);
                    }
                }
            }
        }
    }

    /// Ouvre un coffre : 1 objet (3 quand la chance est au max), range tout de suite.
    pub fn ouvrir_coffre(&mut self) {
        let (cc, ck) = (self.cfg.commandant.clone(), self.cfg.coffres.clone());
        let chance = self.stat(Stat::Chance);
        let lignes = if chance >= cc.chance_max { ck.lignes_chance_max.max(1) } else { 1 };
        let mut obtenus = Vec::new();
        for _ in 0..lignes {
            let o = crate::commandant::tirer_objet(chance, &cc, &ck, &mut self.alea_coffres);
            let r = self.commandant.ranger(o);
            obtenus.push((o, r));
        }
        self.commandant.coffres_ouverts += 1;
        let noms: Vec<String> = obtenus.iter().map(|(o, _)| o.nom()).collect();
        self.rapport(format!("Coffre ouvert : {}", noms.join(", ")), Ton::Bon);
        if self.coffres_a_montrer.len() < 8 {
            self.coffres_a_montrer.push(obtenus);
        }
    }

    /// Prix du prochain coffre achete (il monte a chaque achat).
    pub fn prix_coffre(&self) -> u32 {
        crate::commandant::prix_coffre(self.commandant.coffres_achetes, &self.cfg.coffres)
    }

    /// Achete un coffre avec les pieces orange et l'ouvre tout de suite.
    pub fn acheter_coffre(&mut self) -> Result<u32, String> {
        let prix = self.prix_coffre();
        if self.commandant.pieces < prix {
            return Err(format!("Il te faut {prix} pieces (tu en as {})", self.commandant.pieces));
        }
        self.commandant.pieces -= prix;
        self.commandant.coffres_achetes += 1;
        self.ouvrir_coffre();
        Ok(prix)
    }

    /// Recycle l'objet n de l'inventaire en pieces orange.
    pub fn recycler(&mut self, n: usize) -> Option<u32> {
        let cfg = self.cfg.coffres.clone();
        self.commandant.recycler(n, &cfg)
    }

    /// Recycle les objets qui ne battent pas ceux portes : (objets, pieces).
    pub fn recycler_en_trop(&mut self) -> (u32, u32) {
        let cfg = self.cfg.coffres.clone();
        self.commandant.recycler_en_trop(&cfg)
    }

    // ------------------------------------------------------------- armees

    /// Le joueur envoie une partie des soldats d'une de ses villes vers une autre ville.
    pub fn envoyer(&mut self, depart: usize, cible: usize, fraction: f64) -> Result<(), String> {
        if self.villes[depart].proprio != Proprio::Joueur {
            return Err("Ce n'est pas ta ville".into());
        }
        let n = (self.villes[depart].soldats * fraction).floor();
        self.lancer(depart, cible, n)
    }

    /// Lance `n` soldats de `depart` vers `cible` (pour le joueur comme pour l'IA).
    pub(crate) fn lancer(&mut self, depart: usize, cible: usize, n: f64) -> Result<(), String> {
        if depart == cible {
            return Err("Meme ville".into());
        }
        let proprio = self.villes[depart].proprio;
        if proprio == Proprio::Neutre {
            return Err("Ville neutre".into());
        }
        let n = n.floor().min(self.villes[depart].soldats.floor());
        if n < 1.0 {
            return Err("Pas assez de soldats".into());
        }
        let erreur = self.echelle.sans_chemin();
        let chemin = self.chemin(depart, cible).ok_or(erreur)?;
        let (bonus_degats, sec_par_case) = match proprio {
            Proprio::Joueur => (self.bonus_degats(), self.sec_par_case()),
            _ => (0.0, self.cfg.jeu.secondes_par_case),
        };
        self.villes[depart].soldats -= n;
        self.armees.push(Armee { proprio, soldats: n, depart, cible, chemin, temps: 0.0, bonus_degats, sec_par_case });
        if proprio == Proprio::Joueur {
            self.evenements.push(Evenement::Envoi);
        }
        Ok(())
    }

    /// Regroupement : toutes les villes du joueur envoient 100% de leurs soldats vers `cible`.
    /// Renvoie (nombre d'armees envoyees, soldats envoyes).
    pub fn regrouper(&mut self, cible: usize) -> Result<(usize, f64), String> {
        if self.villes[cible].proprio != Proprio::Joueur {
            return Err("Le regroupement se fait sur une de tes villes".into());
        }
        let mut n = 0;
        let mut total = 0.0;
        for i in 0..self.villes.len() {
            if i == cible || self.villes[i].proprio != Proprio::Joueur {
                continue;
            }
            let s = self.villes[i].soldats.floor();
            if self.envoyer(i, cible, 1.0).is_ok() {
                n += 1;
                total += s;
            }
        }
        if n == 0 {
            return Err("Aucune autre ville avec des soldats".into());
        }
        Ok((n, total))
    }

    /// Chemin d'une ville a une autre : contourne l'ocean, les montagnes ET les autres villes
    /// (une ville occupe tout son hexagone, on ne peut pas la traverser).
    pub fn chemin(&self, depart: usize, cible: usize) -> Option<Vec<Case>> {
        // ile et continent : on marche sur la terre, vers n'importe quel lieu
        let sur_terre = matches!(self.echelle, Echelle::Ile | Echelle::Continent);
        if let (false, Some(a)) = (sur_terre, &self.liaisons) {
            return a.chemin(&self.villes, depart, cible);
        }
        let villes: Vec<Case> = self.villes.iter().map(|v| v.case).collect();
        chemin_entre(&self.carte, &villes, depart, cible)
    }

    // -------------------------------------------------------- ameliorations

    /// Index de l'echelle (0 = ile) pour les tableaux « par echelle » de la config.
    fn idx_echelle(&self) -> usize {
        self.echelle.numero() as usize - 1
    }

    /// Niveau max des villes a cette echelle (ile 10, archipel 15, continent 25,
    /// systeme 50, secteur 75, galaxie 100), pour toi comme pour les IA.
    pub fn niveau_max(&self, p: Proprio) -> u32 {
        if p == Proprio::Neutre {
            return 0;
        }
        // toi : 100 a toutes les echelles ; les IA : un plafond qui monte a chaque echelle
        if p == Proprio::Joueur {
            return self.cfg.jeu.niveau_max_joueur.min(self.cfg.niveau_max());
        }
        let t = &self.cfg.jeu.niveau_max_ia_par_echelle;
        t.get(self.idx_echelle()).or(t.last()).copied().unwrap_or(10).min(self.cfg.niveau_max())
    }

    /// Niveau max d'une ville precise : la capitale du boss monte plus haut (125).
    pub fn niveau_max_ville(&self, i: usize) -> u32 {
        let p = self.villes[i].proprio;
        if self.noyau_boss == Some(i) && p.est_ia() {
            return self.cfg.jeu.niveau_max_boss.min(self.cfg.niveau_max());
        }
        self.niveau_max(p)
    }

    /// Armees max d'une IA en route en meme temps, a cette echelle.
    pub fn attaques_max_ia(&self) -> usize {
        let t = &self.cfg.ia.attaques_max_par_echelle;
        t.get(self.idx_echelle()).or(t.last()).copied().unwrap_or(1).max(1)
    }

    /// Cout pour passer au niveau suivant (None si niveau max).
    pub fn cout_amelioration(&self, ville: usize) -> Option<f64> {
        let v = &self.villes[ville];
        if v.level >= self.niveau_max_ville(ville) {
            return None;
        }
        let k = if v.proprio.est_ia() { self.cfg.ia.cout_or_ia.max(0.01) } else { 1.0 };
        Some(self.cfg.niveau(v.level + 1).min_gold_update * self.mult * k)
    }

    /// Ameliore une ville avec l'or de son proprietaire.
    fn ameliorer_sans_rapport(&mut self, ville: usize) -> Result<f64, String> {
        let cout = self.cout_amelioration(ville).ok_or("Niveau max atteint")?;
        let or = match self.villes[ville].proprio {
            Proprio::Joueur => &mut self.or,
            Proprio::Ia(id) => &mut self.or_ia[id],
            Proprio::Neutre => return Err("Ville neutre".into()),
        };
        if *or < cout {
            return Err(format!("Il faut {} or", cout as i64));
        }
        *or -= cout;
        self.villes[ville].level += 1;
        if self.villes[ville].proprio == Proprio::Joueur {
            self.evenements.push(Evenement::Amelioration);
        }
        Ok(cout)
    }

    pub fn ameliorer(&mut self, ville: usize) -> Result<(), String> {
        if self.villes[ville].proprio != Proprio::Joueur {
            return Err("Ce n'est pas ta ville".into());
        }
        let cout = self.ameliorer_sans_rapport(ville)?;
        let v = &self.villes[ville];
        let txt = format!("{} passe niveau {} (-{} or)", v.nom, v.level, if cout < 10.0 { format!("{cout:.2}") } else { format!("{}", cout.ceil() as i64) });
        self.rapport(txt, Ton::Info);
        Ok(())
    }

    /// Ameliore toujours la ville la moins chere d'un proprietaire tant que l'or suffit.
    /// Sert a l'auto level up du joueur et a l'IA.
    pub(crate) fn ameliorer_tout(&mut self, p: Proprio) -> usize {
        let mut n = 0;
        loop {
            let or = match p {
                Proprio::Joueur => self.or,
                Proprio::Ia(id) => self.or_ia[id],
                Proprio::Neutre => return n,
            };
            let moins_chere = (0..self.villes.len())
                .filter(|&i| self.villes[i].proprio == p)
                .filter_map(|i| self.cout_amelioration(i).map(|c| (i, c)))
                .min_by(|a, b| a.1.total_cmp(&b.1));
            match moins_chere {
                Some((i, c)) if c <= or => {
                    let _ = self.ameliorer_sans_rapport(i);
                    n += 1;
                }
                _ => return n,
            }
        }
    }

    // ------------------------------------------------------------- infos

    pub fn nb_villes(&self, p: Proprio) -> usize {
        self.villes.iter().filter(|v| v.proprio == p).count()
    }

    pub fn nb_villes_joueur(&self) -> usize {
        self.nb_villes(Proprio::Joueur)
    }

    pub fn prod_totale(&self) -> (f64, f64) {
        let b = 1.0 + self.bonus_revenus();
        let (u, g) = self
            .villes
            .iter()
            .filter(|v| v.proprio == Proprio::Joueur)
            .map(|v| {
                let s = self.cfg.niveau(v.level);
                (s.prod_unite, s.prod_gold)
            })
            .fold((0.0, 0.0), |(a, b), (c, d)| (a + c, b + d));
        (u * b * self.mult, g * b * self.mult)
    }

    /// Quand tu tiens `capitulation_pct` % des lieux, tous les autres se rendent (sans perdre de niveau)
    /// et les armees ennemies en route rentrent chez elles. Evite la longue fin sans enjeu.
    pub fn verifier_capitulation(&mut self) {
        // galaxie : pas de capitulation a 80 %, il faut prendre le noyau du boss
        if self.noyau_boss.is_some() {
            self.verifier_noyau();
            return;
        }
        let pct = self.cfg.jeu.capitulation_pct;
        if pct <= 0.0 || self.villes.is_empty() || self.gagne() {
            return;
        }
        let a_toi = self.nb_villes_joueur() as f64;
        if a_toi * 100.0 < pct * self.villes.len() as f64 {
            return;
        }
        for v in &mut self.villes {
            v.proprio = Proprio::Joueur;
        }
        self.armees.retain(|a| a.proprio == Proprio::Joueur);
        self.capitulation_a = Some(self.temps_total);
        self.evenements.push(Evenement::Capitulation);
    }

    pub fn gagne(&self) -> bool {
        self.villes.iter().all(|v| v.proprio == Proprio::Joueur)
    }

    pub fn perdu(&self) -> bool {
        self.nb_villes_joueur() == 0 && !self.armees.iter().any(|a| a.proprio == Proprio::Joueur)
    }
}

pub fn chemin_entre(carte: &Carte, villes: &[Case], depart: usize, cible: usize) -> Option<Vec<Case>> {
    let (a, b) = (villes[depart], villes[cible]);
    carte.chemin(a, b, |c| c != a && c != b && villes.contains(&c))
}

/// Vrai si chaque ville peut atteindre toutes les autres sans traverser de ville.
fn toutes_reliees(carte: &Carte, villes: &[Case]) -> bool {
    (1..villes.len()).all(|i| chemin_entre(carte, villes, 0, i).is_some())
        && (1..villes.len()).all(|i| chemin_entre(carte, villes, i, 0).is_some())
}

/// Place les villes au hasard sur les plaines, en respectant une distance minimale.
/// La ville 0 (capitale du joueur) est placee en premier.
pub(crate) fn placer_villes(carte: &Carte, n: usize, dist_min: i32, alea: &mut Alea) -> Option<Vec<Case>> {
    let mut plaines: Vec<Case> = carte.toutes_les_cases().filter(|c| carte.est_plaine(*c)).collect();
    for _ in 0..20 {
        alea.melanger(&mut plaines);
        let mut choisies: Vec<Case> = Vec::with_capacity(n);
        for &c in &plaines {
            if choisies.iter().all(|o| o.distance(c) >= dist_min) {
                choisies.push(c);
                if choisies.len() == n {
                    return Some(choisies);
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jeu_test() -> Jeu {
        let (mut cfg, _) = Config::charger();
        cfg.carte.seed = 42;
        Jeu::nouveau(cfg, 1)
    }

    const IA0: Proprio = Proprio::Ia(0);

    fn armee(cible: usize, soldats: f64, bonus: f64) -> Armee {
        Armee { proprio: Proprio::Joueur, soldats, depart: 0, cible, chemin: vec![], temps: 0.0, bonus_degats: bonus, sec_par_case: 3.0 }
    }

    #[test]
    fn generation_ok() {
        let j = jeu_test();
        assert_eq!(j.villes.len(), 25);
        assert_eq!(j.nb_villes(Proprio::Joueur), 1);
        assert_eq!(j.nb_villes(IA0), 1);
        assert_eq!(j.nb_villes(Proprio::Neutre), 23);
        assert_eq!(j.or, 0.0, "on part sans or");
        assert_eq!(j.villes[0].soldats, 2500.0);
        for v in j.villes.iter().filter(|v| v.proprio == Proprio::Neutre) {
            assert_eq!(v.level, 1);
            assert_eq!(v.soldats, 1000.0);
            assert!(j.carte.est_plaine(v.case));
        }
        // l'IA est la ville la plus eloignee du joueur
        let d = j.villes[0].case.distance(j.villes[1].case);
        assert!(j.villes.iter().all(|v| j.villes[0].case.distance(v.case) <= d));
    }

    #[test]
    fn generation_plusieurs_seeds() {
        for seed in 1..60 {
            let (mut cfg, _) = Config::charger();
            cfg.carte.seed = seed;
            let j = Jeu::nouveau(cfg, CHOIX_IA[(seed % 4) as usize]);
            assert_eq!(j.villes.len(), 25);
            assert!(toutes_reliees(&j.carte, &j.villes.iter().map(|v| v.case).collect::<Vec<_>>()));
        }
    }

    #[test]
    fn chemins_evitent_ocean_montagnes_villes() {
        let j = jeu_test();
        let cases: Vec<Case> = j.villes.iter().map(|v| v.case).collect();
        let montagnes = j.carte.toutes_les_cases().filter(|c| j.carte.terrain(*c) == crate::carte::Terrain::Montagne).count();
        assert!(montagnes > 0, "il doit y avoir des montagnes");
        for i in 1..j.villes.len() {
            let ch = j.chemin(0, i).expect("ile connexe");
            assert!(ch.iter().all(|c| j.carte.terrain(*c) == crate::carte::Terrain::Plaine));
            assert!(ch[1..ch.len() - 1].iter().all(|c| !cases.contains(c)));
            for w in ch.windows(2) {
                assert_eq!(w[0].distance(w[1]), 1);
            }
        }
    }

    #[test]
    fn chaque_ville_a_sa_region() {
        let j = jeu_test();
        for (i, v) in j.villes.iter().enumerate() {
            assert_eq!(j.region_de(v.case), Some(i), "la case de la ville est dans sa region");
        }
        // toute la terre est rattachee a une ville, l'ocean a aucune
        for c in j.carte.toutes_les_cases() {
            let terre = j.carte.terrain(c) != crate::carte::Terrain::Ocean;
            assert_eq!(j.region_de(c).is_some(), terre);
        }
    }

    #[test]
    fn egalite_victoire_defense() {
        let mut j = jeu_test();
        j.villes[2].soldats = 100.0; // niveau 1 : +1% -> defense 101
        j.resoudre_arrivee(armee(2, 101.0, 0.0));
        assert_eq!(j.villes[2].proprio, Proprio::Neutre);
        assert!(j.villes[2].soldats.abs() < 1e-9);
    }

    #[test]
    fn rempart_bonus_pourcent() {
        let mut j = jeu_test();
        j.villes[2].level = 10; // rempart +10%
        j.villes[2].soldats = 1000.0; // defend comme 1100
        j.resoudre_arrivee(armee(2, 1100.0, 0.0));
        assert_eq!(j.villes[2].proprio, Proprio::Neutre, "egalite -> defense");
        assert_eq!(j.villes[2].level, 10, "attaque repoussee : la ville garde son niveau");
        j.villes[2].level = 10;
        j.villes[2].soldats = 1000.0;
        j.resoudre_arrivee(armee(2, 1200.0, 0.0));
        assert_eq!(j.villes[2].proprio, Proprio::Joueur);
        assert!((j.villes[2].soldats - 100.0).abs() < 1e-9);
        assert_eq!(j.villes[2].level, 7, "ville prise : -3 niveaux aussi");
    }

    #[test]
    fn capture_fait_perdre_3_niveaux_min_1() {
        let mut j = jeu_test();
        j.villes[2].level = 2;
        j.villes[2].soldats = 10.0;
        j.resoudre_arrivee(armee(2, 1000.0, 0.0));
        assert_eq!(j.villes[2].proprio, Proprio::Joueur);
        assert_eq!(j.villes[2].level, 1, "jamais sous le niveau 1");
        // IA contre IA : la ville capturee perd aussi 3 niveaux
        let mut j = Jeu::nouveau(j.cfg.clone(), 3);
        j.villes[2].proprio = Proprio::Ia(1);
        j.villes[2].level = 8;
        j.villes[2].soldats = 10.0;
        let mut a = armee(2, 1000.0, 0.0);
        a.proprio = Proprio::Ia(0);
        j.resoudre_arrivee(a);
        assert_eq!((j.villes[2].proprio, j.villes[2].level), (Proprio::Ia(0), 5));
        // un renfort n'abime pas la ville
        j.villes[0].level = 9;
        j.resoudre_arrivee(armee(0, 10.0, 0.0));
        assert_eq!(j.villes[0].level, 9);
    }

    #[test]
    fn trois_secondes_par_case() {
        let mut j = jeu_test();
        j.nb_ia = 0; // pas d IA pendant ce test
        let cible = (2..j.villes.len()).min_by_key(|&i| j.villes[0].case.distance(j.villes[i].case)).unwrap();
        j.envoyer(0, cible, 0.5).unwrap();
        let cases = j.armees[0].chemin.len() - 1;
        let ticks = (cases as f64 * 3.0 * 64.0).ceil() as usize;
        for _ in 0..ticks - 1 {
            j.tick();
        }
        assert_eq!(j.armees.len(), 1, "pas encore arrivee");
        j.tick();
        j.tick();
        assert!(j.armees.is_empty(), "arrivee apres {cases} cases x 3 s");
    }

    #[test]
    fn a_80_pourcent_les_autres_capitulent() {
        let mut j = jeu_test();
        let n = j.villes.len();
        let seuil = (n * 80).div_ceil(100);
        // juste sous le seuil : rien ne se passe
        for i in 0..n {
            j.villes[i].proprio = if i < seuil - 1 { Proprio::Joueur } else { Proprio::Neutre };
        }
        j.villes[n - 1].proprio = Proprio::Ia(0);
        let niveau = j.villes[n - 1].level;
        j.verifier_capitulation();
        assert!(!j.gagne() && j.capitulation_a.is_none());
        // au seuil : tout se rend, sans perte de niveau
        j.villes[seuil - 1].proprio = Proprio::Joueur;
        j.verifier_capitulation();
        assert!(j.gagne());
        assert!(j.capitulation_a.is_some());
        assert_eq!(j.villes[n - 1].level, niveau, "une capitulation ne coute pas de niveau");
        assert!(j.evenements.contains(&Evenement::Capitulation));
    }

    #[test]
    fn xp_un_par_soldat_mort_des_deux_camps() {
        let mut j = jeu_test();
        j.cfg.commandant.xp_base = 1e12; // pas de passage de niveau pendant le test
        let armee = |proprio, soldats, cible| Armee { proprio, soldats, depart: 0, cible, chemin: vec![], temps: 0.0, bonus_degats: 0.0, sec_par_case: 3.0 };
        // ta ville niveau 1 (rempart +1 %) : 1000 soldats ; l'IA attaque avec 600 -> repoussee
        let tienne = 0;
        j.villes[tienne].level = 1;
        j.villes[tienne].soldats = 1000.0;
        let ia = j.villes.iter().position(|v| v.proprio == Proprio::Ia(0)).unwrap();
        j.resoudre_arrivee(armee(Proprio::Ia(0), 600.0, tienne));
        let morts_def = 1000.0 - j.villes[tienne].soldats;
        assert!((j.commandant.xp - (600.0 + morts_def)).abs() < 1e-6, "600 attaquants + {morts_def} des tiens");
        // un combat IA contre neutre ne te rapporte rien
        let xp = j.commandant.xp;
        let neutre = j.villes.iter().position(|v| v.proprio == Proprio::Neutre).unwrap();
        j.resoudre_arrivee(armee(Proprio::Ia(0), 500.0, neutre));
        assert_eq!(j.commandant.xp, xp);
        // tu prends une ville de l'IA : ses defenseurs ET tes pertes comptent
        j.villes[ia].level = 1;
        j.villes[ia].soldats = 1000.0;
        j.resoudre_arrivee(armee(Proprio::Joueur, 3000.0, ia));
        let pertes = 3000.0 - j.villes[ia].soldats;
        assert!((j.commandant.xp - xp - (1000.0 + pertes)).abs() < 1e-6);
    }

    #[test]
    fn xp_exponentielle_et_points() {
        let mut j = jeu_test();
        assert_eq!(j.xp_requise(), 100.0);
        assert!(j.depenser_point(Stat::Attaque).is_err(), "pas de point au depart");
        j.gagner_xp(99.0);
        assert_eq!(j.commandant.points, 0);
        j.gagner_xp(1.0);
        assert_eq!((j.commandant.niveau, j.commandant.points), (1, 1));
        assert_eq!(j.xp_requise(), 150.0); // exponentiel : 100, 150, 225...
        j.gagner_xp(150.0 + 225.0);
        assert_eq!(j.commandant.points, 3);
        j.depenser_point(Stat::Attaque).unwrap();
        j.depenser_point(Stat::Vitesse).unwrap();
        j.depenser_point(Stat::Revenus).unwrap();
        assert_eq!((j.stat(Stat::Attaque), j.stat(Stat::Vitesse), j.stat(Stat::Revenus)), (5, 5, 5));
        assert_eq!(j.points_max(), 80, "7 stats : 6 x 10 points + 20 pour la chance");
        // plafond 50 % par stat
        j.commandant.points = 20;
        for _ in 0..9 {
            j.depenser_point(Stat::Attaque).unwrap();
        }
        assert_eq!(j.stat(Stat::Attaque), 50);
        assert!(j.depenser_point(Stat::Attaque).is_err());
    }

    #[test]
    fn bonus_degats_et_vitesse() {
        let mut j = jeu_test();
        j.commandant.points_places[Stat::Vitesse.index()] = 4; // +20 %
        assert!((j.sec_par_case() - 2.5).abs() < 1e-9); // 3 s / 1.2
        // degats +30% : 1000 soldats frappent comme 1300 contre 1100
        j.villes[2].level = 10;
        j.villes[2].soldats = 1000.0;
        j.resoudre_arrivee(armee(2, 1000.0, 0.3));
        assert_eq!(j.villes[2].proprio, Proprio::Joueur);
        assert!((j.villes[2].soldats - 200.0 / 1.3).abs() < 1e-9);
        assert!(j.commandant.niveau >= 1, "la conquete donne de l'XP");
    }

    #[test]
    fn equipement_s_ajoute_aux_stats() {
        use crate::commandant::{Emplacement, Rarete};
        let mut j = jeu_test();
        j.commandant.points_places[Stat::Attaque.index()] = 10; // +50 %
        j.commandant.ranger(Objet { emplacement: Emplacement::Arme, rarete: Rarete::Rouge }); // +65 %
        assert!((j.bonus_degats() - 1.15).abs() < 1e-9, "50 + 65 = +115 %");
        j.commandant.ranger(Objet { emplacement: Emplacement::Bottes, rarete: Rarete::Noir }); // +100 %
        assert!((j.sec_par_case() - 1.5).abs() < 1e-9);
        j.commandant.ranger(Objet { emplacement: Emplacement::Pantalon, rarete: Rarete::Blanc });
        assert!((j.bonus_revenus() - 0.05).abs() < 1e-9);
        // casque : +45 % d'XP
        j.commandant.ranger(Objet { emplacement: Emplacement::Casque, rarete: Rarete::Violet });
        j.cfg.commandant.xp_base = 1e12;
        j.gagner_xp(100.0);
        assert!((j.commandant.xp - 145.0).abs() < 1e-9);
    }

    #[test]
    fn defense_et_recuperation() {
        let mut j = jeu_test();
        j.cfg.commandant.xp_base = 1e12;
        let armee = |proprio, soldats, cible| Armee { proprio, soldats, depart: 0, cible, chemin: vec![], temps: 0.0, bonus_degats: 0.0, sec_par_case: 3.0 };
        // ta ville (niveau 1, rempart +1 %) avec +50 % de defense : 1000 soldats tiennent face a 1400
        let tienne = 0;
        j.villes[tienne].level = 1;
        j.villes[tienne].soldats = 1000.0;
        j.commandant.points_places[Stat::Defense.index()] = 10;
        assert!((j.defense_de(tienne) - 1000.0 * 1.01 * 1.5).abs() < 1e-6);
        j.resoudre_arrivee(armee(Proprio::Ia(0), 1400.0, tienne));
        assert_eq!(j.villes[tienne].proprio, Proprio::Joueur, "sans le bonus, 1400 > 1010 aurait pris la ville");
        // recuperation 50 % : la moitie de tes morts revient a ta capitale
        j.commandant.points_places[Stat::Recuperation.index()] = 10;
        let cible = j.villes.iter().position(|v| v.proprio == Proprio::Neutre).unwrap();
        j.villes[cible].level = 1;
        j.villes[cible].soldats = 5000.0;
        let avant = j.villes[0].soldats;
        j.resoudre_arrivee(armee(Proprio::Joueur, 1000.0, cible)); // armee detruite : 1000 morts
        assert!((j.villes[0].soldats - avant - 500.0).abs() < 1e-6, "500 reviennent a la capitale");
        assert!((j.commandant.recuperes - 500.0).abs() < 1e-6);
        // stat XP : 1 + 3 points = 4 XP par soldat mort
        j.commandant.points_places[Stat::Xp.index()] = 3;
        assert_eq!(j.xp_par_soldat(), 4.0);
    }

    #[test]
    fn coffre_apparait_et_s_ouvre_a_la_prise() {
        let mut j = jeu_test();
        j.cfg.coffres.intervalle_s = 1.0;
        j.cfg.ia.active = false;
        for _ in 0..(2 * j.cfg.jeu.ticks_par_seconde) {
            j.tick();
        }
        let i = j.coffre.expect("un coffre apres 1 s");
        assert_ne!(j.villes[i].proprio, Proprio::Joueur);
        j.villes[i].proprio = Proprio::Joueur;
        j.tick();
        assert!(j.coffre.is_none());
        assert_eq!(j.commandant.coffres_ouverts, 1);
        assert_eq!(j.coffres_a_montrer.len(), 1);
        assert_eq!(j.coffres_a_montrer[0].len(), 1, "1 ligne sans chance max");
        assert!(j.commandant.equipement.iter().flatten().count() == 1, "premier objet equipe");
        // chance 100 : 3 objets
        j.commandant.points_places[Stat::Chance.index()] = 20;
        j.ouvrir_coffre();
        assert_eq!(j.coffres_a_montrer[1].len(), 3);
        assert!(j.coffres_a_montrer[1].iter().all(|(o, _)| o.rarete >= crate::commandant::Rarete::Jaune));
    }

    #[test]
    fn acheter_un_coffre_avec_les_pieces() {
        let mut j = jeu_test();
        assert_eq!(j.prix_coffre(), 10);
        assert!(j.acheter_coffre().is_err(), "0 piece");
        j.commandant.pieces = 9;
        assert!(j.acheter_coffre().is_err(), "9 < 10");
        j.commandant.pieces = 30;
        assert_eq!(j.acheter_coffre(), Ok(10));
        assert_eq!(j.prix_coffre(), 13, "le prix monte");
        assert_eq!(j.acheter_coffre(), Ok(13));
        assert_eq!(j.commandant.pieces, 7);
        assert_eq!((j.commandant.coffres_achetes, j.commandant.coffres_ouverts), (2, 2));
        assert_eq!(j.coffres_a_montrer.len(), 2, "chaque coffre achete s'ouvre avec l'animation");
        assert!(!j.evenements.contains(&Evenement::Coffre), "pas de son de capture pour un coffre achete");
        // recycler tout ce qui est en trop rapporte des pieces
        let avant = j.commandant.pieces;
        let n = j.commandant.en_trop().len() as u32;
        let (r, g) = j.recycler_en_trop();
        assert_eq!(r, n);
        assert_eq!(j.commandant.pieces, avant + g);
        assert!(j.commandant.en_trop().is_empty());
    }

    #[test]
    fn regroupement() {
        let mut j = jeu_test();
        j.villes[2].proprio = Proprio::Joueur;
        j.villes[2].soldats = 500.0;
        j.villes[3].proprio = Proprio::Joueur;
        j.villes[3].soldats = 300.0;
        let (n, total) = j.regrouper(0).unwrap();
        assert_eq!((n, total), (2, 800.0));
        assert!(j.villes[2].soldats < 1.0 && j.villes[3].soldats < 1.0);
        assert!(j.armees.iter().all(|a| a.cible == 0));
    }

    #[test]
    fn amelioration_et_plafonds() {
        let mut j = jeu_test();
        assert_eq!(j.or, 0.0, "tu pars sans or : ta capitale monte avec ce qu'elle produit");
        assert!(j.ameliorer(0).is_err(), "pas d'or, pas d'amelioration");
        j.or = 100.0;
        let c2 = j.cfg.niveau(2).min_gold_update;
        j.ameliorer(0).unwrap();
        assert_eq!(j.villes[0].level, 2);
        assert!((j.or - (100.0 - c2)).abs() < 1e-9);
        // ile : niveau 100 max pour toi, 10 pour l'IA
        j.or = 1e7;
        j.auto_level = true;
        j.nb_ia = 0; // pas d IA pendant ce test
        j.tick();
        assert_eq!(j.villes[0].level, 100);
        assert!(j.cout_amelioration(0).is_none());
        j.or_ia[0] = 1e6;
        j.ameliorer_tout(IA0);
        assert_eq!(j.villes[1].level, 10);
    }

    /// Coalition : quand tu menes, l'IA attaque tes lieux avant la ville neutre la plus proche.
    #[test]
    fn coalition_quand_tu_menes() {
        for coalition in [true, false] {
            let mut j = jeu_test();
            j.cfg.ia.coalition = coalition;
            let cap = j.ia_capitales[0];
            let c = j.villes[cap].case;
            let mut neutres: Vec<usize> = (0..j.villes.len()).filter(|&i| j.villes[i].proprio == Proprio::Neutre).collect();
            neutres.sort_by_key(|&i| c.distance(j.villes[i].case));
            let proche = neutres[0];
            // toi : ta capitale + 2 lieux loin de l'IA (3 contre 1 : tu menes)
            for &i in &neutres[neutres.len() - 2..] {
                j.villes[i].proprio = Proprio::Joueur;
                j.villes[i].soldats = 0.0;
            }
            j.villes[proche].soldats = 0.0;
            j.villes[cap].soldats = 1e6;
            assert!(j.joueur_en_tete());
            j.ia_penser();
            let cible = j.armees.iter().find(|a| a.proprio == IA0).map(|a| a.cible).expect("l'IA attaque");
            if coalition {
                assert_eq!(j.villes[cible].proprio, Proprio::Joueur, "coalition : c'est toi qu'elle vise");
            } else {
                assert_eq!(cible, proche, "sans coalition : la ville la plus proche de sa capitale");
            }
        }
    }

    /// L'IA depense son or a partir de l'archipel seulement (sur l'ile : son niveau gratuit, rien d'autre).
    #[test]
    fn ia_depense_son_or_a_partir_de_l_archipel() {
        let mut j = jeu_test();
        let cap = j.ia_capitales[0];
        assert_eq!(j.or_ia[0], 0.0, "l'IA part sans or, comme toi");
        j.or_ia[0] = 1e9;
        j.ia_penser();
        assert_eq!(j.villes[cap].level, 1, "ile : pas d'achat de niveaux");
        j.echelle = Echelle::Archipel;
        j.ia_penser();
        assert_eq!(j.villes[cap].level, 15, "archipel : elle achete jusqu'a son plafond (15)");
    }

    /// Une ville seule, sans or au depart : 1 -> 10 en 5 s, puis 5 s, 7 s, 8 s... par niveau.
    #[test]
    fn une_ville_seule_suit_le_rythme_des_niveaux() {
        let a = crate::config::AmeliorationConfig::default();
        let attendu: Vec<f64> = (1..=24).map(|l| a.duree(l)).collect();
        assert!((attendu[..9].iter().sum::<f64>() - 5.0).abs() < 1e-9, "1 -> 10 en 5 s");
        assert!((attendu[8] / attendu[7] - 2.0).abs() < 1e-9, "chaque niveau 2x plus long jusqu'a 10");
        assert_eq!((attendu[9], attendu[10], attendu[11], attendu[23]), (5.0, 7.0, 8.0, 20.0), "10->11 5 s, 11->12 7 s, 12->13 8 s, 24->25 20 s");
        assert!((a.duree(99) - 95.0).abs() < 1e-9);

        // en vrai, dans le moteur : ta capitale seule, l'auto level up, et on chronometre
        let mut j = jeu_test();
        j.nb_ia = 0;
        for v in j.villes.iter_mut().skip(1) {
            v.proprio = Proprio::Neutre;
        }
        j.or = 0.0;
        j.auto_level = true;
        let mut quand = vec![0.0f64; 26];
        let dt = 1.0 / j.cfg.jeu.ticks_par_seconde as f64;
        let mut t = 0.0;
        while j.villes[0].level < 25 && t < 400.0 {
            j.tick();
            t += dt;
            let l = j.villes[0].level as usize;
            if quand[l] == 0.0 {
                quand[l] = t;
            }
        }
        assert!((quand[10] - 5.0).abs() < 0.1, "niveau 10 a {:.2} s", quand[10]);
        assert!((quand[11] - quand[10] - 5.0).abs() < 0.05, "10 -> 11 : {:.2} s", quand[11] - quand[10]);
        assert!((quand[12] - quand[11] - 7.0).abs() < 0.05, "11 -> 12 : {:.2} s", quand[12] - quand[11]);
        assert!((quand[13] - quand[12] - 8.0).abs() < 0.05, "12 -> 13 : {:.2} s", quand[13] - quand[12]);
        assert!((quand[25] - 199.0).abs() < 0.5, "niveau 25 a {:.1} s", quand[25]);
    }

    #[test]
    fn plafonds_par_echelle_et_niveaux_jusqu_a_125() {
        let mut j = jeu_test();
        let attendu = [(Echelle::Ile, 10, 1), (Echelle::Archipel, 15, 1), (Echelle::Continent, 25, 2), (Echelle::Systeme, 50, 2), (Echelle::Secteur, 75, 2), (Echelle::Galaxie, 100, 3)];
        for (e, niv, att) in attendu {
            j.echelle = e;
            assert_eq!(j.niveau_max(Proprio::Joueur), 100, "{e:?} : toi, 100 partout");
            assert_eq!(j.niveau_max(IA0), niv, "{e:?}");
            assert_eq!(j.attaques_max_ia(), att, "{e:?}");
        }
        // le noyau du boss monte jusqu'a 125
        j.noyau_boss = Some(1);
        assert_eq!(j.niveau_max_ville(1), 125);
        assert_eq!(j.niveau_max_ville(0), 100, "ta ville reste a 100");
        // la table des niveaux continue la suite toute seule
        assert_eq!(j.cfg.niveau_max(), 125);
        let n100 = j.cfg.niveau(100);
        assert_eq!((n100.prod_unite, n100.rempart, n100.soldats_neutre), (100.0, 100.0, 100_000.0));
        // cout du niveau 100 = 95 s (99 -> 100) x 99 or/s
        assert!((n100.min_gold_update - 95.0 * 99.0).abs() < 1e-6, "{}", n100.min_gold_update);
        assert_eq!(j.cfg.niveau(125).prod_unite, 125.0);
    }

    #[test]
    fn ia_max_1_attaque_sur_l_ile_et_priorite_capitale() {
        let mut j = jeu_test();
        let cap = j.villes[1].case;
        let mut premiere: Option<usize> = None;
        for _ in 0..(64 * 600) {
            j.tick();
            let n = j.armees.iter().filter(|a| a.proprio == IA0).count();
            assert!(n <= 1, "ile : 1 attaque bleue max en meme temps (vu {n})");
            if premiere.is_none() {
                premiere = j.armees.iter().find(|a| a.proprio == IA0).map(|a| a.cible);
            }
        }
        // la 1re cible est la ville la plus proche de la capitale bleue
        let c = premiere.expect("l'IA doit attaquer");
        let d = cap.distance(j.villes[c].case);
        assert!((0..j.villes.len()).filter(|&i| i != 1).all(|i| cap.distance(j.villes[i].case) >= d));
    }

    #[test]
    fn dix_ia_en_ffa() {
        let (mut cfg, _) = Config::charger();
        cfg.carte.seed = 7;
        let mut j = Jeu::nouveau(cfg, 10);
        assert_eq!(j.villes.len(), 25);
        for id in 0..10 {
            assert_eq!(j.nb_villes(Proprio::Ia(id)), 1);
            assert_eq!(j.villes[id + 1].proprio, Proprio::Ia(id));
        }
        let mut ia_contre_ia = false;
        for _ in 0..(64 * 900) {
            j.tick();
            for id in 0..10 {
                let n = j.armees.iter().filter(|a| a.proprio == Proprio::Ia(id)).count();
                assert!(n <= 3, "max 3 attaques par IA");
            }
            ia_contre_ia |= j.armees.iter().any(|a| match (a.proprio, j.villes[a.cible].proprio) {
                (Proprio::Ia(x), Proprio::Ia(y)) => x != y,
                _ => false,
            });
        }
        assert!(ia_contre_ia, "les IA doivent s'attaquer entre elles (FFA)");
        assert!(j.villes.iter().all(|v| !v.proprio.est_ia() || v.level <= 10));
    }

    #[test]
    fn ia_conquiert_et_ameliore() {
        let mut j = jeu_test();
        for _ in 0..(64 * 120) {
            j.tick();
        }
        assert!(j.nb_villes(IA0) > 1, "l'IA doit avoir pris des villes");
        assert!(j.villes.iter().any(|v| v.proprio == IA0 && v.level > 1), "l'IA doit ameliorer");
        assert!(j.villes.iter().filter(|v| v.proprio == IA0).all(|v| v.level <= 10));
    }

    /// Simulation sans joueur actif : `cargo test --release -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn stats_ia_dans_le_temps() {
        let mut j = jeu_test();
        for minute in 1..=10 {
            for _ in 0..(64 * 60) {
                j.tick();
            }
            let niv: u32 = j.villes.iter().filter(|v| v.proprio == IA0).map(|v| v.level).sum();
            println!(
                "{minute:2} min : IA {} villes (niveaux cumules {niv}), joueur {} villes, armees {}",
                j.nb_villes(IA0),
                j.nb_villes(Proprio::Joueur),
                j.armees.len()
            );
        }
    }
}
