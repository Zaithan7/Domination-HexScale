//! Carte hexagonale : generation de l'ile (plaine / ocean) et recherche de chemin.
//! Hexagones "pointe en haut", coordonnees offset "odd-r" (lignes impaires decalees).

use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

use crate::alea::Alea;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Terrain {
    Plaine,
    Ocean,
    Montagne, // infranchissable, contournee comme l'ocean
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Case {
    pub col: i32,
    pub row: i32,
}

impl Case {
    pub fn new(col: i32, row: i32) -> Self {
        Case { col, row }
    }

    fn cube(self) -> (i32, i32, i32) {
        let q = self.col - (self.row - (self.row & 1)) / 2;
        let r = self.row;
        (q, r, -q - r)
    }

    /// Distance en nombre de cases.
    pub fn distance(self, o: Case) -> i32 {
        let (a, b, c) = self.cube();
        let (x, y, z) = o.cube();
        ((a - x).abs() + (b - y).abs() + (c - z).abs()) / 2
    }

    pub fn voisins(self) -> [Case; 6] {
        const PAIR: [(i32, i32); 6] = [(1, 0), (0, -1), (-1, -1), (-1, 0), (-1, 1), (0, 1)];
        const IMPAIR: [(i32, i32); 6] = [(1, 0), (1, -1), (0, -1), (-1, 0), (0, 1), (1, 1)];
        let t = if self.row & 1 == 0 { &PAIR } else { &IMPAIR };
        t.map(|(dc, dr)| Case::new(self.col + dc, self.row + dr))
    }

    fn depuis_cube(q: i32, r: i32) -> Case {
        Case::new(q + (r - (r & 1)) / 2, r)
    }

    /// Case qui contient le point monde (x, y) (inverse de `centre`).
    pub fn depuis_monde(x: f32, y: f32, taille: f32) -> Case {
        let fq = (3f32.sqrt() / 3.0 * x - y / 3.0) / taille;
        let fr = (2.0 / 3.0 * y) / taille;
        let fs = -fq - fr;
        let (mut q, mut r, s) = (fq.round(), fr.round(), fs.round());
        let (dq, dr, ds) = ((q - fq).abs(), (r - fr).abs(), (s - fs).abs());
        if dq > dr && dq > ds {
            q = -r - s;
        } else if dr > ds {
            r = -q - s;
        }
        Case::depuis_cube(q as i32, r as i32)
    }

    /// Toutes les cases a `r` cases au plus de celle-ci.
    pub fn disque(self, r: i32) -> Vec<Case> {
        let mut v = Vec::new();
        for row in (self.row - r)..=(self.row + r) {
            for col in (self.col - r - 1)..=(self.col + r + 1) {
                let c = Case::new(col, row);
                if c.distance(self) <= r {
                    v.push(c);
                }
            }
        }
        v
    }

    /// Ligne droite de cases de `self` a `o` (incluses), sans trou : sert a tracer les ponts.
    pub fn ligne(self, o: Case) -> Vec<Case> {
        let n = self.distance(o);
        let (a, b, c) = self.cube();
        let (x, y, z) = o.cube();
        // petit decalage pour ne jamais tomber pile entre deux cases
        let (a, b, c) = (a as f64 + 1e-6, b as f64 + 2e-6, c as f64 - 3e-6);
        (0..=n)
            .map(|i| {
                let t = if n == 0 { 0.0 } else { i as f64 / n as f64 };
                let (fq, fr, fs) = (a + (x as f64 - a) * t, b + (y as f64 - b) * t, c + (z as f64 - c) * t);
                let (mut q, mut r, s) = (fq.round(), fr.round(), fs.round());
                let (dq, dr, ds) = ((q - fq).abs(), (r - fr).abs(), (s - fs).abs());
                if dq > dr && dq > ds {
                    q = -r - s;
                } else if dr > ds {
                    r = -q - s;
                }
                Case::depuis_cube(q as i32, r as i32)
            })
            .collect()
    }

    /// Centre de la case en coordonnees monde (taille = rayon de l'hexagone).
    pub fn centre(self, taille: f32) -> (f32, f32) {
        let x = taille * 3f32.sqrt() * (self.col as f32 + 0.5 * (self.row & 1) as f32);
        let y = taille * 1.5 * self.row as f32;
        (x, y)
    }
}

#[derive(Clone)]
pub struct Carte {
    pub largeur: i32,
    pub hauteur: i32,
    pub cases: Vec<Terrain>,
}

impl Carte {
    pub fn dans(&self, c: Case) -> bool {
        c.col >= 0 && c.row >= 0 && c.col < self.largeur && c.row < self.hauteur
    }

    pub fn terrain(&self, c: Case) -> Terrain {
        if self.dans(c) {
            self.cases[(c.row * self.largeur + c.col) as usize]
        } else {
            Terrain::Ocean
        }
    }

    pub fn est_plaine(&self, c: Case) -> bool {
        self.terrain(c) == Terrain::Plaine
    }

    pub fn toutes_les_cases(&self) -> impl Iterator<Item = Case> + '_ {
        (0..self.hauteur).flat_map(move |r| (0..self.largeur).map(move |c| Case::new(c, r)))
    }

    /// Genere une ile : bruit lisse + attenuation vers les bords, puis on garde
    /// uniquement le plus grand bloc de terre (une seule ile, tout est relie).
    pub fn generer_ile(largeur: i32, hauteur: i32, montagnes_pct: f32, alea: &mut Alea) -> Carte {
        let bruit = Bruit::new(alea, 6);
        let bruit_fin = Bruit::new(alea, 12);
        let mut cases = vec![Terrain::Ocean; (largeur * hauteur) as usize];
        for r in 0..hauteur {
            for c in 0..largeur {
                let nx = c as f32 / (largeur - 1) as f32;
                let ny = r as f32 / (hauteur - 1) as f32;
                let dx = (nx - 0.5) * 2.0;
                let dy = (ny - 0.5) * 2.0;
                let d = (dx * dx + dy * dy).sqrt(); // 0 au centre, ~1.4 aux coins
                let n = bruit.valeur(nx, ny) * 0.65 + bruit_fin.valeur(nx, ny) * 0.35;
                let h = n * 0.9 + (1.0 - d) * 0.85;
                // bord de carte toujours en ocean
                let bord = c == 0 || r == 0 || c == largeur - 1 || r == hauteur - 1;
                if h > 0.62 && !bord {
                    cases[(r * largeur + c) as usize] = Terrain::Plaine;
                }
            }
        }
        let mut carte = Carte { largeur, hauteur, cases };
        carte.garder_plus_grande_ile();
        carte.ajouter_montagnes(montagnes_pct, alea);
        carte
    }

    /// Transforme une partie des plaines en montagnes (chaines regroupees grace au bruit).
    fn ajouter_montagnes(&mut self, pct: f32, alea: &mut Alea) {
        if pct <= 0.0 {
            return;
        }
        let bruit = Bruit::new(alea, 9);
        let mut terres: Vec<(f32, usize)> = Vec::new();
        for c in self.toutes_les_cases() {
            if !self.est_plaine(c) {
                continue;
            }
            // pas de montagne collee a l'ocean : on garde les cotes praticables
            if c.voisins().iter().any(|v| self.terrain(*v) == Terrain::Ocean) {
                continue;
            }
            let nx = c.col as f32 / (self.largeur - 1) as f32;
            let ny = c.row as f32 / (self.hauteur - 1) as f32;
            // "crete" : valeurs proches de 0.5 -> lignes de montagnes
            let crete = 1.0 - ((bruit.valeur(nx, ny) - 0.5).abs() * 2.0);
            terres.push((crete + alea.f32() * 0.15, (c.row * self.largeur + c.col) as usize));
        }
        let total = self.nb_plaines() as f32;
        let n = ((total * pct / 100.0) as usize).min(terres.len());
        terres.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, i) in terres.into_iter().take(n) {
            self.cases[i] = Terrain::Montagne;
        }
    }

    pub(crate) fn garder_plus_grande_ile(&mut self) {
        let mut vu = vec![false; self.cases.len()];
        let mut meilleure: Vec<Case> = Vec::new();
        for depart in self.toutes_les_cases().collect::<Vec<_>>() {
            let i = (depart.row * self.largeur + depart.col) as usize;
            if vu[i] || !self.est_plaine(depart) {
                continue;
            }
            let mut bloc = Vec::new();
            let mut file = VecDeque::from([depart]);
            vu[i] = true;
            while let Some(c) = file.pop_front() {
                bloc.push(c);
                for v in c.voisins() {
                    if self.est_plaine(v) {
                        let j = (v.row * self.largeur + v.col) as usize;
                        if !vu[j] {
                            vu[j] = true;
                            file.push_back(v);
                        }
                    }
                }
            }
            if bloc.len() > meilleure.len() {
                meilleure = bloc;
            }
        }
        self.cases.iter_mut().for_each(|t| *t = Terrain::Ocean);
        for c in meilleure {
            let i = (c.row * self.largeur + c.col) as usize;
            self.cases[i] = Terrain::Plaine;
        }
    }

    /// Regions : chaque case de terre (plaine ou montagne) est rattachee a la ville
    /// la plus proche en marchant sur la terre (`sources` = cases des villes).
    /// Renvoie, pour chaque case, l'index de la ville de sa region (None = ocean).
    pub fn regions(&self, sources: &[Case]) -> Vec<Option<usize>> {
        self.regions_noyau(sources, &[])
    }

    /// Comme `regions`, mais les cases de terre du `noyau` appartiennent d'office a la region 0
    /// (ta capitale : la carte conquise d'avant, en reduit).
    pub fn regions_noyau(&self, sources: &[Case], noyau: &[Case]) -> Vec<Option<usize>> {
        let idx = |c: Case| (c.row * self.largeur + c.col) as usize;
        let mut region = vec![None; self.cases.len()];
        let mut file = VecDeque::new();
        for &c in noyau {
            if self.dans(c) && self.terrain(c) != Terrain::Ocean && region[idx(c)].is_none() {
                region[idx(c)] = Some(0);
                file.push_back(c);
            }
        }
        for (i, &c) in sources.iter().enumerate() {
            if self.dans(c) && region[idx(c)].is_none() {
                region[idx(c)] = Some(i);
                file.push_back(c);
            }
        }
        while let Some(c) = file.pop_front() {
            let r = region[idx(c)];
            for v in c.voisins() {
                if self.dans(v) && self.terrain(v) != Terrain::Ocean && region[idx(v)].is_none() {
                    region[idx(v)] = r;
                    file.push_back(v);
                }
            }
        }
        region
    }

    /// Change le terrain d'une case (ignore les cases hors carte et le bord, toujours vide).
    pub fn poser(&mut self, c: Case, t: Terrain) {
        if c.col >= 1 && c.row >= 1 && c.col < self.largeur - 1 && c.row < self.hauteur - 1 {
            let i = (c.row * self.largeur + c.col) as usize;
            self.cases[i] = t;
        }
    }

    pub fn nb_plaines(&self) -> usize {
        self.cases.iter().filter(|t| **t == Terrain::Plaine).count()
    }

    /// Plus court chemin (A*) en ne passant QUE par des plaines : contourne l'ocean, les montagnes
    /// et toutes les cases ou `bloque` renvoie vrai (ex. les autres villes).
    pub fn chemin(&self, depart: Case, arrivee: Case, bloque: impl Fn(Case) -> bool) -> Option<Vec<Case>> {
        if !self.est_plaine(depart) || !self.est_plaine(arrivee) {
            return None;
        }
        let idx = |c: Case| (c.row * self.largeur + c.col) as usize;
        let mut cout = vec![i32::MAX; self.cases.len()];
        let mut parent: Vec<Option<Case>> = vec![None; self.cases.len()];
        let mut tas = BinaryHeap::new();
        cout[idx(depart)] = 0;
        // ordre (f, h) pour departager vers la cible
        tas.push(Reverse((depart.distance(arrivee), 0, depart.col, depart.row)));
        while let Some(Reverse((_, g, col, row))) = tas.pop() {
            let c = Case::new(col, row);
            if c == arrivee {
                let mut res = vec![c];
                let mut cur = c;
                while let Some(p) = parent[idx(cur)] {
                    res.push(p);
                    cur = p;
                }
                res.reverse();
                return Some(res);
            }
            if g > cout[idx(c)] {
                continue;
            }
            for v in c.voisins() {
                if !self.est_plaine(v) || (v != arrivee && bloque(v)) {
                    continue;
                }
                let ng = g + 1;
                if ng < cout[idx(v)] {
                    cout[idx(v)] = ng;
                    parent[idx(v)] = Some(c);
                    tas.push(Reverse((ng + v.distance(arrivee), ng, v.col, v.row)));
                }
            }
        }
        None
    }
}

