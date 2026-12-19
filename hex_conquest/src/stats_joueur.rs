//! Tes stats, enregistrees a chaque partie, a cote de l'exe :
//! - `config/mes_parties.csv`       : une ligne par echelle finie (gagnee, perdue ou abandonnee)
//! - `config/mes_parties_suivi.csv` : une ligne toutes les 10 s de jeu
//! Lues par `Gestion de projet/Data/graphiques.py` pour comparer tes parties a celles du bot.

use std::io::Write as _;

use crate::commandant::STATS;
use crate::jeu::{Jeu, Proprio};

const FICHIER_FIN: &str = "mes_parties.csv";
const FICHIER_SUIVI: &str = "mes_parties_suivi.csv";
const ENTETE_FIN: &str = "date,partie,seed,nb_ia,echelle,nom_echelle,issue,temps_jeu_s,temps_reel_s,vitesse_moy,lieux_a_toi,lieux_total,niveau_commandant,attaque,defense,xp,recuperation,revenus,vitesse,chance,coffres,meilleure_rarete,soldats_recuperes,temps_jeu_total_s,temps_reel_total_s,coffres_achetes,objets_recycles,pieces,vitesse_ia,attaques_max_ia";
const ENTETE_SUIVI: &str = "date,partie,echelle,temps_jeu_total_s,temps_jeu_echelle_s,temps_reel_echelle_s,lieux_a_toi,lieux_total,prod_or_s,niveau_commandant,coffres";

pub struct Suivi {
    /// identifiant de la partie : l'heure de depart (secondes depuis 1970)
    pub partie: u64,
    /// temps reel joue (hors pause) dans l'echelle en cours, en secondes
    pub temps_reel: f64,
    temps_reel_avant: f64,
    debut_jeu_echelle: f64,
    prochain_releve: f64,
    fin_ecrite: bool,
    /// faux en mode capture (tests d'affichage) : rien n'est ecrit
    actif: bool,
    dossier: std::path::PathBuf,
}

impl Suivi {
    pub fn nouveau() -> Suivi {
        Suivi {
            partie: maintenant(),
            temps_reel: 0.0,
            temps_reel_avant: 0.0,
            debut_jeu_echelle: 0.0,
            prochain_releve: 0.0,
            fin_ecrite: false,
            actif: std::env::var("HEXC_CAPTURE").is_err(),
            dossier: crate::config::dossier_config(),
        }
    }

    /// A chaque image : un releve toutes les 10 s de jeu, et la ligne de fin quand l'echelle est gagnee ou perdue.
    pub fn mettre_a_jour(&mut self, jeu: &Jeu) {
        if jeu.temps_total >= self.prochain_releve {
            self.prochain_releve = jeu.temps_total + 10.0;
            self.ecrire(FICHIER_SUIVI, ENTETE_SUIVI, &self.ligne_suivi(jeu));
        }
        if !self.fin_ecrite && (jeu.gagne() || jeu.perdu()) {
            self.fin(jeu, if jeu.gagne() { "gagne" } else { "perdu" });
        }
    }

    /// Apres un dezoom : nouvelle echelle, nouveaux compteurs.
    pub fn nouvelle_echelle(&mut self, jeu: &Jeu) {
        self.temps_reel_avant += self.temps_reel;
        self.temps_reel = 0.0;
        self.debut_jeu_echelle = jeu.temps_total;
        self.fin_ecrite = false;
    }

    /// Tu quittes l'echelle en cours (nouvelle partie, menu Jouer, fermeture du jeu).
    pub fn abandon(&mut self, jeu: &Jeu) {
        if !self.fin_ecrite && jeu.temps_total - self.debut_jeu_echelle > 1.0 {
            self.fin(jeu, "abandon");
        }
    }

    fn fin(&mut self, jeu: &Jeu, issue: &str) {
        self.fin_ecrite = true;
        let ligne = self.ligne_fin(jeu, issue);
        self.ecrire(FICHIER_FIN, ENTETE_FIN, &ligne);
    }

    pub fn ligne_fin(&self, jeu: &Jeu, issue: &str) -> String {
        let temps_jeu = jeu.temps_total - self.debut_jeu_echelle;
        let vitesse = if self.temps_reel > 0.0 { temps_jeu / self.temps_reel } else { 0.0 };
        let stats: Vec<String> = STATS.iter().map(|s| jeu.stat(*s).to_string()).collect();
        let meilleure = jeu.commandant.equipement.iter().flatten().chain(jeu.commandant.inventaire.iter()).map(|o| o.rarete).max();
        format!(
            "{},{},{},{},{},{},{},{:.0},{:.0},{:.2},{},{},{},{},{},{},{:.0},{:.0},{:.0},{},{},{},{},{}",
            date_utc(maintenant()),
            self.partie,
            jeu.seed,
            jeu.nb_ia,
            jeu.echelle.numero(),
            jeu.echelle.nom(),
            issue,
            temps_jeu,
            self.temps_reel,
            vitesse,
            jeu.nb_villes(Proprio::Joueur),
            jeu.villes.len(),
            jeu.commandant.niveau,
            stats.join(","),
            jeu.commandant.coffres_ouverts,
            meilleure.map_or("aucune", |r| r.nom()),
            jeu.commandant.recuperes,
            jeu.temps_total,
            self.temps_reel_avant + self.temps_reel,
            jeu.commandant.coffres_achetes,
            jeu.commandant.recycles,
            jeu.commandant.pieces,
            crate::reglages::VITESSES_IA.iter().find(|v| v.1 == jeu.cfg.ia.reflexion_s).map_or("autre", |v| v.0),
            jeu.cfg.ia.attaques_max,
        )
    }

