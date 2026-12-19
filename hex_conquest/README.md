# Domination HexScale — Démo

Jeu de conquête solo, hors ligne, à échelles : une île hexagonale, puis un archipel relié par des ponts, un continent façon Méditerranée, et enfin l'espace : système solaire, secteur, galaxie, univers. Écrit en Rust avec macroquad.

```powershell
cargo run --release   # jouer
cargo test            # tests des règles
# exe Windows depuis WSL :
cargo build --release --target x86_64-pc-windows-gnu
```

- Tout conquis → **Entrée** pour dézoomer vers l'échelle suivante (île → archipel → continent → système solaire → secteur → galaxie → univers). **F1** : test, toute la carte passe à toi.
- **F11** : plein écran / fenêtré. Couleur de ta nation dans Settings (bleu royal par défaut) ; les régions possédées sont recouvertes de la couleur de leur nation à 50 %.

- Stats des villes et réglages : `config/config.toml` (modifiable sans recompiler).

Mode capture (pour les tests) : `HEXC_CAPTURE=capture.png` règle le commandant, lance une attaque, enregistre l'écran et quitte.
