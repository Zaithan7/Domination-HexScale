//! Echelle 2 : l'archipel.
//!
//! Quand toute l'ile est conquise, on "dezoome" : l'ile entiere devient UNE ile d'un archipel,
//! reliee aux autres iles par des ponts (6 max par ile, un par cote de l'hexagone).
//!
//! - Chaque ile se joue comme une ville (niveau, soldats, production, rempart).
//! - Les armees ne passent QUE par les ponts, et seulement a travers TES iles :
//!   pour attaquer une ile il faut un pont depuis une ile a toi.
//! - Le passage d'une echelle a l'autre (rendement garde, meme ratio) est dans `echelle.rs`.

use crate::alea::Alea;
use crate::carte::{Carte, Case, Terrain};
use crate::config::ArchipelConfig;
use crate::echelle::{Empreinte, Monde};
use crate::reseau::{eloigner_ia, poser_routes, relier, CASE};

/// Genere la carte de l'archipel : `nb_iles` iles (la 0 au joueur, les 1..=nb_ia aux IA,
/// le plus loin possible), reliees par des ponts qui ne se croisent pas.
/// Renvoie None si la generation echoue (on reessaie avec un autre tirage).
///
/// Ton ile (la 0) est au milieu, plus grande (`rayon_capitale`) et, avec une `empreinte`,
/// a la forme de l'ile que tu viens de conquerir.
pub fn generer(cfg: &ArchipelConfig, nb_iles: usize, nb_ia: usize, empreinte: Option<&Empreinte>, alea: &mut Alea) -> Option<Monde> {
    let (l, h) = (cfg.largeur.max(20), cfg.hauteur.max(16));
    let dmin = cfg.distance_min_iles.max(7);
    let r0 = cfg.rayon_capitale.clamp(2, 8);
    let marge = 4;

    // 1. Centres des iles : la tienne au milieu, les autres assez loin d'elle et entre elles.
    let milieu = Case::new(l / 2, h / 2);
    let mut centres: Vec<Case> = vec![milieu];
    let mut essais = 0;
    while centres.len() < nb_iles {
        essais += 1;
        if essais > 4000 {
            return None;
        }
        let c = Case::new(
            marge + (alea.u64() % (l - 2 * marge) as u64) as i32,
            marge + (alea.u64() % (h - 2 * marge) as u64) as i32,
        );
        if centres.iter().all(|o| o.distance(c) >= dmin) && milieu.distance(c) >= r0 + 3 + 2 {
            centres.push(c);
        }
    }
    eloigner_ia(&mut centres, nb_ia);
    let rayons: Vec<i32> = (0..nb_iles).map(|i| if i == 0 { r0 } else { 3 }).collect();

    // 2. Ponts : sans croisement, 6 max par ile, sans frôler une autre ile.
    let aretes = relier(&centres, &rayons, &[], 3.0 * dmin as f32 * CASE, cfg.ponts_max, cfg.ponts_retires_pct, alea)?;

    // 3. Terre de chaque ile : la case centrale + un anneau, puis des bords irreguliers.
    //    Ton ile : l'ile conquise en reduit (memes cotes, memes montagnes).
    let mut carte = Carte { largeur: l, hauteur: h, cases: vec![Terrain::Ocean; (l * h) as usize] };
    let noyau = match empreinte {
        Some(e) => e.tamponner(&mut carte, centres[0], r0),
        None => Vec::new(),
    };
    for (i, &c) in centres.iter().enumerate() {
        if i == 0 && empreinte.is_some() {
            continue;
        }
        let rayon = if i == 0 { 3 } else { 2 + (alea.f32() < 0.5) as i32 };
        for x in c.disque(rayon) {
            let d = x.distance(c);
            if d <= 1 || alea.f32() < if d == rayon { 0.6 } else { 0.9 } {
                carte.poser(x, Terrain::Plaine);
            }
        }
    }

    // Les ponts sont des hexagones de terre (verts) poses sur l'ocean.
    let (liaisons, routes) = poser_routes(&mut carte, &centres, &aretes);
    Some(Monde { carte, centres, liaisons, noyau, rayon: r0, routes, etoile: None })
}

#[cfg(test)]
mod tests {
    use crate::reseau::connexe;
    use crate::config::Config;
    use crate::echelle::Echelle;
    use crate::jeu::{Jeu, Proprio};

    /// Une ile entierement conquise, prete pour le dezoom.
    fn ile_gagnee(seed: u64, nb_ia: usize) -> Jeu {
        let (mut cfg, _) = Config::charger();
        cfg.carte.seed = seed;
        let mut j = Jeu::nouveau(cfg, nb_ia);
        for (i, v) in j.villes.iter_mut().enumerate() {
            v.proprio = Proprio::Joueur;
            v.level = 1 + (i as u32 % 8);
        }
        j
    }

