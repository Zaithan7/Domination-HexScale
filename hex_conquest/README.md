# Domination HexScale — Démo

Jeu de conquête solo, hors ligne, à échelles : une île hexagonale, puis un archipel relié par des ponts. Écrit en Rust avec macroquad.

```powershell
cargo run --release   # jouer
cargo test            # tests des règles
# exe Windows depuis WSL :
cargo build --release --target x86_64-pc-windows-gnu
```

- Île conquise → **Entrée** pour dézoomer vers l'archipel. **F1** : test, toute l'île passe à toi.

- Stats des villes et réglages : `config/config.toml` (modifiable sans recompiler).
- Règles, roadmap et avancement : `../Gestion de projet/`.

Mode capture (pour les tests) : `HEXC_CAPTURE=capture.png` règle le commandant, lance une attaque, enregistre l'écran et quitte.
