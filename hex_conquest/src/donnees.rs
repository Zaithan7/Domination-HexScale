//! Donnees de progression pour la gestion de projet (pas dans le jeu).
//!
//! Un bot joue de vraies parties avec le moteur du jeu, et on exporte en CSV :
//! - `niveaux.csv`     : cout, production et rentabilite de chaque niveau de ville
//! - `commandant.csv`  : XP necessaire par point de commandant, et bonus obtenus
//! - `parties.csv`     : l'etat de chaque partie toutes les 10 s de jeu
//! - `echelles.csv`    : duree et issue de chaque echelle, partie par partie
//!
//! Lancer :  HEXC_DATA=dossier cargo test --release exporter_donnees -- --ignored --nocapture

#[cfg(test)]
mod tests {
    use std::fmt::Write as _;

    use crate::config::Config;
    use crate::jeu::{Jeu, Proprio};
    use crate::commandant::STATS;

    /// Le bot : joue comme un joueur prudent.
    /// - auto level up des villes ON
    /// - place ses points de commandant a tour de role dans les 7 stats
    /// - recycle les objets en trop et achete un coffre des qu'il peut
    /// - attaque la cible la plus proche qu'il est sur de prendre, 4 armees max en meme temps
    fn bot(j: &mut Jeu) {
        j.auto_level = true;
        let mut k = 0;
        while j.commandant.points > 0 && k < 80 {
            let _ = j.depenser_point(STATS[(j.commandant.niveau as usize + k) % STATS.len()]);
            k += 1;
        }
        j.recycler_en_trop();
        while j.acheter_coffre().is_ok() {
            j.recycler_en_trop();
        }
        j.coffres_a_montrer.clear();
        let en_route = j.armees.iter().filter(|a| a.proprio == Proprio::Joueur).count();
        if en_route >= 4 {
            return;
        }
        let mut sources: Vec<usize> = (0..j.villes.len()).filter(|&i| j.villes[i].proprio == Proprio::Joueur).collect();
        sources.sort_by(|a, b| j.villes[*b].soldats.total_cmp(&j.villes[*a].soldats));
        // galaxie : comme un humain, il vise le noyau du boss des qu'une ville peut le prendre,
        // sinon il regroupe tout pres du noyau quand son armee entiere suffirait
        if let Some(c) = j.noyau_boss.filter(|&c| j.villes[c].proprio != Proprio::Joueur) {
            let besoin = j.defense_de(c) * 1.2;
            if !j.armees.iter().any(|a| a.proprio == Proprio::Joueur && a.cible == c) {
                for &s in &sources {
                    if j.villes[s].soldats >= besoin && j.envoyer(s, c, 1.0).is_ok() {
                        return;
                    }
                }
            }
        }
        let deja: Vec<usize> = j.armees.iter().filter(|a| a.proprio == Proprio::Joueur).map(|a| a.cible).collect();
        for &s in sources.iter().take(3) {
            let mut cibles: Vec<usize> = (0..j.villes.len()).filter(|&t| j.villes[t].proprio != Proprio::Joueur && !deja.contains(&t)).collect();
            cibles.sort_by_key(|&t| j.villes[s].case.distance(j.villes[t].case));
            for t in cibles.into_iter().take(6) {
                let def = j.defense_de(t);
                let besoin = def * 1.3 + 10.0 * j.mult;
                let dispo = j.villes[s].soldats;
                if besoin > dispo || j.chemin(s, t).is_none() {
                    continue;
                }
                let fraction = ((besoin / dispo * 4.0).ceil() / 4.0).min(1.0);
                if j.envoyer(s, t, fraction).is_ok() {
                    return;
                }
            }
        }
        // Rien de prenable avec une seule ville : comme un humain (touche R), il regroupe tout
        // pres de la cible la plus faible (le noyau en galaxie) des que son armee entiere suffit.
        if j.armees.iter().any(|a| a.proprio == Proprio::Joueur) {
            return;
        }
        let total: f64 = sources.iter().map(|&s| j.villes[s].soldats).sum();
        let mut cibles: Vec<usize> = (0..j.villes.len()).filter(|&t| j.villes[t].proprio != Proprio::Joueur).collect();
        cibles.sort_by(|a, b| j.defense_de(*a).total_cmp(&j.defense_de(*b)));
        if let Some(c) = j.noyau_boss.filter(|&c| j.villes[c].proprio != Proprio::Joueur) {
            cibles.retain(|&t| t != c);
            cibles.insert(0, c);
        }
        for t in cibles.into_iter().take(5) {
            let besoin = (j.defense_de(t) * 1.3 + 10.0 * j.mult) * 1.15;
            if total < besoin {
                continue;
            }
            let mut bases = sources.clone();
            bases.sort_by_key(|&s| j.villes[s].case.distance(j.villes[t].case));
            if let Some(&base) = bases.iter().take(4).find(|&&s| j.chemin(s, t).is_some()) {
                let _ = j.regrouper(base);
                return;
            }
        }
    }

