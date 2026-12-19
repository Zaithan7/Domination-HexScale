//! Reglages choisis dans le menu "Settings", enregistres dans `config/reglages.toml`.
//! Ils remplacent quelques valeurs de `config.toml` au lancement d'une partie.

use serde::{Deserialize, Serialize};

use crate::config::{dossier_config, Config};

pub const TAILLES: [(&str, i32, i32); 3] = [("Petite", 36, 24), ("Moyenne", 46, 32), ("Grande", 58, 40)];
/// Vitesse des IA : (nom, reflexion en s, amelioration d'un niveau toutes les X s).
pub const VITESSES_IA: [(&str, f64, f64); 3] = [("Lente", 3.0, 5.0), ("Normale", 1.5, 3.0), ("Rapide", 0.8, 1.0)];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Reglages {
    pub nb_ia: usize,           // dernier choix dans "Jouer" (1, 3, 5 ou 10)
    #[serde(alias = "villes_neutres")]
    pub villes_total: usize,    // villes sur l'ile au total : 15 a 40
    pub montagnes_pct: u32,     // 0 a 30
    pub taille: usize,          // index dans TAILLES
    pub vitesse_ia: usize,      // index dans VITESSES_IA
    pub attaques_max_ia: usize, // 1 a 6
    pub plein_ecran: bool,      // true = plein ecran, false = fenetre (F11 pour basculer)
    pub couleur_nation: usize,  // couleur du joueur, index dans couleurs::PALETTE (0 = bleu royal)
    pub transparence_nation: u32, // transparence du calque de nation en % (0 a 100, de 10 en 10)
    pub volume: u32,              // volume des sons en % (0 = muet, de 10 en 10)
}

impl Default for Reglages {
    fn default() -> Self {
        Reglages { nb_ia: 10, villes_total: 25, montagnes_pct: 12, taille: 1, vitesse_ia: 0, attaques_max_ia: 3, plein_ecran: false, couleur_nation: 0, transparence_nation: 50, volume: 60 }
    }
}

impl Reglages {
    fn chemin() -> std::path::PathBuf {
        dossier_config().join("reglages.toml")
    }

    pub fn charger() -> Reglages {
        std::fs::read_to_string(Self::chemin())
            .ok()
            .and_then(|t| toml::from_str::<Reglages>(&t).ok())
            .unwrap_or_default()
            .borne()
    }

    pub fn enregistrer(&self) -> Result<(), String> {
        let txt = toml::to_string(self).map_err(|e| e.to_string())?;
        let entete = "# Reglages du menu Settings (ecrit par le jeu)\n";
        if let Some(dossier) = Self::chemin().parent() {
            let _ = std::fs::create_dir_all(dossier);
        }
        std::fs::write(Self::chemin(), format!("{entete}{txt}")).map_err(|e| e.to_string())
    }

    /// Garde chaque valeur dans ses limites.
    pub fn borne(mut self) -> Reglages {
        // seulement 1, 3, 5 ou 10 IA : on prend le choix le plus proche (ex. un ancien 4 -> 5)
        let n = self.nb_ia;
        self.nb_ia = *crate::jeu::CHOIX_IA.iter().min_by_key(|c| (c.abs_diff(n), **c)).unwrap();
        self.villes_total = self.villes_total.clamp(15, 40);
        self.montagnes_pct = self.montagnes_pct.min(30);
        self.taille = self.taille.min(TAILLES.len() - 1);
        self.vitesse_ia = self.vitesse_ia.min(VITESSES_IA.len() - 1);
        self.attaques_max_ia = self.attaques_max_ia.clamp(1, 6);
        self.couleur_nation = self.couleur_nation.min(crate::couleurs::PALETTE.len() - 1);
        self.transparence_nation = (self.transparence_nation.min(100) + 5) / 10 * 10;
        self.volume = (self.volume.min(100) + 5) / 10 * 10;
        self
    }

    /// Opacite du calque de nation (0.0 a 1.0) = 1 - transparence.
    pub fn opacite_nation(&self) -> f32 {
        1.0 - self.transparence_nation.min(100) as f32 / 100.0
    }

    pub fn appliquer(&self, cfg: &mut Config) {
        cfg.jeu.villes_total = self.villes_total;
        cfg.carte.montagnes_pct = self.montagnes_pct as f32;
        let (_, l, h) = TAILLES[self.taille];
        cfg.carte.largeur = l;
        cfg.carte.hauteur = h;
        cfg.ia.reflexion_s = VITESSES_IA[self.vitesse_ia].1;
        cfg.ia.amelioration_s = VITESSES_IA[self.vitesse_ia].2;
        cfg.ia.attaques_max = self.attaques_max_ia;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jeu::Jeu;

    /// Les cas extremes des reglages doivent toujours donner une ile jouable.
    #[test]
    fn reglages_extremes_generent_une_ile() {
        for taille in 0..TAILLES.len() {
            for (villes, montagnes) in [(15, 0), (40, 30), (40, 0), (15, 30)] {
                let r = Reglages { nb_ia: 10, villes_total: villes, montagnes_pct: montagnes, taille, ..Default::default() };
                let (mut cfg, _) = Config::charger();
                cfg.carte.seed = 3;
                r.appliquer(&mut cfg);
                let j = Jeu::nouveau(cfg, 10);
                assert_eq!(j.villes.len(), villes);
            }
        }
    
    }

    #[test]
    fn reglages_relus_identiques() {
        let r = Reglages { plein_ecran: true, nb_ia: 5, villes_total: 30, transparence_nation: 70, ..Default::default() };
        let txt = toml::to_string(&r).unwrap();
        assert_eq!(toml::from_str::<Reglages>(&txt).unwrap(), r);
        // un ancien fichier sans les nouvelles options se charge quand meme
        let vieux: Reglages = toml::from_str("nb_ia = 3\nvilles_neutres = 20").unwrap();
        assert_eq!((vieux.nb_ia, vieux.villes_total, vieux.plein_ecran), (3, 20, false));
        assert_eq!(vieux.transparence_nation, 50, "50 % par defaut");
        let t = |v| Reglages { transparence_nation: v, ..Default::default() }.borne().transparence_nation;
        assert_eq!((t(0), t(44), t(45), t(100), t(250)), (0, 40, 50, 100, 100));
        assert!((Reglages::default().opacite_nation() - 0.5).abs() < 1e-6);
    }

    #[test]
    fn nb_ia_ramene_aux_choix() {
        let b = |n| Reglages { nb_ia: n, ..Default::default() }.borne().nb_ia;
        assert_eq!((b(0), b(1), b(2), b(3), b(4), b(5), b(7), b(8), b(10), b(50)), (1, 1, 1, 3, 3, 5, 5, 10, 10, 10));
    }
}