/// Bruit de valeur simple (grille aleatoire + interpolation lissee).
struct Bruit {
    n: usize,
    grille: Vec<f32>,
}

impl Bruit {
    fn new(alea: &mut Alea, n: usize) -> Self {
        let grille = (0..(n + 1) * (n + 1)).map(|_| alea.f32()).collect();
        Bruit { n, grille }
    }

    fn valeur(&self, x: f32, y: f32) -> f32 {
        let fx = x * self.n as f32;
        let fy = y * self.n as f32;
        let x0 = (fx.floor() as usize).min(self.n - 1);
        let y0 = (fy.floor() as usize).min(self.n - 1);
        let tx = lisse(fx - x0 as f32);
        let ty = lisse(fy - y0 as f32);
        let g = |x: usize, y: usize| self.grille[y * (self.n + 1) + x];
        let a = g(x0, y0) + (g(x0 + 1, y0) - g(x0, y0)) * tx;
        let b = g(x0, y0 + 1) + (g(x0 + 1, y0 + 1) - g(x0, y0 + 1)) * tx;
        a + (b - a) * ty
    }
}

fn lisse(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depuis_monde_inverse_de_centre() {
        for row in -3..12 {
            for col in -3..12 {
                let c = Case::new(col, row);
                let (x, y) = c.centre(18.0);
                assert_eq!(Case::depuis_monde(x + 3.0, y - 2.0, 18.0), c);
            }
        }
    }
}
