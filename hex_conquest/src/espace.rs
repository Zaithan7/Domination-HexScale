//! Echelles 4 a 7 : l'espace.
//!
//! - 4. Systeme solaire : des planetes sur leurs orbites autour d'un soleil (infranchissable).
//! - 5. Secteur : des systemes stellaires, avec des nebuleuses qui bloquent les routes.
//! - 6. Galaxie : des secteurs le long des bras spiraux, autour d'un noyau infranchissable.
//! - 7. Univers : des galaxies regroupees en amas.
//!
//! Comme l'archipel : chaque lieu se joue comme une ville, les armees ne passent que par les
//! routes spatiales (6 max par lieu) et seulement par TES lieux. Ta capitale contient l'echelle
//! d'avant en reduit (ton continent devient ta planete, ton systeme ton etoile...).

use std::f32::consts::TAU;

use crate::alea::Alea;
use crate::carte::{Carte, Case, Terrain};
use crate::config::EspaceConfig;
use crate::echelle::{Echelle, Empreinte, Liaison, Liaisons, Monde};
use crate::reseau::{dist_point_segment, eloigner_ia, pos, poser_routes, relier, CASE};

/// Genere une carte de l'espace pour l'`echelle` (systeme, secteur, galaxie ou univers).
pub fn generer(echelle: Echelle, cfg: &EspaceConfig, n: usize, nb_ia: usize, empreinte: Option<&Empreinte>, alea: &mut Alea) -> Option<Monde> {
    let (l, h) = (cfg.largeur.max(40), cfg.hauteur.max(30));
    let dmin = cfg.distance_min.max(6);
    let r0 = cfg.rayon_capitale.clamp(3, 9);
    let milieu = Case::new(l / 2, h / 2);
    let (mx, my) = milieu.centre(1.0);
    // rayon (en cases) du plus grand cercle qui tient dans la carte
    let rmax = ((l as f32 / 2.0).min(h as f32 / 2.0 * 1.5 / CASE) - 3.0).max(10.0);
    let case_a = |rayon: f32, angle: f32| Case::depuis_monde(mx + angle.cos() * rayon * CASE, my + angle.sin() * rayon * CASE, 1.0);
    let dans = |c: Case| c.col >= 3 && c.row >= 3 && c.col < l - 3 && c.row < h - 3;

    // 1. Obstacles et ta capitale.
    let mut obstacles: Vec<(Case, i32)> = Vec::new();
    let toi = match echelle {
        Echelle::Systeme => {
            obstacles.push((milieu, 3)); // le soleil
            case_a(rmax * 0.45, alea.f32() * TAU)
        }
        Echelle::Galaxie => {
            obstacles.push((milieu, 4)); // le noyau galactique
            case_a(rmax * 0.55, alea.f32() * TAU)
        }
        _ => milieu,
    };
    if echelle == Echelle::Secteur {
        // des nebuleuses, loin de toi
        let mut essais = 0;
        while obstacles.len() < 4 && essais < 500 {
            essais += 1;
            let c = Case::new(4 + (alea.u64() % (l - 8) as u64) as i32, 4 + (alea.u64() % (h - 8) as u64) as i32);
            let r = 2 + (alea.u64() % 2) as i32;
            if c.distance(toi) >= r0 + r + 6 && obstacles.iter().all(|&(o, ro)| o.distance(c) >= ro + r + 6) {
                obstacles.push((c, r));
            }
        }
    }
    // amas de galaxies (univers) : le tien au milieu
    let mut amas = vec![milieu];
    if echelle == Echelle::Univers {
        let mut essais = 0;
        while amas.len() < 6 && essais < 500 {
            essais += 1;
            let c = Case::new(8 + (alea.u64() % (l - 16) as u64) as i32, 6 + (alea.u64() % (h - 12) as u64) as i32);
            if amas.iter().all(|a| a.distance(c) >= 16) {
                amas.push(c);
            }
        }
    }
    let bras = 2 + (alea.u64() % 2) as usize; // galaxie : 2 ou 3 bras
    let phase = alea.f32() * TAU;

    // 2. Les autres lieux, selon l'echelle.
    let mut centres = vec![toi];
    let mut essais = 0;
    while centres.len() < n {
        essais += 1;
        if essais > 8000 {
            return None;
        }
        let c = match echelle {
            Echelle::Systeme => {
                // sur une des 5 orbites
                let orbite = 1 + (alea.u64() % 5) as usize;
                case_a(rmax * (0.18 + 0.82 * orbite as f32 / 5.0) - 1.0, alea.f32() * TAU)
            }
            Echelle::Galaxie => {
                // le long d'un bras spiral, avec un peu d'ecart
                let t = alea.f32();
                let b = (alea.u64() % bras as u64) as f32;
                let rayon = 7.0 + t * (rmax - 7.0) + (alea.f32() - 0.5) * 3.0;
                case_a(rayon, phase + b * TAU / bras as f32 + t * 3.4 + (alea.f32() - 0.5) * 0.25)
            }
            Echelle::Univers => {
                // autour d'un amas
                let a = amas[(alea.u64() % amas.len() as u64) as usize];
                let (ax, ay) = a.centre(1.0);
                let (d, ang) = (3.0 + alea.f32() * 9.0, alea.f32() * TAU);
                Case::depuis_monde(ax + ang.cos() * d * CASE, ay + ang.sin() * d * CASE, 1.0)
            }
            _ => Case::new(3 + (alea.u64() % (l - 6) as u64) as i32, 3 + (alea.u64() % (h - 6) as u64) as i32),
        };
        if !dans(c) || c.distance(toi) < r0 + 5 || centres.iter().any(|o| o.distance(c) < dmin) {
            continue;
        }
        if obstacles.iter().any(|&(o, r)| o.distance(c) < r + 4) {
            continue;
        }
        centres.push(c);
    }
    eloigner_ia(&mut centres, nb_ia);
    let rayons: Vec<i32> = (0..n).map(|i| if i == 0 { r0 } else { 2 + (alea.f32() < 0.35) as i32 }).collect();

    // 3. Routes spatiales : sans croisement, sans traverser le soleil ni une nebuleuse.
    //    Systeme solaire : pas de routes, on va en ligne droite vers n'importe quelle planete.
    let systeme = echelle == Echelle::Systeme;
    let aretes = if systeme { Vec::new() } else { relier(&centres, &rayons, &obstacles, 3.0 * dmin as f32 * CASE, cfg.ponts_max, cfg.ponts_retires_pct, alea)? };

    // 4. La carte : le vide, les obstacles, ta capitale (l'echelle d'avant en reduit), les autres lieux.
    let mut carte = Carte { largeur: l, hauteur: h, cases: vec![Terrain::Ocean; (l * h) as usize] };
    for &(o, r) in &obstacles {
        for c in o.disque(r) {
            carte.poser(c, Terrain::Montagne);
        }
    }
    let noyau = match empreinte {
        Some(e) => e.tamponner(&mut carte, toi, r0),
        None => {
            for c in toi.disque(r0) {
                carte.poser(c, Terrain::Plaine);
            }
            toi.disque(r0)
        }
    };
    for (i, &c) in centres.iter().enumerate().skip(1) {
        for x in c.disque(rayons[i]) {
            carte.poser(x, Terrain::Plaine);
        }
    }
    let (liaisons, routes) = if systeme {
        // toutes les paires de planetes, sauf a travers le soleil ; on passe par n'importe quelle planete
        let mut liens = Vec::new();
        for a in 0..n {
            for b in a + 1..n {
                if dist_point_segment(pos(milieu), pos(centres[a]), pos(centres[b])) >= 4.5 * CASE {
                    liens.push(Liaison { a, b, cases: centres[a].ligne(centres[b]) });
                }
            }
        }
        (Liaisons { liens, libre: true }, vec![false; carte.cases.len()])
    } else {
        poser_routes(&mut carte, &centres, &aretes)
    };
    let etoile = (echelle == Echelle::Systeme).then_some(milieu);
    Some(Monde { carte, centres, liaisons, noyau, rayon: r0, routes, etoile })
}

