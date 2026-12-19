//! Echelle 3 : le continent.
//!
//! Quand tout l'archipel est conquis, on dezoome encore : l'archipel entier devient UN
//! territoire d'un grand continent, decoupe en territoires (25 par defaut).
//!
//! - Chaque territoire = la region autour de sa capitale (la terre la plus proche d'elle).
//! - Pas de ponts ici : deux territoires sont **voisins** quand ils ont une frontiere commune
//!   praticable (les montagnes peuvent la fermer). Les armees vont de capitale en capitale
//!   en restant dans les deux territoires, et ne traversent que TES territoires.
//! - Le passage d'une echelle a l'autre (rendement garde, meme ratio) est dans `echelle.rs`.

use crate::alea::Alea;
use crate::carte::{Carte, Case, Terrain};
use crate::config::ContinentConfig;
use crate::echelle::{Empreinte, Liaison, Liaisons, Monde};
use crate::reseau::CASE;

/// Genere le continent : `n` territoires (le 0 au joueur, les 1..=nb_ia aux IA, le plus loin
/// possible les uns des autres) et leurs frontieres praticables.
/// Renvoie None si le tirage ne convient pas (on reessaie avec un autre).
///
/// Facon Mediterranee : au milieu, une mer interieure ou tombe ton archipel conquis en reduit
/// (ses iles, sa mer, ses ponts), relie au continent par quelques isthmes. C'est ton territoire.
pub fn generer(cfg: &ContinentConfig, n: usize, nb_ia: usize, empreinte: Option<&Empreinte>, alea: &mut Alea) -> Option<Monde> {
    let mut carte = Carte::generer_ile(cfg.largeur.max(30), cfg.hauteur.max(20), cfg.montagnes_pct, alea);
    let milieu = Case::new(carte.largeur / 2, carte.hauteur / 2);
    let r = cfg.rayon_mer.clamp(3, 16);

    // 1. La mer interieure, aux cotes irregulieres, puis on garde la plus grande terre.
    for c in milieu.disque(r + 3) {
        let d = c.distance(milieu);
        if d <= r + 1 || alea.f32() < if d == r + 2 { 0.65 } else { 0.3 } {
            carte.poser(c, Terrain::Ocean);
        }
    }
    carte.garder_plus_grande_ile();
    if carte.nb_plaines() < n * 20 {
        return None;
    }

    // 2. Ton archipel conquis, en reduit, dans la mer.
    let noyau = match empreinte {
        Some(e) => e.tamponner(&mut carte, milieu, r),
        None => {
            for c in milieu.disque(2) {
                carte.poser(c, Terrain::Plaine);
            }
            milieu.disque(r)
        }
    };

    // 3. Isthmes : dans 4 directions, du bord de ton archipel jusqu'a la cote du continent.
    let terre_noyau: Vec<Case> = noyau.iter().copied().filter(|c| carte.est_plaine(*c)).collect();
    let (mx, my) = milieu.centre(1.0);
    let depart = alea.f32() * std::f32::consts::TAU;
    let mut isthmes = 0;
    for k in 0..4 {
        let a = depart + k as f32 * std::f32::consts::FRAC_PI_2 + (alea.f32() - 0.5) * 0.6;
        let cote = (1..=(r + 14)).map(|d| Case::depuis_monde(mx + a.cos() * d as f32 * CASE, my + a.sin() * d as f32 * CASE, 1.0)).find(|c| c.distance(milieu) > r && carte.est_plaine(*c));
        let Some(cote) = cote else { continue };
        let Some(&bord) = terre_noyau.iter().min_by_key(|c| c.distance(cote)) else { continue };
        for c in bord.ligne(cote) {
            carte.poser(c, Terrain::Plaine);
        }
        isthmes += 1;
    }
    if isthmes < 2 {
        return None;
    }

    // 4. Capitales : la tienne au milieu de la mer, les autres sur le continent, bien espacees.
    let toi = milieu;
    let mut dmin = cfg.distance_min_territoires.max(3);
    let mut centres = loop {
        if let Some(c) = placer_autour(&carte, toi, n, dmin, (dmin + 4).max(r + 4), alea) {
            break c;
        }
        if dmin <= 3 {
            return None;
        }
        dmin -= 1;
    };
    for k in 1..=nb_ia {
        let loin = (k..n).max_by_key(|&i| (0..k).map(|j| centres[j].distance(centres[i])).min().unwrap_or(0)).unwrap();
        centres.swap(k, loin);
    }

    // 5. Territoires = regions autour de chaque capitale (ton archipel entier est a toi).
    let regions = carte.regions_noyau(&centres, &noyau);
    let region = |c: Case| if carte.dans(c) { regions[(c.row * carte.largeur + c.col) as usize] } else { None };

    // 6. Voisins : une plaine d'un territoire touche une plaine de l'autre.
    let mut paires: Vec<(usize, usize)> = Vec::new();
    for c in carte.toutes_les_cases() {
        if carte.terrain(c) != Terrain::Plaine {
            continue;
        }
        let Some(i) = region(c) else { continue };
        for v in c.voisins() {
            if carte.terrain(v) != Terrain::Plaine {
                continue;
            }
            if let Some(j) = region(v) {
                if i != j {
                    let p = (i.min(j), i.max(j));
                    if !paires.contains(&p) {
                        paires.push(p);
                    }
                }
            }
        }
    }
    paires.sort();

    // 7. Trajet entre deux capitales voisines : seulement dans les deux territoires,
    //    sans passer sur une autre capitale.
    let mut liens = Vec::new();
    for (a, b) in paires {
        let chemin = carte.chemin(centres[a], centres[b], |c| {
            let r = region(c);
            (r != Some(a) && r != Some(b)) || centres.contains(&c)
        });
        if let Some(cases) = chemin {
            liens.push(Liaison { a, b, cases });
        }
    }

    // Tout le continent doit etre relie.
    let mut vu = vec![false; n];
    let mut pile = vec![0];
    vu[0] = true;
    while let Some(i) = pile.pop() {
        for l in &liens {
            if let Some(v) = l.autre(i) {
                if !vu[v] {
                    vu[v] = true;
                    pile.push(v);
                }
            }
        }
    }
    if !vu.iter().all(|x| *x) {
        return None;
    }
    let routes = vec![false; carte.cases.len()];
    Some(Monde { carte, centres, liaisons: Liaisons { liens, libre: false }, noyau, rayon: r, routes, etoile: None })
}

