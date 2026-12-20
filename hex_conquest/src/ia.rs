//! IA (jusqu'a 10) en chacun pour soi : chaque IA envahit les villes qu'elle est sure de prendre
//! (neutres, joueur ET autres IA), et monte une ville d'un niveau a rythme fixe, sans payer
//! (toutes les 5 s en lente, 3 s en normale, 1 s en rapide).
//!
//! Taille des attaques (reflechie, jamais au hasard) :
//! - l'IA envoie 10% OU 50% des soldats de la ville qui attaque : la plus petite part qui
//!   bat la defense avec sa marge ; si aucune ne suffit, elle n'attaque pas cette cible ;
//! - une attaque fait au moins 1000 soldats sur l'ile, et sur l'archipel au moins le total
//!   des troupes du joueur a la fin de l'ile (`Jeu::attaque_min_ia`).
//!
//! Plus dur depuis le 2026-12-20 :
//! - elle depense aussi son or pour s'ameliorer, comme ton auto level up (`depense_or`) ;
//! - coalition : quand tu tiens le plus de lieux, toutes les IA t'attaquent en premier (`coalition`).
//!
//! Limites pour ne pas inonder la carte :
//! - au plus `attaques_max_par_echelle` armees en route en meme temps par IA (1, 1, 2, 2, 2, 3) ;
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

    /// Toutes les `amelioration_s` secondes (lente 5 s, normale 3 s, rapide 1 s) :
    /// chaque IA monte d'un niveau sa ville la plus basse, SANS payer (elle ne regarde pas son or).
    /// Plafond selon l'echelle (10, 15, 25, 50, 75, 100 ; 125 pour le noyau du boss) ;
    /// a egalite, la ville la plus proche de sa capitale d'abord.
    pub(crate) fn ia_monter_un_niveau(&mut self) {
        for id in 0..self.nb_ia {
            let moi = Proprio::Ia(id);
            let capitale = self.villes[self.ia_capitales[id]].case;
            let ville = (0..self.villes.len())
                .filter(|&i| self.villes[i].proprio == moi && self.villes[i].level < self.niveau_max_ville(i))
                .min_by_key(|&i| (self.villes[i].level, capitale.distance(self.villes[i].case)));
            if let Some(i) = ville {
                self.villes[i].level += 1;
            }
        }
    }

    /// Tu tiens plus de lieux que chaque IA (a egalite, non).
    pub(crate) fn joueur_en_tete(&self) -> bool {
        let toi = self.nb_villes(Proprio::Joueur);
        (0..self.nb_ia).all(|id| self.nb_villes(Proprio::Ia(id)) < toi)
    }

    fn ia_penser_une(&mut self, id: usize) {
        let moi = Proprio::Ia(id);
        // En plus de son niveau gratuit (`ia_monter_un_niveau`), elle depense son or comme toi.
        if self.cfg.ia.depense_or && self.echelle.numero() >= self.cfg.ia.depense_or_des_echelle {
            self.ameliorer_tout(moi);
        }

        // Attaquer, dans la limite des attaques simultanees.
        let max = self.attaques_max_ia();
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
        // Coalition : si tu tiens le plus de lieux, tes lieux passent en premier.
        let coalition = self.cfg.ia.coalition && self.joueur_en_tete();
        cibles.sort_by_key(|&i| (!(coalition && self.villes[i].proprio == Proprio::Joueur), capitale.distance(self.villes[i].case)));

        for dst in cibles {
            let en_cours = self.armees.iter().filter(|a| a.proprio == moi).count();
            if en_cours >= max {
                return;
            }
            let v = &self.villes[dst];
            let defense = self.defense_de(dst);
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
    fn ia_monte_un_niveau_a_rythme_fixe_sans_payer() {
        for (vitesse, periode) in [(0usize, 5.0), (1, 3.0), (2, 1.0)] {
            let (mut cfg, _) = Config::charger();
            cfg.carte.seed = 42;
            crate::reglages::Reglages { vitesse_ia: vitesse, ..Default::default() }.appliquer(&mut cfg);
            let mut j = Jeu::nouveau(cfg, 1);
            j.or_ia[0] = 0.0; // sans un sou
            j.villes[1].soldats = 0.0; // et sans attaquer
            let ticks = (periode * 64.0) as usize;
            for _ in 0..ticks - 2 {
                j.tick();
            }
            assert_eq!(j.villes[1].level, 1, "pas encore ({periode} s)");
            for _ in 0..4 {
                j.tick();
            }
            assert_eq!(j.villes[1].level, 2, "+1 niveau apres {periode} s, gratuitement");
            assert!(j.or_ia[0] >= periode - 0.1, "l'or n'est pas depense");
            // plafond : niveau 10
            for _ in 0..(ticks * 20) {
                j.tick();
            }
            assert_eq!(j.villes[1].level, 10);
        }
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
