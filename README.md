# Domination HexScale

Jeu de stratégie et de conquête sur cartes hexagonales, en solo et hors ligne, écrit en Rust (macroquad).

- **Échelle 1, l'île** : 25 villes, contre 1, 3, 5 ou 10 IA en chacun pour soi.
- **Échelle 2, l'archipel** : une fois l'île conquise, on dézoome. Ton île devient une île parmi 25, reliées par des ponts, et garde tout son rendement.
- **Échelle 3, le continent** : l'archipel, avec sa mer, devient un territoire parmi 25, au cœur d'une mer intérieure façon Méditerranée.
- **Échelle 4, le système solaire** : ton continent devient ta planète, parmi 25 sur leurs orbites autour d'un soleil.
- **Échelle 5, le secteur** : ton système parmi 25, avec des nébuleuses qui bloquent les routes.
- **Échelle 6, la galaxie** : ton secteur parmi 25, sur les bras spiraux.
- **Échelle 7, l'univers** : ta galaxie parmi 25, en amas. La dernière.

Le code et les instructions sont dans [`hex_conquest/`](hex_conquest/README.md).