/// Place `n` capitales sur les plaines : la 0 sur `toi`, les autres a `dmin` cases au moins
/// entre elles et a `dmin_toi` cases au moins de la tienne.
fn placer_autour(carte: &Carte, toi: Case, n: usize, dmin: i32, dmin_toi: i32, alea: &mut Alea) -> Option<Vec<Case>> {
    let mut plaines: Vec<Case> = carte.toutes_les_cases().filter(|c| carte.est_plaine(*c)).collect();
    for _ in 0..20 {
        alea.melanger(&mut plaines);
        let mut choisies = vec![toi];
        for &c in &plaines {
            if c.distance(toi) >= dmin_toi && choisies.iter().all(|o| o.distance(c) >= dmin) {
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
    use crate::config::Config;
    use crate::echelle::Echelle;
    use crate::jeu::{Jeu, Proprio};

    /// Une partie amenee jusqu'au continent (tout est pris a chaque echelle).
    fn continent(seed: u64, nb_ia: usize) -> Jeu {
        let (mut cfg, _) = Config::charger();
        cfg.carte.seed = seed;
        let mut j = Jeu::nouveau(cfg, nb_ia);
        for etape in [Echelle::Archipel, Echelle::Continent] {
            for (i, v) in j.villes.iter_mut().enumerate() {
                v.proprio = Proprio::Joueur;
                v.level = 1 + (i as u32 % 6);
            }
            assert_eq!(j.passer_echelle_suivante().unwrap(), etape);
        }
        j
    }

    #[test]
    fn continent_genere_territoires_relies() {
        for seed in 1..25 {
            let nb_ia = crate::jeu::CHOIX_IA[(seed % 4) as usize];
            let j = continent(seed, nb_ia);
            assert_eq!(j.echelle, Echelle::Continent);
            assert_eq!(j.villes.len(), j.lieux_voulus(Echelle::Continent));
            assert_eq!(j.nb_villes(Proprio::Joueur), 1);
            let l = j.liaisons.as_ref().unwrap();
            for (i, v) in j.villes.iter().enumerate() {
                assert_eq!(j.region_de(v.case), Some(i), "chaque capitale est dans son territoire");
                assert!(l.nb(i) >= 1, "territoire {i} sans voisin");
            }
            for lien in &l.liens {
                assert_eq!(lien.cases[0], j.villes[lien.a].case);
                assert_eq!(*lien.cases.last().unwrap(), j.villes[lien.b].case);
                for c in &lien.cases {
                    let r = j.region_de(*c);
                    assert!(r == Some(lien.a) || r == Some(lien.b), "le trajet reste dans les 2 territoires");
                    assert_eq!(j.carte.terrain(*c), crate::carte::Terrain::Plaine);
                }
                assert!(lien.cases.windows(2).all(|w| w[0].distance(w[1]) == 1));
            }
        }
    }

    #[test]
    fn ta_nation_garde_son_nom_et_ses_souvenirs() {
        let (mut cfg, _) = Config::charger();
        cfg.carte.seed = 12;
        let mut j = Jeu::nouveau(cfg, 3);
        let nom = j.villes[0].nom.replace(" (capitale)", "");
        assert_eq!(j.nom_capitale, nom);
        for v in j.villes.iter_mut() {
            v.proprio = Proprio::Joueur;
        }
        j.passer_echelle_suivante().unwrap();
        assert_eq!(j.villes[0].nom, format!("Ile {nom} (capitale)"));
        assert!(j.villes[1..].iter().all(|v| !v.nom.contains(&nom)), "nom unique");
        // ton ile est plus grande que les autres et tes anciennes villes y sont en souvenir
        // terre de l'ile seule (sans les ponts) : pres de son centre
        let taille = |i: usize| {
            let r = if i == 0 { 6 } else { 3 };
            j.carte
                .toutes_les_cases()
                .filter(|c| j.region_de(*c) == Some(i) && c.distance(j.villes[i].case) <= r && j.carte.terrain(*c) != crate::carte::Terrain::Ocean)
                .count()
        };
        let tailles: Vec<usize> = (0..j.villes.len()).map(taille).collect();
        assert!((1..j.villes.len()).all(|i| tailles[0] > tailles[i]), "ton ile est la plus grande : {tailles:?}");
        assert!(j.souvenirs.len() >= 10, "souvenirs : {}", j.souvenirs.len());
        assert!(j.souvenirs.iter().all(|c| j.region_de(*c) == Some(0)));
        let t = j.transition.as_ref().expect("transition pour l'animation");
        assert_eq!(t.empreinte.lieux.len(), 25);
        for v in j.villes.iter_mut() {
            v.proprio = Proprio::Joueur;
        }
        j.passer_echelle_suivante().unwrap();
        assert!(j.villes[0].nom.starts_with("Terres") && j.villes[0].nom.contains(&nom));
        assert!(!j.souvenirs.is_empty());
    }

    #[test]
    fn ton_archipel_garde_sa_mer_facon_mediterranee() {
        for seed in [4u64, 13, 27] {
            let j = continent(seed, 3);
            let (c, r) = j.zone_capitale.expect("disque de ta capitale");
            let disque = c.disque(r);
            let mer = disque.iter().filter(|x| j.carte.terrain(**x) == crate::carte::Terrain::Ocean).count();
            assert!(mer * 3 > disque.len(), "la mer de ton archipel est gardee ({mer}/{})", disque.len());
            // toute la terre du disque est a toi, et reliee au continent par des isthmes
            assert!(disque.iter().filter(|x| j.carte.terrain(**x) != crate::carte::Terrain::Ocean).all(|x| j.region_de(*x) == Some(0)));
            assert!(j.liaisons.as_ref().unwrap().nb(0) >= 2, "au moins 2 voisins");
        }
    }

    #[test]
    fn continent_garde_le_rendement_et_le_ratio() {
        let (mut cfg, _) = Config::charger();
        cfg.carte.seed = 4;
        let mut j = Jeu::nouveau(cfg, 3);
        for v in j.villes.iter_mut() {
            v.proprio = Proprio::Joueur;
        }
        j.passer_echelle_suivante().unwrap();
        for (i, v) in j.villes.iter_mut().enumerate() {
            v.proprio = Proprio::Joueur;
            v.level = 1 + (i as u32 % 9);
        }
        let (u, g) = j.prod_totale();
        assert!(j.passer_echelle_suivante().is_ok());
        let (u2, g2) = j.prod_totale();
        assert!((u - u2).abs() < 1e-6 * u && (g - g2).abs() < 1e-6 * g, "meme production : {u} -> {u2}");
        let m = j.mult;
        let neutre = j.villes.iter().find(|v| v.proprio == Proprio::Neutre).unwrap();
        assert!((neutre.soldats - 1000.0 * m).abs() < 1e-6 * m);
        assert!((j.villes[1].soldats - 2500.0 * m).abs() < 1e-6 * m);
        assert!(j.passer_echelle_suivante().is_err(), "le continent est la derniere echelle de la demo");
    }

    #[test]
    fn continent_on_attaque_partout() {
        for seed in [6u64, 11, 19] {
            let j = continent(seed, 3);
            let l = j.liaisons.as_ref().unwrap();
            let voisins: Vec<usize> = l.liens.iter().filter_map(|x| x.autre(0)).collect();
            let loin = (1..j.villes.len()).find(|i| !voisins.contains(i)).unwrap();
            let ch = j.chemin(0, loin).expect("on attaque un territoire lointain, a travers les autres");
            assert!(ch.iter().all(|c| j.carte.est_plaine(*c)), "on marche sur la terre");
            for i in 0..j.villes.len() {
                for k in [0, 1, j.villes.len() - 1] {
                    if i != k {
                        assert!(j.chemin(i, k).is_some(), "seed {seed} : {i} -> {k}");
                    }
                }
            }
        }
    }

    #[test]
    fn ia_joue_sur_le_continent() {
        let mut j = continent(8, 5);
        for _ in 0..(64 * 600) {
            j.tick();
        }
        let prises: usize = (0..5).map(|id| j.nb_villes(Proprio::Ia(id))).sum();
        assert!(prises > 5, "les IA doivent conquerir des territoires ({prises})");
    }
}