#[cfg(test)]
pub(crate) mod tests {
    use crate::config::Config;
    use crate::echelle::Echelle;
    use crate::jeu::{Jeu, Proprio};
    use crate::reseau::connexe;

    /// Une partie amenee jusqu'a `fin` (tout est pris a chaque echelle).
    pub(crate) fn jusqu_a(seed: u64, nb_ia: usize, fin: Echelle) -> Jeu {
        let (mut cfg, _) = Config::charger();
        cfg.carte.seed = seed;
        let mut j = Jeu::nouveau(cfg, nb_ia);
        while j.echelle != fin {
            for (i, v) in j.villes.iter_mut().enumerate() {
                v.proprio = Proprio::Joueur;
                v.level = 1 + (i as u32 % 3);
            }
            j.passer_echelle_suivante().expect("dezoom");
        }
        j
    }

    #[test]
    fn de_l_ile_a_la_galaxie() {
        for seed in [3u64, 17, 29] {
            let (mut cfg, _) = Config::charger();
            cfg.carte.seed = seed;
            let mut j = Jeu::nouveau(cfg, 3);
            let nom = j.nom_capitale.clone();
            let mut e = Echelle::Ile;
            while let Some(suivante) = e.suivante() {
                for (i, v) in j.villes.iter_mut().enumerate() {
                    v.proprio = Proprio::Joueur;
                    v.level = 1 + (i as u32 % 3);
                }
                let (u_avant, _) = j.prod_totale();
                assert_eq!(j.passer_echelle_suivante().unwrap(), suivante);
                e = suivante;
                let (u_apres, _) = j.prod_totale();
                assert!(((u_avant - u_apres) / u_avant).abs() < 1e-9, "{e:?} : rendement garde");
                assert_eq!(j.villes.len(), j.lieux_voulus(e), "{e:?}");
                assert!(j.villes[0].nom.contains(&nom), "{e:?} : ta nation garde son nom");
                let galaxie = e == Echelle::Galaxie;
                for id in 0..3 {
                    if !galaxie {
                        assert_eq!(j.villes[id + 1].proprio, Proprio::Ia(id));
                    }
                }
                let a = j.liaisons.as_ref().unwrap();
                let aretes: Vec<(usize, usize)> = a.liens.iter().map(|p| (p.a, p.b)).collect();
                assert!(connexe(j.villes.len(), &aretes), "{e:?} : tout est relie");
                for p in &a.liens {
                    assert!(p.cases.windows(2).all(|w| w[0].distance(w[1]) == 1), "{e:?} : route continue");
                    if !a.libre && e != Echelle::Continent && !galaxie {
                        assert!(p.cases.iter().all(|c| j.carte.est_plaine(*c)), "{e:?} : route praticable");
                    }
                }
                // tu peux attaquer : ile, continent et systeme -> partout, sinon tes voisins
                let atteints = (1..j.villes.len()).filter(|&i| j.chemin(0, i).is_some()).count();
                if matches!(e, Echelle::Continent | Echelle::Systeme) {
                    assert_eq!(atteints, j.villes.len() - 1, "{e:?} : on attaque partout");
                } else {
                    assert!(atteints >= 1 && atteints < j.villes.len() - 1, "{e:?} : seulement par les liaisons ({atteints})");
                }
                for (i, v) in j.villes.iter().enumerate() {
                    assert_eq!(j.region_de(v.case), Some(i), "{e:?} : chaque lieu a sa region");
                }
                assert!(galaxie || !j.souvenirs.is_empty(), "{e:?} : souvenirs de l'echelle d'avant");
            }
            assert_eq!(j.echelle, Echelle::Galaxie);
            assert!(j.passer_echelle_suivante().is_err(), "la galaxie est la derniere echelle de la demo");
        }
    }

