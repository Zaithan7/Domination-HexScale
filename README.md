# Domination HexScale

<img src="hex_conquest/assets/icone/icone.svg" width="96" alt="Icône de Domination HexScale">

Jeu de stratégie et de conquête sur cartes hexagonales, en solo et hors ligne, écrit en Rust (macroquad).

- **Échelle 1, l'île** : 25 villes, contre 1, 3, 5 ou 10 IA en chacun pour soi (10 IA lentes par défaut).
- **Échelle 2, l'archipel** : une fois l'île conquise, on dézoome. Ton île devient une île parmi 25, reliées par des ponts, et garde tout son rendement.
- **Échelle 3, le continent** : l'archipel, avec sa mer, devient un territoire parmi 25, au cœur d'une mer intérieure façon Méditerranée.
- **Échelle 4, le système solaire** : ton continent devient ta planète, parmi 25 sur leurs orbites autour d'un soleil.
- **Échelle 5, le secteur** : ton système parmi 25, avec des nébuleuses qui bloquent les routes.
- **Échelle 6, la galaxie, la fin** : ton secteur conquis est copié 5 fois autour du noyau (125 systèmes). Au centre, le **boss**, seul : son noyau part du niveau 50, avec une garnison deux fois plus grosse que ton armée. Prends le noyau pour gagner.

Tes villes montent jusqu'au niveau 100, vite au début (une ville seule passe de 1 à 10 en 5 s) puis de plus en plus lentement. Les IA, elles, sont plafonnées à 10, 15, 25, 50, 75 puis 100 selon l'échelle, et attaquent sur plus de fronts à la fois.

Le code et les instructions sont dans [`hex_conquest/`](hex_conquest/README.md).
