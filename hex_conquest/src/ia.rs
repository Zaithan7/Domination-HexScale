//! IA bleue : une faction simple qui ameliore ses villes des qu'elle a l'or
//! et envahit les villes (neutres ou du joueur) qu'elle est sure de prendre.
//!
//! Limites pour ne pas inonder la carte :
//! - au plus `attaques_max` armees bleues en route en meme temps (3 par defaut) ;
//! - elle vise d'abord les villes les plus proches de SA CAPITALE
//!   (elle s'etend en tache d'huile autour de chez elle).

use crate::jeu::{Jeu, Proprio};

impl Jeu {
    /// Appelee toutes les `reflexion_s` secondes de jeu.
    pub(crate) fn ia_penser(&mut self) {
        // 1. Ameliorer ses villes quand elle peut (la moins chere d'abord, niveau 10 max).
        self.ameliorer_tout(Proprio::Ia);

        // 2. Attaquer, dans la limite des attaques simultanees.
        let max = self.cfg.ia.attaques_max;
        let marge = self.cfg.ia.marge_attaque.max(1.0);
        let reserve = self.cfg.ia.reserve.clamp(0.0, 0.95);
        let capitale = self.villes[self.ia_capitale].case;

        // Cibles possibles, de la plus proche a la plus loin de la capitale bleue.
        let mut cibles: Vec<usize> = (0..self.villes.len())
            .filter(|&i| self.villes[i].proprio != Proprio::Ia)
            .filter(|&i| !self.armees.iter().any(|a| a.proprio == Proprio::Ia && a.cible == i))
            .collect();
        cibles.sort_by_key(|&i| capitale.distance(self.villes[i].case));

        for dst in cibles {
            let en_cours = self.armees.iter().filter(|a| a.proprio == Proprio::Ia).count();
            if en_cours >= max {
                return;
            }
            let v = &self.villes[dst];
            let defense = v.soldats * self.cfg.niveau(v.level).multiplicateur_defense();
            let besoin = (defense * marge + 20.0).ceil();
            let case_cible = v.case;

            // Ville bleue la plus proche de la cible qui a assez de soldats.
            let source = (0..self.villes.len())
                .filter(|&i| self.villes[i].proprio == Proprio::Ia)
                .filter(|&i| (self.villes[i].soldats * (1.0 - reserve)).floor() >= besoin)
                .min_by_key(|&i| self.villes[i].case.distance(case_cible));

            match source {
                Some(src) => {
                    let _ = self.lancer(src, dst, besoin);
                }
                // Pas encore prenable : on passe a la suivante (un peu plus loin).
                None => continue,
            }
        }
    }
}
