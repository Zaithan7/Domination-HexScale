//! Sons du jeu : des effets libres de droits (CC0), integres a l'exe.
//!
//! Sources (voir assets/sons/CREDITS.md) :
//! - Kenney, "Interface Sounds" et "Sci-fi Sounds" (CC0) : https://kenney.nl
//! - artisticdude, "RPG Sound Pack" (CC0) : https://opengameart.org/content/rpg-sound-pack

use std::cell::{Cell, RefCell};

use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};
use macroquad::time::get_time;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Son {
    Clic,
    Envoi,
    Combat,
    Capture,
    Perte,
    Amelioration,
    Point,
    Victoire,
    Defaite,
    Dezoom,
    // variantes de l'espace
    EnvoiEspace,
    CombatEspace,
}

const TOUS: [Son; 12] = [
    Son::Clic,
    Son::Envoi,
    Son::Combat,
    Son::Capture,
    Son::Perte,
    Son::Amelioration,
    Son::Point,
    Son::Victoire,
    Son::Defaite,
    Son::Dezoom,
    Son::EnvoiEspace,
    Son::CombatEspace,
];

impl Son {
    fn fichier(self) -> &'static [u8] {
        match self {
            Son::Clic => include_bytes!("../assets/sons/clic.ogg"),
            Son::Envoi => include_bytes!("../assets/sons/envoi.wav"),
            Son::Combat => include_bytes!("../assets/sons/combat.wav"),
            Son::Capture => include_bytes!("../assets/sons/capture.ogg"),
            Son::Perte => include_bytes!("../assets/sons/perte.ogg"),
            Son::Amelioration => include_bytes!("../assets/sons/amelioration.ogg"),
            Son::Point => include_bytes!("../assets/sons/point.ogg"),
            Son::Victoire => include_bytes!("../assets/sons/victoire.ogg"),
            Son::Defaite => include_bytes!("../assets/sons/defaite.ogg"),
            Son::Dezoom => include_bytes!("../assets/sons/dezoom.ogg"),
            Son::EnvoiEspace => include_bytes!("../assets/sons/envoi_espace.ogg"),
            Son::CombatEspace => include_bytes!("../assets/sons/combat_espace.ogg"),
        }
    }

    /// Volume propre a chaque son (certains sont plus forts que d'autres).
    fn gain(self) -> f32 {
        match self {
            Son::Clic => 0.5,
            Son::Envoi | Son::EnvoiEspace => 0.45,
            Son::Combat | Son::CombatEspace => 0.4,
            Son::Amelioration => 0.35,
            _ => 0.7,
        }
    }
}

thread_local! {
    static BANQUE: RefCell<Vec<Option<Sound>>> = const { RefCell::new(Vec::new()) };
    static DERNIER: RefCell<Vec<f64>> = RefCell::new(vec![-1.0; TOUS.len()]);
    static VOLUME: Cell<f32> = const { Cell::new(0.6) };
}

/// Charge tous les sons (une fois, au lancement). Un son illisible est ignore, le jeu continue.
pub async fn charger() {
    let mut sons = Vec::new();
    for s in TOUS {
        sons.push(load_sound_from_bytes(s.fichier()).await.ok());
    }
    let ok = sons.iter().filter(|s| s.is_some()).count();
    let illisibles: Vec<String> = TOUS.iter().zip(&sons).filter(|(_, s)| s.is_none()).map(|(n, _)| format!("{n:?}")).collect();
    crate::journal(&format!("sons charges : {ok}/{} {}", TOUS.len(), if illisibles.is_empty() { String::new() } else { format!("(illisibles : {})", illisibles.join(", ")) }));
    BANQUE.with(|b| *b.borrow_mut() = sons);
}

/// Volume general, de 0.0 (muet) a 1.0.
pub fn regler_volume(v: f32) {
    VOLUME.with(|x| x.set(v.clamp(0.0, 1.0)));
}

/// Joue un son. Le meme son ne repart pas avant 90 ms (pas de mur de bruit en vitesse x5).
pub fn jouer(s: Son) {
    let volume = VOLUME.with(|v| v.get()) * s.gain();
    if volume <= 0.0 {
        return;
    }
    let i = TOUS.iter().position(|x| *x == s).unwrap();
    let maintenant = get_time();
    let trop_tot = DERNIER.with(|d| {
        let mut d = d.borrow_mut();
        let tot = maintenant - d[i] < 0.09;
        if !tot {
            d[i] = maintenant;
        }
        tot
    });
    if trop_tot {
        return;
    }
    BANQUE.with(|b| {
        if let Some(Some(son)) = b.borrow().get(i) {
            play_sound(son, PlaySoundParams { looped: false, volume });
        }
    });
}

/// Diagnostic : un son toutes les 0,6 s, a plein volume.
pub fn tester(t: f64) {
    thread_local! { static PROCHAIN: Cell<f64> = const { Cell::new(0.5) }; static N: Cell<usize> = const { Cell::new(0) }; }
    if t < PROCHAIN.with(|p| p.get()) {
        return;
    }
    PROCHAIN.with(|p| p.set(t + 0.6));
    let n = N.with(|n| { let v = n.get(); n.set(v + 1); v });
    let s = TOUS[n % TOUS.len()];
    BANQUE.with(|b| {
        if let Some(Some(son)) = b.borrow().get(n % TOUS.len()) {
            play_sound(son, PlaySoundParams { looped: false, volume: 1.0 });
            crate::journal(&format!("test : {s:?} joue"));
        }
    });
}
