//! Couleurs des nations : le joueur choisit la sienne (Settings), les IA prennent
//! les couleurs les plus differentes de celle du joueur.

pub struct Teinte {
    pub nom: &'static str,    // nom dans les Settings ("Bleu royal")
    pub nom_ia: &'static str, // nom d'une IA de cette couleur ("IA bleue")
    pub rgb: [f32; 3],
}

const fn t(nom: &'static str, nom_ia: &'static str, r: f32, g: f32, b: f32) -> Teinte {
    Teinte { nom, nom_ia, rgb: [r, g, b] }
}

/// Toutes les couleurs de nation. La 0 (bleu royal) est la couleur du joueur par defaut.
pub const PALETTE: [Teinte; 13] = [
    t("Bleu royal", "bleu royal", 0.255, 0.412, 0.882),
    t("Orange", "orange", 0.95, 0.55, 0.12),
    t("Rouge", "rouge", 0.92, 0.25, 0.25),
    t("Violet", "violette", 0.68, 0.40, 0.98),
    t("Rose", "rose", 1.0, 0.45, 0.78),
    t("Cyan", "cyan", 0.20, 0.92, 0.92),
    t("Jaune", "jaune", 1.0, 0.90, 0.20),
    t("Blanc", "blanche", 0.96, 0.96, 0.96),
    t("Marron", "marron", 0.62, 0.42, 0.25),
    t("Lime", "lime", 0.65, 1.0, 0.30),
    t("Bordeaux", "bordeaux", 0.60, 0.10, 0.25),
    t("Bleu ciel", "bleu ciel", 0.45, 0.78, 1.0),
    t("Turquoise", "turquoise", 0.10, 0.65, 0.60),
];

/// En dessous de cet ecart, deux couleurs se ressemblent trop.
pub const ECART_MIN: f32 = 0.5;

pub fn ecart(a: usize, b: usize) -> f32 {
    let (x, y) = (PALETTE[a].rgb, PALETTE[b].rgb);
    ((x[0] - y[0]).powi(2) + (x[1] - y[1]).powi(2) + (x[2] - y[2]).powi(2)).sqrt()
}

/// Couleurs des `n` IA (index dans PALETTE) : jamais celle du joueur, et d'abord celles
/// qui ne lui ressemblent pas. S'il en faut plus, on prend les ressemblantes,
/// de la plus differente a la plus proche.
pub fn couleurs_ia(joueur: usize, n: usize) -> Vec<usize> {
    let joueur = joueur.min(PALETTE.len() - 1);
    let autres: Vec<usize> = (0..PALETTE.len()).filter(|&i| i != joueur).collect();
    let mut loin: Vec<usize> = autres.iter().copied().filter(|&i| ecart(i, joueur) >= ECART_MIN).collect();
    let mut proches: Vec<usize> = autres.iter().copied().filter(|&i| ecart(i, joueur) < ECART_MIN).collect();
    proches.sort_by(|&a, &b| ecart(b, joueur).total_cmp(&ecart(a, joueur)));
    loin.extend(proches);
    loin.truncate(n);
    loin
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ia_jamais_de_la_couleur_du_joueur() {
        for j in 0..PALETTE.len() {
            let c = couleurs_ia(j, 10);
            assert_eq!(c.len(), 10);
            assert!(!c.contains(&j));
            let mut u = c.clone();
            u.sort();
            u.dedup();
            assert_eq!(u.len(), 10, "couleurs d'IA toutes differentes");
            // jusqu'a 5 IA : aucune ne ressemble au joueur
            for &i in &c[..5] {
                assert!(ecart(i, j) >= ECART_MIN, "{} ressemble a {}", PALETTE[i].nom, PALETTE[j].nom);
            }
        }
        // bleu royal par defaut : ni bleu ciel ni violet chez les 5 premieres IA
        let c = couleurs_ia(0, 5);
        assert!(!c.contains(&11) && !c.contains(&3));
    }
}
