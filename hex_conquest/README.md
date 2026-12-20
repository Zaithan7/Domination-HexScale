# Domination HexScale — Démo

Jeu de conquête solo, hors ligne, à échelles : une île hexagonale, puis un archipel relié par des ponts, un continent façon Méditerranée, et enfin l'espace : système solaire, secteur, puis la galaxie et son boss. Écrit en Rust avec macroquad.

```powershell
cargo run --release   # jouer
cargo test            # tests des règles
```

Exe Windows depuis WSL :

```bash
./publier_windows.sh
```

Le script compile l'exe et le publie dans `%USERPROFILE%\Jeux\Domination HexScale\`, avec un raccourci sur le Bureau. Lancé depuis le dossier WSL (`\\wsl.localhost\...`), Windows prend l'exe pour un fichier réseau et affiche un avertissement de sécurité. Tes réglages et tes stats ne sont jamais écrasés.

L'icône du jeu est dans `assets/icone/` : `icone.svg` est la source, et `generer.sh` refait l'`.ico` de l'exe et les images de la fenêtre.

## Commandes

| Touche | Action |
|---|---|
| Clic sur ta ville, puis clic sur la cible | envoyer des soldats |
| **1** ou **Espace** | pause |
| **2 / 3 / 4** | vitesse 1 / 2 / 3 (×3, ×5, ×7) |
| **Tab** | % des soldats envoyés (25, 50, 75, 100) |
| **C** | fenêtre du commandant (le jeu se met en pause) |
| **U / R / L** | améliorer / regrouper ici / niveaux automatiques |
| **V** | recentrer la carte |
| **Échap** | désélectionner, puis menu pause |

## Commandant, équipement et coffres

- **7 stats** à monter avec les points de niveau : Attaque, Défense, XP, Récupération, Revenus, Vitesse, Chance.
- **5 emplacements** : Casque (XP), Plastron (défense), Arme (dégâts), Pantalon (revenus), Bottes (vitesse).
- **8 raretés** : blanc 5 %, vert 10 %, bleu 15 %, jaune 20 %, rose 30 %, violet 45 %, rouge 65 %, noir 100 %.
- **Coffres** : un coffre apparaît régulièrement sur un lieu ennemi ; prends le lieu pour l'ouvrir. La Chance améliore les tirages, et à 100 un coffre donne 3 objets.
- **Recyclage** : clic droit sur un objet de l'inventaire pour le changer en pièces orange (Blanc 1 … Noir 8). Avec les pièces, achète un coffre : 10, 13, 15, 17, 20, 25, 30, 35, 50, 60, 75, 90, puis 100.

## Échelles

- Tout conquis → **Entrée** pour dézoomer vers l'échelle suivante (île → archipel → continent → système solaire → secteur → galaxie). **F1** : test, toute la carte passe à toi.
- **Niveau max** : tes villes 100 à toutes les échelles ; les IA 10, 15, 25, 50, 75 puis 100. **Attaques en même temps par IA** : 1, 1, 2, 2, 2, puis 3 pour le boss.
- **Rythme des améliorations** (section `[amelioration]` de `config.toml`) : une ville seule passe de 1 à 10 en 5 s, puis 5 s, 7 s, 8 s… par niveau (niveau 25 en 3 min 19, niveau 100 en 1 h 16). On part sans or.
- **On attaque partout** sur l'île, le continent et le système solaire. Sur l'archipel, seulement par les ponts ; dans le secteur et la galaxie, par les routes.
- **La galaxie** : ton secteur ×5 autour du noyau. Le boss part seul du noyau : niveau 50 (jusqu'à 125), garnison de 2× ton armée, production ×10. Prendre le noyau = victoire.
- **Les IA** : quand tu mènes, elles s'allient contre toi (coalition). À partir de l'archipel, elles dépensent aussi leur or pour s'améliorer, comme toi.
- **F11** : plein écran / fenêtré. Couleur de ta nation dans Settings (bleu royal par défaut) ; les régions possédées sont recouvertes de la couleur de leur nation à 50 %.

- Stats des villes et réglages : `config/config.toml` (modifiable sans recompiler).
- Tes parties sont notées dans `config/mes_parties.csv` (une ligne par échelle finie) et `config/mes_parties_suivi.csv` (un relevé toutes les 10 s de jeu).

Mode capture (pour les tests) : `HEXC_CAPTURE=capture.png` règle le commandant, lance une attaque, enregistre l'écran et quitte.
