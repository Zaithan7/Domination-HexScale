# Hex Conquest — Démo V0

Jeu de conquête solo, hors ligne, sur une île hexagonale. Écrit en Rust avec macroquad.

```powershell
cargo run --release   # jouer
cargo test            # tests des règles
```

- Stats des villes et réglages : `config/config.toml` (modifiable sans recompiler).
- Règles, roadmap et avancement : `../Gestion de projet/`.

Mode capture (pour les tests) : `HEXC_CAPTURE=capture.png` règle le commandant, lance une attaque, enregistre l'écran et quitte.