    #[test]
    fn systeme_solaire_planetes_en_orbite() {
        let j = jusqu_a(8, 3, Echelle::Systeme);
        let soleil = j.etoile.expect("un soleil");
        // personne ne passe par le soleil
        for p in &j.liaisons.as_ref().unwrap().liens {
            assert!(p.cases.iter().all(|c| c.distance(soleil) > 3));
        }
        assert_eq!(j.villes[0].nom, format!("Planete {} (capitale)", j.nom_capitale));
        // ta planete contient ton continent : de la terre ET de la mer
        let (c, r) = j.zone_capitale.unwrap();
        let disque = c.disque(r);
        let mer = disque.iter().filter(|x| j.carte.terrain(**x) == crate::carte::Terrain::Ocean).count();
        assert!(mer > 10 && mer < disque.len() - 10, "terre et mer sur ta planete ({mer}/{})", disque.len());
    }

    #[test]
    fn ia_joue_dans_l_espace() {
        for fin in [Echelle::Systeme, Echelle::Secteur] {
            let mut j = jusqu_a(21, 5, fin);
            let min = j.attaque_min_ia;
            for _ in 0..(64 * 600) {
                j.tick();
                assert!(j.armees.iter().all(|a| a.proprio == Proprio::Joueur || a.soldats >= min));
            }
            let prises = (0..5).map(|id| j.nb_villes(Proprio::Ia(id))).sum::<usize>();
            assert!(prises > 5, "{fin:?} : les IA doivent conquerir ({prises})");
        }
    }
}
