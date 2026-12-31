# PIRATES REBORN - Pack artistique HD initial
Images originales générées spécifiquement pour Pirates Reborn, le 31/12/2026. Aucune reprise d'assets d'un jeu existant. Sources PNG conservées intactes. Voir manifest.json pour tailles, empreintes et modes.

## Intégration
Copier dans le worktree HD et conserver les anciens assets Port-Brise et audio. Les deux nouvelles illustrations sont destinées à l'accueil à quai et/ou au marché, selon le port réel. Conserver les proportions et mettre en cache le décodage. Ne pas les afficher comme sprites de monde.

Les atlas RGBA sont des sources et non des sprites prêts à l'emploi. Les cellules ne sont pas strictement régulières. Les rectangles ci-dessous (x0, y0, x1, y1 exclusifs) sont des repères manuels avec marge, à vérifier sur l'alpha avant extraction. Certaines bordures semi-transparentes demandent une vérification visuelle sur fond marin. Ne pas utiliser l'intégralité d'un atlas comme sprite.

### Navires
- Sloop voiles hautes : (210, 8, 500, 550)
- Sloop voiles basses : (770, 8, 1030, 550)
- Brig voiles hautes : (185, 550, 525, 1254)
- Brig voiles basses : (744, 550, 1060, 1254)
Les proues pointent vers le nord. Aligner le pivot sur le centre de la coque et conserver la même échelle entre les deux états. Le brig reste un asset de réserve : ne pas inventer de nouveau gameplay.

### Marché
- Sucre : (0, 115, 395, 605)
- Bois : (395, 155, 854, 605)
- Outils : (854, 115, 1254, 630)
- Or : (0, 710, 390, 1140)
- Tonneau : (400, 640, 800, 1150)
- Carte : (800, 640, 1254, 1150)
Adapter la taille au HUD, au marché ou au journal. Le tonneau peut servir de découverte en mer, si son angle convient.

### Décors
Planche de six clusters : palmiers, forêt tropicale, rochers, maisons, quai/entrepôt et phare. Vérifier les limites sur l'alpha. Réutiliser les positions déterministes existantes et ne pas changer les collisions.

## Validation attendue
Vérifier le rendu réel dans le jeu, les pivots, la lisibilité à taille de jeu, les bords alpha et les performances natif/Web. Aucune validation d'intégration ou acceptation artistique n'est présumée. Le pack n'inclut ni système de rendu ni nouvelles fonctionnalités.
