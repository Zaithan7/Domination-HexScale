//! IA (jusqu'a 4) en chacun pour soi : chaque IA ameliore ses villes des qu'elle a l'or
//! et envahit les villes qu'elle est sure de prendre : neutres, joueur ET autres IA.
//!
//! Taille des attaques (reflechie, jamais au hasard) :
//! - l'IA envoie 10% OU 50% des soldats de la ville qui attaque : la plus petite part qui
//!   bat la defense avec sa marge ; si aucune ne suffit, elle n'attaque pas cette cible ;
//! - une attaque fait au moins 1000 soldats sur l'ile, et sur l'archipel au moins le total
//!   des troupes du joueur a la fin de l'ile (`Jeu::attaque_min_ia`).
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
        let mut fractions: Vec<f64> = self.cfg.ia.fractions.iter().map(|f| f.clamp(0.01, 1.0)).collect();
        fractions.sort_by(|a, b| a.total_cmp(b));
        let minimum = self.attaque_min_ia;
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

            // Ses villes, de la plus proche a la plus loin de la cible.
            // Pour chacune : la plus petite part (10% puis 50%) qui suffit ET fait le minimum.
            // Sur l'archipel, il faut en plus un pont depuis une de ses iles (sinon on essaie la suivante).
            let mut sources: Vec<usize> = (0..self.villes.len()).filter(|&i| self.villes[i].proprio == moi).collect();
            sources.sort_by_key(|&i| self.villes[i].case.distance(case_cible));
            'sources: for src in sources {
                for &f in &fractions {
                    let n = (self.villes[src].soldats * f).floor();
                    if n >= besoin && n >= minimum {
                        if self.lancer(src, dst, n).is_ok() {
                            break 'sources;
                        }
                        continue 'sources; // pas de chemin depuis cette ville
                    }
                }
            }
            // sinon : pas encore prenable, on passe a la suivante (un peu plus loin)
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::config::Config;
    use crate::jeu::{Jeu, Proprio};

    /// IA seule face a une ville neutre proche : on regarde la taille de l'armee envoyee.
    fn duel(soldats_ia: f64) -> Option<f64> {
        let (mut cfg, _) = Config::charger();
        cfg.carte.seed = 42;
        let mut j = Jeu::nouveau(cfg, 1);
        j.villes[1].soldats = soldats_ia;
        j.or_ia[0] = 0.0; // pas d'amelioration pendant le test
        j.ia_penser();
        j.armees.iter().find(|a| a.proprio == Proprio::Ia(0)).map(|a| a.soldats)
    }

    #[test]
    fn ia_envoie_10_ou_50_pourcent_avec_1000_minimum() {
        // neutre : 1000 soldats, +1% rempart, marge 15% -> il faut ~1182
        assert_eq!(duel(20000.0), Some(2000.0), "10% suffit -> 10%");
        assert_eq!(duel(5000.0), Some(2500.0), "10% = 500 trop peu -> 50%");
        assert_eq!(duel(2000.0), None, "50% = 1000 ne bat pas 1010 x 1.15 -> pas d'attaque");
        assert_eq!(duel(12000.0), Some(1200.0), "10% = 1200 : bat la defense et fait le minimum");
    }

    #[test]
    fn ia_attaques_toujours_au_moins_le_minimum() {
        let (mut cfg, _) = Config::charger();
        cfg.carte.seed = 3;
        let mut j = Jeu::nouveau(cfg, 3);
        for _ in 0..(64 * 300) {
            j.tick();
            for a in j.armees.iter().filter(|a| a.proprio != Proprio::Joueur) {
                assert!(a.soldats >= 1000.0, "attaque IA de {} soldats", a.soldats);
            }
        }
    }
}