    fn ligne_suivi(&self, jeu: &Jeu) -> String {
        format!(
            "{},{},{},{:.0},{:.0},{:.0},{},{},{:.3e},{},{}",
            date_utc(maintenant()),
            self.partie,
            jeu.echelle.numero(),
            jeu.temps_total,
            jeu.temps_total - self.debut_jeu_echelle,
            self.temps_reel,
            jeu.nb_villes(Proprio::Joueur),
            jeu.villes.len(),
            jeu.prod_totale().1,
            jeu.commandant.niveau,
            jeu.commandant.coffres_ouverts
        )
    }

    fn ecrire(&self, fichier: &str, entete: &str, ligne: &str) {
        if !self.actif {
            return;
        }
        let chemin = self.dossier.join(fichier);
        let nouveau = !chemin.exists();
        if !nouveau {
            entete_a_jour(&chemin, entete);
        }
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&chemin) {
            if nouveau {
                let _ = writeln!(f, "{entete}");
            }
            let _ = writeln!(f, "{ligne}");
        }
    }
}

/// Un fichier ecrit par une ancienne version : si la nouvelle en-tete ne fait qu'ajouter des
/// colonnes a la fin, on remplace la premiere ligne (les anciennes lignes restent lisibles).
fn entete_a_jour(chemin: &std::path::Path, entete: &str) {
    use std::io::BufRead;
    let Ok(f) = std::fs::File::open(chemin) else { return };
    let mut premiere = String::new();
    if std::io::BufReader::new(f).read_line(&mut premiere).is_err() {
        return;
    }
    let premiere = premiere.trim_end();
    if premiere.is_empty() || premiere == entete || !entete.starts_with(premiere) {
        return;
    }
    if let Ok(txt) = std::fs::read_to_string(chemin) {
        let reste = txt.split_once('\n').map_or("", |(_, r)| r);
        let _ = std::fs::write(chemin, format!("{entete}\n{reste}"));
    }
}

fn maintenant() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// « 2026-12-19 18:42:07 » (heure UTC), sans dependance.
pub fn date_utc(secs: u64) -> String {
    let jours = (secs / 86_400) as i64;
    let s = secs % 86_400;
    // jours depuis 1970 -> date civile (algorithme de Howard Hinnant)
    let z = jours + 719_468;
    let ere = z.div_euclid(146_097);
    let doe = z - ere * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + ere * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02}", s / 3600, (s / 60) % 60, s % 60)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn date_lisible() {
        assert_eq!(date_utc(0), "1970-01-01 00:00:00");
        assert_eq!(date_utc(1_797_000_000), "2026-12-11 14:40:00");
    }

    #[test]
    fn ligne_de_fin_complete() {
        let (cfg, _) = Config::charger();
        let j = Jeu::nouveau(cfg, 3);
        let mut s = Suivi::nouveau();
        s.actif = false;
        s.temps_reel = 120.0;
        let l = s.ligne_fin(&j, "abandon");
        assert_eq!(l.split(',').count(), ENTETE_FIN.split(',').count(), "{l}");
        assert!(l.contains(",abandon,"));
    }

    #[test]
    fn ancien_fichier_garde_ses_lignes() {
        let dir = std::env::temp_dir().join(format!("hexc_entete_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let chemin = dir.join("x.csv");
        std::fs::write(&chemin, "a,b\n1,2\n").unwrap();
        entete_a_jour(&chemin, "a,b,c");
        assert_eq!(std::fs::read_to_string(&chemin).unwrap(), "a,b,c\n1,2\n");
        entete_a_jour(&chemin, "x,y"); // en-tete differente : on ne touche a rien
        assert_eq!(std::fs::read_to_string(&chemin).unwrap(), "a,b,c\n1,2\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn ecrit_tes_parties() {
        let (cfg, _) = Config::charger();
        let mut j = Jeu::nouveau(cfg, 1);
        let dir = std::env::temp_dir().join(format!("hexc_stats_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut s = Suivi::nouveau();
        s.actif = true;
        s.dossier = dir.clone();
        for _ in 0..(25 * 64) {
            j.tick();
            s.temps_reel += 1.0 / 64.0;
            s.mettre_a_jour(&j);
        }
        s.abandon(&j);
        s.abandon(&j); // une seule ligne de fin par echelle
        let fin = std::fs::read_to_string(dir.join(FICHIER_FIN)).unwrap();
        let suivi = std::fs::read_to_string(dir.join(FICHIER_SUIVI)).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(fin.lines().count(), 2, "entete + 1 ligne :\n{fin}");
        assert!(fin.lines().next().unwrap().starts_with("date,partie"));
        assert_eq!(suivi.lines().count(), 1 + 3, "releves a 0, 10 et 20 s :\n{suivi}");
    }
}