    #[test]
    fn archipel_genere_ponts_valides() {
        for seed in 1..40 {
            let nb_ia = crate::jeu::CHOIX_IA[(seed % 4) as usize];
            let mut j = ile_gagnee(seed, nb_ia);
            assert_eq!(j.passer_echelle_suivante().unwrap(), Echelle::Archipel);
            let a = j.liaisons.as_ref().unwrap();
            assert_eq!(j.villes.len(), j.lieux_voulus(Echelle::Archipel));
            assert_eq!(j.nb_villes(Proprio::Joueur), 1);
            for id in 0..nb_ia {
                assert_eq!(j.villes[id + 1].proprio, Proprio::Ia(id));
            }
            let aretes: Vec<(usize, usize)> = a.liens.iter().map(|p| (p.a, p.b)).collect();
            assert!(connexe(j.villes.len(), &aretes), "tout l'archipel doit etre relie");
            for i in 0..j.villes.len() {
                let n = a.nb(i);
                assert!((1..=6).contains(&n), "ile {i} : {n} ponts (1 a 6)");
            }
            for p in &a.liens {
                assert_eq!(p.cases[0], j.villes[p.a].case);
                assert_eq!(*p.cases.last().unwrap(), j.villes[p.b].case);
                assert!(p.cases.windows(2).all(|w| w[0].distance(w[1]) == 1), "pont continu");
            }
        }
    }

    #[test]
    fn rendement_garde_et_ratio() {
        let mut j = ile_gagnee(5, 2);
        let (u_avant, g_avant) = j.prod_totale();
        let troupes: f64 = j.villes.iter().map(|v| v.soldats).sum();
        assert_eq!(j.attaque_min_ia, 1000.0, "sur l'ile : 1000 minimum");
        assert_eq!(j.passer_echelle_suivante().unwrap(), Echelle::Archipel);
        assert_eq!(j.attaque_min_ia, troupes.floor(), "sur l'archipel : total des troupes a la fin de l'ile");
        let (u_apres, g_apres) = j.prod_totale();
        assert!((u_avant - u_apres).abs() < 1e-6, "meme production de soldats ({u_avant} -> {u_apres})");
        assert!((g_avant - g_apres).abs() < 1e-6, "meme production d'or");
        // meme ratio qu'au debut de l'ile : 2500 soldats contre 1000 par neutre, 2500 pour l'IA
        let m = j.mult;
        assert!(m > 1.0);
        assert!((j.villes[0].soldats - 2500.0 * m).abs() < 1e-6);
        assert!((j.villes[1].soldats - 2500.0 * m).abs() < 1e-6);
        assert_eq!(j.or, 0.0, "chaque echelle repart sans or, comme l'ile");
        let neutre = j.villes.iter().find(|v| v.proprio == Proprio::Neutre).unwrap();
        assert!((neutre.soldats - 1000.0 * m).abs() < 1e-6);
        let c2 = j.cfg.niveau(2).min_gold_update;
        assert!((j.cout_amelioration(0).unwrap() - c2 * m).abs() < 1e-9 * m, "meme cout qu'au debut de l'ile, x le facteur");
    }

    #[test]
    fn armees_seulement_par_les_ponts_et_tes_iles() {
        let mut j = ile_gagnee(9, 1);
        assert_eq!(j.passer_echelle_suivante().unwrap(), Echelle::Archipel);
        let a = j.liaisons.as_ref().unwrap();
        let voisins: Vec<usize> = a.liens.iter().filter_map(|p| p.autre(0)).collect();
        // une ile voisine : chemin = le pont
        let v = voisins[0];
        let ch = j.chemin(0, v).expect("pont direct");
        assert_eq!(ch.len(), a.liens.iter().find(|p| p.autre(0) == Some(v)).unwrap().cases.len());
        // une ile sans pont direct : impossible tant qu'on ne possede pas d'ile intermediaire
        let loin = (1..j.villes.len()).find(|i| !voisins.contains(i)).expect("une ile non voisine");
        assert!(j.chemin(0, loin).is_none(), "on ne traverse pas les iles des autres");
        // on possede toutes les iles sauf la cible : le chemin existe et reste continu
        for (i, v) in j.villes.iter_mut().enumerate() {
            if i != loin {
                v.proprio = Proprio::Joueur;
            }
        }
        let ch = j.chemin(0, loin).expect("passage par tes iles");
        assert!(ch.windows(2).all(|w| w[0].distance(w[1]) == 1));
        assert_eq!(ch[0], j.villes[0].case);
        assert_eq!(*ch.last().unwrap(), j.villes[loin].case);
    }

    #[test]
    fn ia_joue_sur_l_archipel() {
        let mut j = ile_gagnee(11, 5);
        assert_eq!(j.passer_echelle_suivante().unwrap(), Echelle::Archipel);
        let min = j.attaque_min_ia;
        for _ in 0..(64 * 600) {
            j.tick();
            assert!(j.armees.iter().all(|a| a.proprio == Proprio::Joueur || a.soldats >= min));
        }
        let prises = (0..5).map(|id| j.nb_villes(Proprio::Ia(id))).sum::<usize>();
        assert!(prises > 5, "les IA doivent conquerir des iles ({prises})");
    }
}