    #[test]
    #[ignore]
    fn exporter_donnees() {
        let dossier = std::env::var("HEXC_DATA").unwrap_or_else(|_| "donnees".into());
        std::fs::create_dir_all(&dossier).unwrap();
        let (cfg, _) = Config::charger();

        // 1. Niveaux de ville
        // duree_s : temps pour qu'une ville seule arrive a ce niveau depuis le precedent (rythme [amelioration])
        let mut csv = String::from("niveau,cout,cout_cumule,prod_soldats,prod_or,rempart_pct,rentabilite_s,duree_s,duree_cumulee_s\n");
        let mut cumul = 0.0;
        let mut t_cumul = 0.0;
        for n in cfg.niveaux.iter().filter(|n| n.level <= cfg.jeu.niveau_max_joueur) {
            let precedent = if n.level > 1 { cfg.niveau(n.level - 1).prod_gold } else { 0.0 };
            let gain = (n.prod_gold - precedent).max(1e-9);
            let cout = if n.level > 1 { n.min_gold_update } else { 0.0 };
            cumul += cout;
            let duree = if n.level > 1 { cfg.amelioration.duree(n.level - 1) } else { 0.0 };
            t_cumul += duree;
            writeln!(csv, "{},{},{},{},{},{},{:.1},{:.4},{:.3}", n.level, cout, cumul, n.prod_unite, n.prod_gold, n.rempart, cout / gain, duree, t_cumul).unwrap();
        }
        std::fs::write(format!("{dossier}/niveaux.csv"), csv).unwrap();

        // 2. Commandant
        let c = &cfg.commandant;
        let max: u32 = STATS.iter().map(|s| s.points_max(c)).sum();
        let mut csv = String::from("point,xp_requise,xp_cumulee,bonus_total_pct\n");
        let mut cumul = 0.0;
        for p in 1..=max {
            let xp = c.xp_base * c.xp_facteur.powi(p as i32 - 1);
            cumul += xp;
            writeln!(csv, "{p},{xp:.0},{cumul:.0},{}", p * c.pct_par_point).unwrap();
        }
        std::fs::write(format!("{dossier}/commandant.csv"), csv).unwrap();

        // 3. Parties jouees par le bot
        let mut parties = String::from("partie,seed,nb_ia,t_total_s,echelle,t_echelle_s,villes_joueur,villes_total,niveau_moyen,niveau_max,prod_or_s,points_commandant,degats_pct,vitesse_pct,revenus_pct,villes_ia,coffres,meilleure_rarete,coffres_achetes,pieces\n");
        let mut echelles = String::from("partie,seed,nb_ia,echelle,duree_s,issue,t_total_s\n");
        let mut partie = 0;
        for nb_ia in [1usize, 3, 5, 10] {
            for seed in 1..=8u64 {
                partie += 1;
                let mut cfg = cfg.clone();
                cfg.carte.seed = seed * 7919 + nb_ia as u64;
                // reglage par defaut du jeu : IA lentes (une amelioration gratuite toutes les 5 s)
                cfg.ia.amelioration_s = 5.0;
                // essais d'equilibrage : HEXC_IA="coalition=0,or=0,boss_prod=25,..." (reglages [ia] du bot)
                for kv in std::env::var("HEXC_IA").unwrap_or_default().split(',').filter(|x| !x.is_empty()) {
                    let (k, v) = kv.split_once('=').unwrap_or((kv, "1"));
                    let f: f64 = v.parse().unwrap_or(1.0);
                    match k {
                        "coalition" => cfg.ia.coalition = f != 0.0,
                        "or" => cfg.ia.depense_or = f != 0.0,
                        "boss_niveau" => cfg.ia.boss_niveau_depart = f as u32,
                        "boss_garnison" => cfg.ia.boss_garnison = f,
                        "boss_prod" => cfg.ia.boss_production = f,
                        "amelioration" => cfg.ia.amelioration_s = f,
                        "reflexion" => cfg.ia.reflexion_s = f,
                        "marge" => cfg.ia.marge_attaque = f,
                        "or_depart" => cfg.ia.or_depart = f,
                        "cout_ia" => cfg.ia.cout_or_ia = f,
                        "or_des" => cfg.ia.depense_or_des_echelle = f as u32,
                        _ => panic!("HEXC_IA : reglage inconnu {k}"),
                    }
                }
                let mut j = Jeu::nouveau(cfg, nb_ia);
                let mut t_echelle = 0.0;
                let mut prochain_bot = 0.0;
                let mut prochain_releve = 0.0;
                let dt = j.dt_tick();
                loop {
                    if t_echelle >= prochain_bot {
                        bot(&mut j);
                        prochain_bot += 1.0;
                    }
                    if t_echelle >= prochain_releve {
                        let miens: Vec<_> = j.villes.iter().filter(|v| v.proprio == Proprio::Joueur).collect();
                        let nb = miens.len().max(1) as f64;
                        let niv_moy = miens.iter().map(|v| v.level as f64).sum::<f64>() / nb;
                        let niv_max = miens.iter().map(|v| v.level).max().unwrap_or(0);
                        let villes_ia = j.villes.iter().filter(|v| v.proprio.est_ia()).count();
                        writeln!(
                            parties,
                            "{partie},{seed},{nb_ia},{:.0},{},{:.0},{},{},{:.2},{},{:.3e},{},{},{},{},{},{},{},{},{}",
                            j.temps_total,
                            j.echelle.numero(),
                            t_echelle,
                            miens.len(),
                            j.villes.len(),
                            niv_moy,
                            niv_max,
                            j.prod_totale().1,
                            j.commandant.niveau,
                            (j.bonus_degats() * 100.0).round(),
                            (j.bonus_vitesse() * 100.0).round(),
                            (j.bonus_revenus() * 100.0).round(),
                            villes_ia,
                            j.commandant.coffres_ouverts,
                            j.commandant.equipement.iter().flatten().map(|o| o.rarete as usize).max().map_or(-1, |r| r as i64),
                            j.commandant.coffres_achetes,
                            j.commandant.pieces
                        )
                        .unwrap();
                        prochain_releve += 10.0;
                    }
                    j.tick();
                    t_echelle += dt;
                    let issue = if j.gagne() {
                        Some("gagne")
                    } else if j.perdu() {
                        Some("perdu")
                    } else if t_echelle > 3600.0 {
                        Some("trop_long")
                    } else {
                        None
                    };
                    let Some(issue) = issue else { continue };
                    writeln!(echelles, "{partie},{seed},{nb_ia},{},{:.0},{issue},{:.0}", j.echelle.numero(), t_echelle, j.temps_total).unwrap();
                    if issue != "gagne" || j.passer_echelle_suivante().is_err() {
                        break;
                    }
                    t_echelle = 0.0;
                    prochain_bot = 0.0;
                    prochain_releve = 0.0;
                }
                println!("partie {partie} ({nb_ia} IA) : {:.0} min de jeu, echelle {}", j.temps_total / 60.0, j.echelle.numero());
            }
        }
        std::fs::write(format!("{dossier}/parties.csv"), parties).unwrap();
        std::fs::write(format!("{dossier}/echelles.csv"), echelles).unwrap();
    }
}
