//! IA (jusqu'a 4) en chacun pour soi : chaque IA ameliore ses villes des qu'elle a l'or
//! et envahit les villes qu'elle est sure de prendre : neutres, joueur ET autres IA.
//!
//! Limites pour ne pas inonder la carte :
//! - au plus `attaques_max` armees en route en meme temps par IA (3 par defaut) ;
//! - chaque IA vise d'abord les villes les plus proches de SA capitale
//!   (elle s'etend en tache d'huile autour de chez elle).

use crate::jeu::{Jeu, Proprio};

impl Jeu {
    /// Appelee toutes les `reflexion_s` secondes de jeu.
    pub(crate) fn ia_penser(&mut self) {
        for id in 0..self.nb_ia {
            if !self.ia_eliminees[id] {
                self.ia_penser_une(id);
            }
        }
    }

    fn ia_penser_une(&mut self, id: usize) {
        let moi = Proprio::Ia(id);
        // 1. Ameliorer ses villes quand elle peut (la moins chere d'abord, niveau 10 max).
        self.ameliorer_tout(moi);

        // 2. Attaquer, dans la limite des attaques simultanees.
        let max = self.cfg.ia.attaques_max;
        let marge = self.cfg.ia.marge_attaque.max(1.0);
        let reserve = self.cfg.ia.reserve.clamp(0.0, 0.95);
        let capitale = self.villes[self.ia_capitales[id]].case;

        // Cibles (tout ce qui n'est pas a elle), de la plus proche a la plus loin de sa capitale.
        let mut cibles: Vec<usize> = (0..self.villes.len())
            .filter(|&i| self.villes[i].proprio != moi)
            .filter(|&i| !self.armees.iter().any(|a| a.proprio == moi && a.cible == i))
            .collect();
        cibles.sort_by_key(|&i| capitale.distance(self.villes[i].case));

        for dst in cibles {
            let en_cours = self.armees.iter().filter(|a| a.proprio == moi).count();
            if en_cours >= max {
                return;
            }
            let v = &self.villes[dst];
            let defense = v.soldats * self.cfg.niveau(v.level).multiplicateur_defense();
            let besoin = (defense * marge + 20.0).ceil();
            let case_cible = v.case;

            // Sa ville la plus proche de la cible qui a assez de soldats ET un chemin
            // (sur l'archipel, il faut un pont depuis une de ses iles).
            let mut sources: Vec<usize> = (0..self.villes.len())
                .filter(|&i| self.villes[i].proprio == moi)
                .filter(|&i| (self.villes[i].soldats * (1.0 - reserve)).floor() >= besoin)
                .collect();
            sources.sort_by_key(|&i| self.villes[i].case.distance(case_cible));
            for src in sources {
                if self.lancer(src, dst, besoin).is_ok() {
                    break;
                }
            }
            // sinon : pas encore prenable, on passe a la suivante (un peu plus loin)
        }
    }
}
