# Pirates Reborn

Jeu indépendant en Rust sur [gotoo-pixel-engine (GPE)](https://github.com/gotoo77/gotoo-pixel-engine), héritier spirituel de **Pirates! sur Amstrad CPC**. Liberté de navigation, exploration maritime et aventure émergente constituent le cœur du projet. À terme, commerce, ressources, ports, factions, réputation, diplomatie, rencontres et carrière du capitaine pourraient se nourrir mutuellement : la profondeur doit venir des interactions entre systèmes simples.

Carte, graphismes, textes et données seront originaux. Aucun code ou asset propriétaire n'est repris ; une image DSK n'est pas nécessaire.

## Statut

**Pirates Reborn — Une mer à toucher**, sur `exp/pirates-dev-autonome-05`, dérivé de `exp/pirates-dev-autonome-04` (`84442e7983a87129cbd888ac84186d51abe63e21`). Toutes les interfaces visibles sont désormais actionnables au clavier/manette **et** au pointeur/tactile : menus, options audio/affichage/commandes, marché, taverne, HUD, carte, journal et briefing. Le jeu propose des contrôles tactiles GPE (`TouchControls`) pour la barre et les voiles, activés au premier toucher ou forçables dans `Options → Affichage → COMMANDES À L'ÉCRAN`, afin de jouer le premier voyage sans clavier en Web/WASM paysage. Le monde maritime est enrichi : îles à végétation zonée par île (canne, chantier, forge, forêt), mer à houle et hauts-fonds, panneau de port ancré et masquable, étiquettes de navires sans chevauchement, HUD compact et carte marine hachurée. Les règles économiques, de navigation, de collision, le trafic, les contrats et le pin GPE `9ea92c068795f4e924b4cb9dd50cbb9ff13d3ef5` sont préservés. Détails, captures avant/après, tests et mesures : [Une mer à toucher](docs/p8-une-mer-a-toucher.md) et [Règles d'intégration UI GPE](docs/gpe-ui-integration-rules.md).

### Lancer le candidat « Une mer à toucher »

```bash
cd /home/gduval/dev/pirates-dev-autonome-05 && cargo run --locked --release --bin pirates-reborn
```

Version Web locale :

```bash
cd /home/gduval/dev/pirates-dev-autonome-05 && python3 -B scripts/package_web.py && python3 -m http.server 8765 --bind 127.0.0.1 --directory dist
# ouvrir http://127.0.0.1:8765/
```

Commandes : clavier/manette inchangés (`Entrée`/Sud marché/confirmer, `E`/gâchette droite taverne, flèches barre/voiles, `Tab`/Nord achat-vente, `Échap`/Start pause-retour, `H` journal, `M` carte, `S` son, `R` nouvelle partie) ; souris/tactile : boutons du menu, options, marché, taverne, HUD, carte et journal, et contrôles virtuels de barre/voiles (`Auto`, `Visibles`, `Masquées`).

### Captures « Une mer à toucher »

![Mer et interface P05](docs/screenshots/go5-sea-port-brise.png)

[Menu principal](docs/screenshots/go5-main-menu.png) · [Port-Phare](docs/screenshots/go5-port-phare.png) · [Port-Anse](docs/screenshots/go5-port-anse.png) · [Marché](docs/screenshots/go5-market.png) · [Taverne](docs/screenshots/go5-tavern-basile.png) · [Carte](docs/screenshots/go5-chart.png) · [Journal](docs/screenshots/go5-journal.png) · [Commandes tactiles](docs/screenshots/go5-touch-landscape.png) · [Navigateur tactile - Port-Phare](docs/screenshots/go5-browser-touch-port-phare.png) · [Navigateur tactile - livraison](docs/screenshots/go5-browser-touch-delivered.png)

**Pirates Reborn — L'Archipel vivant**, sur `exp/pirates-dev-autonome-04`, dérivé de `exp/pirates-dev-autonome-03` (`a94bdc698335a8867c858bea1b53f204fd237ec2`). Le monde maritime vit désormais sans le joueur : **3 navires marchands autonomes** (La Belle-Brise, L'Étoile d'Anse, Le Vent de Phare) suivent des routes en points de passage vérifiées contre les terres, chargent et déchargent de vrais lots dans les stocks des ports, font réagir les prix et alimentent les rumeurs. À quai, la **taverne** (**E** / gâchette droite) permet de rencontrer Basile l'aubergiste, le marchand local, **Mara** la capitaine marchande et Elias le marin cartographe, avec des dialogues fondés sur les événements réellement enregistrés par la simulation. Mara propose un **contrat de livraison** facultatif : livrer 8 unités d'une marchandise à un autre port contre une prime fixe, en achetant le lot au marché normal. Les règles du commerce joueur, de navigation, de collision et le pin GPE `9ea92c068795f4e924b4cb9dd50cbb9ff13d3ef5` sont inchangés ; P2.0 reste gelé. Détails, captures, tests, mesures et limites : [L'Archipel vivant](docs/p7-archipel-vivant.md) et [provenance des assets](ASSETS.md).

### Lancer le candidat « L'Archipel vivant »

```bash
cd /home/gduval/dev/pirates-dev-autonome-04 && cargo run --locked --release --bin pirates-reborn
```

Commandes ajoutées : à quai, **E** (manette : gâchette droite) entre à la taverne ; dans la taverne, **Gauche/Droite** change d'interlocuteur, **Entrée/Sud** accepte le contrat ou remet la cargaison à Mara, **Tab/Nord** arme puis confirme l'abandon d'un contrat, **Échap/Start** sort. En jeu : **Entrée** marché, **Échap** pause, **H** journal, **M** carte, **S** son, **R** nouvelle partie. Résolution : `PIRATES_RESOLUTION=720p|1080p|1440p`, défaut 1080p.

### Captures « L'Archipel vivant »

![Taverne de Port-Brise - Basile](docs/screenshots/go4-tavern-basile-1080.png)

[Taverne - marchand local](docs/screenshots/go4-tavern-local-1080.png) · [Mara - offre de contrat](docs/screenshots/go4-tavern-mara-offer-1080.png) · [Mara - contrat actif](docs/screenshots/go4-tavern-mara-active-1080.png) · [Mara - cargaison prête](docs/screenshots/go4-tavern-delivery-1080.png) · [Mara - contrat livré](docs/screenshots/go4-tavern-delivered-1080.png) · [Trafic en mer](docs/screenshots/go4-traffic-sea-1080.png) · [Port-Brise vivant](docs/screenshots/go4-living-port-brise-1080.png) · [HUD après livraison](docs/screenshots/go4-contract-delivered-1080.png) · [Journal - contrat](docs/screenshots/go4-journal-contract-1080.png)

**Pirates Reborn HD - rendu natif 1080p/1440p, pack artistique HD et identité maritime**, sur `exp/pirates-dev-autonome-03`, dérivé de `exp/pirates-gpe-baseline-01` (`82534b976d7c66bd9edca47fbdbc0e748883481c`). Le framebuffer par défaut est désormais **1920 × 1080** (fenêtre 1920 × 1080, plus de 960 × 540 agrandi), avec résolutions logiques 720p / 1080p / 1440p dans `Options → Affichage`, `PIRATES_RESOLUTION=720p|1080p|1440p` au lancement, plein écran natif GPE `F11` / `Alt+Entrée` et fenêtre redimensionnable. Le pack artistique HD fourni est intégré : illustrations Port-Brise / Port-Phare / Port-Anse à l'accueil à quai, sprites de navire du `ships-atlas` (16 caps, voiles hautes/basses), icônes de marchandises du `goods-atlas`, décors du `world-atlas`. La typographie OFL (Cinzel, EB Garamond, Lato) est rendue par `OutlineFont` de GPE sur les menus, le HUD, le marché, le journal et la carte. Les menus GPE, commandes réassignables, réglages audio et préférences sont conservés. Détails, captures, tests, mesures et limites : [Pirates Reborn HD](docs/p6-hd.md) et [provenance des assets](ASSETS.md).

### Lancer le candidat HD

```bash
cd /home/gduval/dev/pirates-dev-autonome-03 && cargo run --locked --release --bin pirates-reborn
```

Option de résolution hôte au lancement :

```bash
PIRATES_RESOLUTION=1440p cargo run --locked --release --bin pirates-reborn
```

Commandes : menu principal `JOUER / OPTIONS / QUITTER` ; `OPTIONS` contient `AUDIO`, `AFFICHAGE`, `COMMANDES`, `RETOUR` ; en jeu `Échap` ouvre la pause, `H` le journal, `M` la carte, `S` cycle le son, `R` nouvelle partie. Défauts : flèches barre/voiles, `Entrée` marché/confirmer, `Tab` achat/vente, `Maj + gauche/droite` quantité par 5.

### Captures HD

![Menu principal HD](docs/screenshots/hd-main-menu-1080.png)

[Mer et Port-Brise 1080p](docs/screenshots/hd-sea-1080.png) · [Port-Phare 1080p](docs/screenshots/hd-port-phare-1080.png) · [Port-Anse 1080p](docs/screenshots/hd-port-anse-1080.png) · [Navigation 1080p](docs/screenshots/hd-sailing-1080.png) · [Marché 1080p](docs/screenshots/hd-market-1080.png) · [Journal 1080p](docs/screenshots/hd-journal-1080.png) · [Carte 1080p](docs/screenshots/hd-chart-1080.png) · [Pause 1080p](docs/screenshots/hd-pause-menu-1080.png) · [Affichage](docs/screenshots/go3-display.png)

**GPE Baseline - Menus, commandes, audio et typographie**, sur `exp/pirates-gpe-baseline-01`, dérivé de P4 `47348476c3cea18c2921b39bd1945d634fb302b8`. Cette passe remplace les commandes codées en dur et les panneaux maison par les briques GPE (`MenuStack`, widgets `UiBuilder`, `AudioSettings`, `ControlConfiguration`, `LocalStorage`, `OutlineFont`) et introduit un vrai menu principal **Jouer / Options / Quitter**, un menu de pause GPE, la réassignation clavier/manette avec détection de conflits et restauration des défauts, la persistance des préférences, et une identité typographique maritime (Cinzel, EB Garamond, Lato, accents français). Le journal devient un carnet de capitaine, la carte un papier vieilli à rose des vents, le marché un comptoir marchand et le briefing une lettre de mission. Les assets audio/illustration fournis par Gotoo sont conservés. Détails, comparaison avant/après et delta GPE proposé : [GPE Baseline](docs/p5-gpe-baseline.md).

### Lancer le candidat

```bash
cd /home/gduval/dev/pirates-gpe-baseline-01 && cargo run --locked --release --bin pirates-reborn
```

Le jeu s'ouvre sur le menu principal : `JOUER` mène au briefing, `OPTIONS` contient `AUDIO` et `COMMANDES`, `QUITTER` quitte en natif (sur Web, invite à fermer l'onglet). En jeu : `Échap` ouvre la pause, `H` le journal, `M` la carte, `S` cycle le son (`DISCRET` par défaut → `COUPÉ` → `NORMAL`), `R` recommence.

### Captures GPE Baseline

![Menu principal GPE](docs/screenshots/go3-main-menu.png)

[Briefing](docs/screenshots/go3-briefing.png) · [Port-Brise à quai](docs/screenshots/go3-sea-port-brise.png) · [Navigation](docs/screenshots/go3-sailing.png) · [Marché](docs/screenshots/go3-market-brise.png) · [Journal](docs/screenshots/go3-journal.png) · [Carte](docs/screenshots/go3-chart.png) · [Options](docs/screenshots/go3-options.png) · [Audio](docs/screenshots/go3-audio.png) · [Commandes](docs/screenshots/go3-controls.png) · [Réassignation](docs/screenshots/go3-rebind.png) · [Conflit de commande](docs/screenshots/go3-capture-conflict.png) · [Pause](docs/screenshots/go3-pause-menu.png) · [Rendu navigateur WebGPU](docs/screenshots/go3-browser-main.png) · [Réassignation réelle dans le navigateur](docs/screenshots/go3-browser-controls-remapped.png)

**P4 - Immersion et direction artistique, candidat expérimental autonome**, sur `exp/pirates-dev-autonome-02`, dérivé de P3 `1b80b2cd4bd77220bae8b35f1fdc60fcef337936`. Cette passe ajoute deux ambiances originales en boucle (mer et port) avec effets brefs, une commande de son `S`, une mer et des côtes plus vivantes, des villages thématisés, une carte d'accueil illustrée à quai à Port-Brise, la devise des ports au marché et le panneau de pause enrichi. Les règles économiques, de navigation et de collision sont inchangées. Détails, preuves et limites : [P4 - Immersion](docs/p4-immersion.md) et [provenance des assets](ASSETS.md).

### Lancer le candidat

```bash
cd /home/gduval/dev/pirates-dev-autonome-02 && cargo run --locked --release --bin pirates-reborn
```

Commandes utiles : `Entrée` prend la barre / ouvre ou confirme le marché, `Haut/Bas` hisse ou baisse les voiles, `Gauche/Droite` gère la barre (ou la quantité au marché, `Maj` = pas de 5), `Tab` alterne achat/vente, `H` ouvre le journal de bord, `M` la carte, `S` cycle le son (`DISCRET` par défaut → `COUPE` → `NORMAL`), `Échap` met en pause, `R` recommence.

### Captures P4

![P4 - briefing](docs/screenshots/p4-intro.png)

[Port-Brise à quai](docs/screenshots/p4-port-brise.png) · [Navigation](docs/screenshots/p4-sailing.png) · [Marché Port-Brise](docs/screenshots/p4-market-brise.png) · [Vente à Port-Phare](docs/screenshots/p4-market-phare-sell.png) · [Premier Voyage accompli](docs/screenshots/p4-voyage-complete.png) · [Journal de bord](docs/screenshots/p4-journal.png) · [Carte](docs/screenshots/p4-chart.png) · [Pause](docs/screenshots/p4-pause.png) · [Rendu navigateur](docs/screenshots/p4-browser-port.png)

**P3 - Premier Voyage jouable, candidat expérimental autonome**, sur `exp/pirates-dev-autonome-01`, dérivé du candidat distant `exp/p2-first-voyage-autonomous-20261230` (`8188743b53181c6aacc3a28de4cef693f4548521`), lui-même issu de P2-X3 `4c73b195ad4b19abe79f8096e8015a184592d16e`. Cette version transforme la boucle commerce/navigation en première expérience guidée de 5 à 10 minutes : briefing du capitaine au lancement, objectif facultatif « Premier Voyage » lisible dans le HUD, marchés identifiés par port, repères de ports hors écran, journal de bord à notions découvertes en jouant et deux découvertes maritimes. Les règles de navigation et d'économie existantes ne sont pas modifiées.

### Lancer le candidat

```bash
cd /home/gduval/dev/pirates-dev-autonome-01 && cargo run --locked --release --bin pirates-reborn
```

Le jeu démarre sur l'écran de briefing. **Entrée / South** prend la barre ; le joueur est amarré à Port-Brise avec le marché à portée (**Entrée**). **Haut** hisse les voiles, **Gauche/Droite** gère la barre, **H** ouvre le journal de bord, **M** la carte, **Échap** la pause et **R** recommence sans re-briefing.

### Première expérience proposée

1. Au port, ouvrir le marché (**Entrée**), acheter une cargaison de sucre (**Gauche/Droite** pour la quantité, **Maj+Gauche/Droite** par pas de 5) puis fermer (**Échap**).
2. Hisser les voiles et quitter Port-Brise. Le panneau « Premier Voyage » rappelle l'objectif ; les ports hors écran restent repérés avec leur distance. En route, un tonneau à la dérive peut être découvert dans le passage sud et ajoute une notion au journal.
3. Aborder Port-Phare ou Port-Anse : nouveau port, nouvelle notion, nouveaux prix observés. Vendre la cargaison (**Tab** pour passer à la vente) affiche le montant et le gain estimé ; vendre hors de Port-Brise accomplit le Premier Voyage.
4. Continuer librement : le carnet du marché indique les cotations observées et signale une piste quand le prix de vente observé dépasse le prix d'achat local. Le journal (**H**) conserve les notions rencontrées et la carte (**M**) montre les points d'intérêt découverts.

Le gain affiché est une comptabilité d'affichage calculée à partir du coût moyen de la cale ; il ne modifie ni les prix, ni les stocks, ni les règles de `Economy`. Les découvertes maritimes ne donnent ni or ni marchandise : elles donnent du sens et une raison d'explorer.

### Captures du Premier Voyage

![P3 - briefing du capitaine](docs/screenshots/p3-intro.png)

[Sortie du port et première notion](docs/screenshots/p3-notice-fret.png) · [Découverte en mer](docs/screenshots/p3-discovery-barrel.png) · [Marché de Port-Phare et gain](docs/screenshots/p3-market-phare-sell.png) · [Premier Voyage accompli](docs/screenshots/p3-voyage-complete.png) · [Journal de bord](docs/screenshots/p3-journal-complete.png) · [Carte avec découvertes](docs/screenshots/p3-chart-discovered.png) · [Pause](docs/screenshots/p3-pause.png) · [Rendu navigateur WebGPU](docs/screenshots/p3-browser-intro.png)

**P2-X2 - Market UX, candidat expérimental non validé**, sur `exp/p2-x2-market-ux`, dérivé de P2-X1 `f69d16d699b36ccd91b7c2a74330fc22a1d0eb54`. Le marché présente trois cartes illustrées (sac de sucre, rondins, outils), une cale de 30 cases, un panneau achat/vente avec total exact et un carnet limité à la marchandise choisie. Les prix des autres ports restent des observations datées ; une piste signalée compare seulement deux prix unitaires, jamais un bénéfice garanti. Les commandes clavier/manette et les règles économiques sont inchangées. L'action d'ouverture du marché est mise en évidence dans le HUD. Pas de souris ni de son ajouté dans cette passe.

Qualification : gate canonique `bash scripts/check.sh`, démarrage natif et navigateur WebGPU, puis playtest de lisibilité. Captures CPU reproductibles : `cargo run --locked --release --example capture` (fichiers `p2x2-market-*.ppm`). Aucun merge ; P2.0 reste hors périmètre.

**P2-X1 - First Playable Trade, candidat expérimental non validé**, sur `exp/p2-x1-playable-trade`, dérivé de P1.1 `cd29600456c1c78fd27c09243572c0fb09de0889`. Le gate complet, les démarrages natif/WebGPU et le playtest doivent encore être exécutés. Aucun merge dans main, aucune validation P2.0.

**P1.1 — Maritime Visual & Gameplay Feel implémenté localement**, sur `feat/p1-maritime-navigation`, après P1 (`84e869e`). Prototype : quitter Port-Brise, contourner Grande Dorsale avec le vent, atteindre Port-Phare ou Port-Anse, puis repartir. Ce statut P1.1 est historique : il ne comportait aucun commerce, combat ou contenu P2.

La dépendance GPE est verrouillée au commit **`8cbceda0c9b0cc55ee5deb7d5e173676ffc1d4f1`**, package 0.2.0. Le tag Git `v0.2.0` désigne un autre commit et n'est pas utilisé. Aucun moteur local ou autre jeu n'est modifié.

Le [rapport P1.1](docs/p11-validation.md) présente les captures, les performances et les validations ; le [rapport P1](docs/p1-validation.md) conserve la référence historique. Cette validation historique est distincte de la branche expérimentale P2-X1.

## Documents

- [Analyse du jeu de référence](docs/reference-analysis.md) : faits documentés, déductions, propositions et limites des sources CPC.
- [Audit GPE](docs/gpe-capability-audit.md) : révisions, API et fichiers inspectés, conventions, contraintes et conditions de démarrage.
- [Spécification P1](docs/p1-navigation-spec.md) : petite traversée jouable, vent, contrôles, collisions et critères mesurables.
- [Roadmap](docs/roadmap.md) : P0 à P5 ; P2 et suivantes restent des hypothèses.
- [P3 - Premier Voyage](docs/p3-premier-voyage.md) : livraison du candidat autonome, captures, tests et limites.
- [P4 - Immersion](docs/p4-immersion.md) : son, art, captures avant/après, mesures et limites.
- [Assets et provenance](ASSETS.md) : origine des ambiances, de l'illustration, des polices OFL et des effets sonores.
- [GPE Baseline](docs/p5-gpe-baseline.md) : menus, commandes réassignables, audio, typographie, tests, avant/après et delta GPE proposé.
- [HD](docs/p6-hd.md) : rendu natif 1080p/1440p, typographie OFL et pack artistique HD.
- [L'Archipel vivant](docs/p7-archipel-vivant.md) : trafic marchand autonome, économie connectée, taverne et contrats de livraison.
- [Une mer à toucher](docs/p8-une-mer-a-toucher.md) : interfaces clavier/manette/souris/tactile, contrôles tactiles GPE, direction artistique et validations P05.
- [Règles d'intégration UI GPE](docs/gpe-ui-integration-rules.md) : règle multimodale pour les jeux GPE.
- [Besoins d'assets futurs](ASSET-NEEDS.md) : souhaits non bloquants pour une passe artistique ultérieure.

## Jouer en natif

Prérequis : Rust **>=1.97.1** (édition 2024), Cargo, rustfmt, Clippy ; Linux avec `pkg-config`, `libasound2-dev`, `libudev-dev` et un affichage/GPU accessible.

```bash
cargo build --locked --release
cargo run --locked --release --bin pirates-reborn
```

Le binaire est aussi lançable directement : `./target/release/pirates-reborn`. Framebuffer **960 × 540**, fenêtre initiale **1440 × 810**, ratio conservé et filtrage nearest. Le HUD occupe les 88 dernières lignes. La caméra suit le bateau sur la carte 1600 × 1000 et garde une marge visuelle aux limites du monde. Les règles et la coque physique ne sont pas agrandies. Le mode 1280 × 720 a été comparé puis écarté : coût supérieur et repères plus petits à fenêtre égale, sans détail supplémentaire sur le voilier. Voir les mesures du rapport.

| Action | Clavier | Manette sélectionnée |
| --- | --- | --- |
| Tourner | Flèches gauche / droite | D-pad gauche / droite ou stick X (seuil ±0,35) |
| Hisser / baisser | Flèches haut / bas | D-pad haut / bas |
| Pause / reprise | Échap | Start |
| Carte générale / retour | M ; Échap ferme aussi | West (bouton de face gauche) ; Start ferme aussi |
| Journal de bord / aide | H ; Échap ferme aussi | North (bouton de face haut) |
| Son : discret / coupé / normal | S | Clic stick droit |
| Recommencer | R | Select |
| Quantité au marché | Gauche / droite ; Maj + gauche/droite = pas de 5 | D-pad gauche/droite ; gâchettes = pas de 5 |

Fermer la fenêtre quitte le jeu. Hisser les voiles démarre ; entrer dans le disque d'un port depuis l'extérieur baisse les voiles. Le vent souffle **vers l'est**, force 2 : un cap SE ou NE atteint 72 unités/s ; travers 57,6 ; face au vent 10,8. Face à la terre, tout le déplacement du tick est refusé : tourner puis repartir. Route possible : depuis Brise, cap SE jusqu'au sud de Dorsale, puis E et N vers Phare.

La manette connectée d'identifiant minimal est choisie et conservée jusqu'à déconnexion. Le clavier est prioritaire, puis le D-pad, puis le stick. Le navigateur peut demander une première pression de bouton pour exposer une manette. **Le matériel réel reste à tester.** Il n'y a pas de pause automatique promise à la perte de focus : utiliser Échap/Start.

## P2-X1 : commerce expérimental

Au départ de Port-Brise, voiles baissées, **Entrée / South** ouvre le marché. Trois marchandises : sucre, bois, outils. 300 pièces, cale totale de 30 unités ; 40 unités au maximum par bien et par marché. Prix marginaux d'achat/vente et montant exact du lot sont séparés. Les stocks évoluent d'une unité par jour vers leur équilibre M1 ; un jour correspond à 200 ticks de mer (4 secondes de simulation), sans rattrapage des menus. Le temps ne passe pas au port. Les observations sont rafraîchies à la visite et après transaction ; les ports non visités ne révèlent aucun prix. Pas de sauvegarde, d'IA commerciale ni de recherche de routes.

| Action au marché | Clavier | Manette |
| --- | --- | --- |
| Ouvrir / confirmer | Entrée | South |
| Sélectionner le bien | Haut / bas | D-pad haut / bas |
| Quantité | Gauche / droite | D-pad gauche / droite |
| Achat / vente | Tab | North |
| Fermer | Échap | East / Start |
| Réinitialiser toute la partie | R | Select |

Fermer le marché, relâcher les commandes nautiques puis hisser les voiles comme en P1.1. Transporter une cargaison entre Brise, Phare et Anse, puis comparer le capital et les cotations. Une revente immédiate au même port entraîne une perte : le marché n'est pas un générateur de monnaie. La trésorerie ne valorise pas le cargo invendu. La vitesse du jour économique est une hypothèse de gameplay.

Qualification exigée : `bash scripts/check.sh` inchangé, puis démarrage natif et navigateur WebGPU. Le test optionnel `node scripts/verify_browser.cjs` (Playwright et serveur dist sur port 8765, voir script) couvre aussi le marché et compare l'état économique natif/WASM. Les résultats de ces essais ne sont pas encore disponibles. Le laboratoire Q3b reste gelé ; V4 et la campagne économique complète sont différés. A6-C HOLD, P2.0 NO-GO définitif ; P2-X1 ne prétend pas valider les hypothèses économiques.

## Construire et servir le Web

Prérequis supplémentaires : cible `wasm32-unknown-unknown`, CLI **wasm-bindgen 0.2.127** correspondant au lockfile, Python 3 et navigateur WebGPU. Installer la cible si nécessaire :

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.127 --locked
python3 -B scripts/package_web.py
python3 -m http.server 8000 --bind 127.0.0.1 --directory dist
```

Ouvrir `http://127.0.0.1:8000`, puis cliquer sur le canvas. Le script construit `examples/pirates_web.rs` en release locked, exécute `wasm-bindgen --target web` et copie HTML/chargeur dans `dist/` (ignoré par Git). Le paquet comprend `pirates.js`, `pirates_bg.wasm` et les snippets générés. Aucun serveur ou déploiement n'est lancé par le packaging. La réussite du packaging ne suffit pas à prouver le fonctionnement d'un navigateur quelconque.

## Présentation et règles P1.1

Rendu original dessiné en pixels dans le jeu : mer bleu pétrole et turquoise, vagues discrètes, sillage des déplacements réellement acceptés, plages ivoire, baies, palmiers, rochers, bâtiments aux toits rouges et quais. Les références `pirates_1.png` à `pirates_4.png` fournies par le propriétaire inspirent palette et matières ; elles ne sont pas embarquées ni copiées. Le petit navire à deux mâts, pavillon rouge et voiles ivoire mesure 26 pixels de coque et possède 16 orientations avec deux états de voilure. Sa collision reste un carré de demi-largeur 6.

Les quatre îles restent dans leurs enveloppes P1 ; leurs nouveaux contours sont des unions de polygones fixes partagés par le dessin et les collisions. Le sable est solide ; le liseré turquoise/écume est de l'eau. Les quais et bouées sont des repères visuels sans nouvel obstacle, comme en P1. Les trois disques d'arrivée sont inchangés. Aucun moteur de terrain, asset propriétaire, audio ou contenu P2.

La carte affiche tout le monde, les quatre îles, les trois ports et le navire orienté. **Elle suspend entièrement les ticks et les animations.** Fermer conserve une pause qui préexistait ; sinon la navigation reprend sans rattraper le temps passé sur la carte. Le bateau conserve alors son cap et sa voilure. Les commandes nautiques restent ignorées jusqu'au relâchement des flèches/D-pad et au retour du stick dans la zone neutre ; le HUD l'indique. Les ordres en attente à l'ouverture sont supprimés. R ferme la carte et réinitialise la partie.

La règle pure (`src/navigation.rs`) utilise 16 caps et 1024 sous-unités, un tick de 20 ms, la polaire fixée en P0 et des collisions balayées rationnelles. `src/app.rs` conserve les ordres ponctuels jusqu'au tick et adapte les entrées GPE ; `src/draw.rs` ne modifie pas la simulation. Pas d'abstraction pour P2.

![P1.1 — navigation à 960 × 540](docs/screenshots/p11-sailing-960.png)

[Avant P1](docs/screenshots/p1-web-1x.png) · [Carte P1.1](docs/screenshots/p11-chart-960.png) · [16 caps et deux voilures](docs/screenshots/p11-ship-16-headings.png)

## Actualiser et compiler

Depuis la racine :

```bash
./up.sh
```

Depuis un autre répertoire :

```bash
/home/gduval/dev/gpe_pirates_reborn/up.sh
```

Le script se place dans son propre répertoire, inspecte Git avant toute mise à jour et refuse les modifications suivies, indexées, non suivies ou dans les sous-modules. Les fichiers ignorés, dont `target/`, ne rendent pas le dépôt sale. Il refuse aussi HEAD détachée, dépôt sans commit, suivi absent ou local, et opérations Git en cours.

Il conserve la branche et lance `git pull --ff-only --no-rebase`, en désactivant l'autostash pour cette commande. Une divergence ou une erreur réseau interrompt le script. Il vérifie à nouveau la branche et l'état local avant de compiler.

Si `Cargo.toml` existe après la mise à jour, il exécute **`cargo build --locked --release`** et propage toute erreur. Le cache Cargo est conservé ; pas de `cargo clean`. Sans manifeste, il affiche **« compilation indisponible »** et termine avec le code 0 pour la seule actualisation Git réussie. Il ne crée aucun projet ni lockfile. Il ne pousse rien, ne change pas de branche et n'effectue ni stash, ni reset, ni rebase, ni commit de merge. Une compilation échouée ne défait pas un fast-forward déjà effectué.

Pendant cette livraison locale P1.1, les modifications non commitées font légitimement refuser le script avant le pull. Ses quatorze tests d'intégration isolés sont conservés. Le parcours end-to-end du vrai script sur une branche propre reste à effectuer après publication explicitement autorisée. Ne pas lancer le script en même temps qu'une autre opération modifiant le dépôt.

`up.sh` sert à actualiser et compiler ; il ne remplace pas les tests et Clippy.

### Windows 11 natif (PowerShell)

Prérequis : Git pour Windows et Rust MSVC >=1.97.1 installés, avec les outils de compilation Visual Studio requis par Rust. Depuis le dépôt, construire/lancer sans mise à jour :

```powershell
cargo build --locked --release
.\target\release\pirates-reborn.exe
# ou : cargo run --locked --release --bin pirates-reborn
```

Pour actualiser une copie **propre**, `up.ps1` offre les mêmes protections et la même compilation que `up.sh`. Il localise le dépôt depuis le script et restaure le répertoire appelant, même sur erreur. Depuis PowerShell :

```powershell
.\up.ps1
# Depuis un autre répertoire :
& 'C:\chemin\vers\gpe_pirates_reborn\up.ps1'
# Si nécessaire, autorisation limitée à ce processus :
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\up.ps1
```

Le pull est fast-forward uniquement, avec rebase/autostash désactivés. Les codes de retour Git et Cargo sont vérifiés explicitement ; aucune compilation après erreur. Le cache Cargo est conservé. Sans `Cargo.toml` après un pull réussi, le script signale la compilation indisponible et termine avec 0, comme Bash.

Les protections PowerShell sont testables sans toucher au dépôt de travail :

```powershell
py -3 -B -m unittest discover -s tests -p test_up_ps1.py -v
```

Ces 16 essais utilisent des dépôts temporaires et un enregistreur Cargo. **Ils ne sont pas exécutés dans cette session : aucun environnement PowerShell utilisable.** Ils s'exécutent automatiquement si `pwsh` ou `powershell` est disponible ; sinon le résultat est un skip explicite. Le jeu Windows 11 natif et la manette physique restent à vérifier par le propriétaire.

## Validation

Commande canonique, incluant **Clippy strict natif et WASM**, release, packaging Web, tests Bash/Python et chargeur JS :

```bash
bash scripts/check.sh
```

Node.js est requis seulement pour le test du chargeur Web. Les tests de `up.sh` utilisent Python standard, Bash, Git et des dépôts temporaires, sans réseau. Détails de chaque commande, captures, comparaison native/WASM et limites : [rapport P1.1](docs/p11-validation.md).

Mesurer séparément le coût CPU des ticks et du dessin : `cargo run --locked --release --example measure`. Ce résultat n'est pas une mesure GPU ni un jugement de plaisir de navigation.

Captures CPU reproductibles sans nouvelle dépendance : `cargo run --locked --release --example capture` (PPM dans `target/captures/`, dont les vues `p3-*.ppm` du Premier Voyage). Les captures de fenêtre et de navigateur sont des essais distincts.

Aide d'acceptation navigateur : après `python3 -B scripts/package_web.py`, servir `dist` sur `http://127.0.0.1:8765` et lancer `node scripts/verify_browser.cjs` avec `PLAYWRIGHT_MODULE` pointant sur une installation Playwright existante (et `SOFTWARE_WEBGPU=1` si nécessaire). Le script compare les états natifs et WASM de navigation et d'économie, puis capture les écrans clés. Le candidat P3 a été vérifié dans Chromium headless avec WebGPU SwiftShader : 1005 frames, aucune erreur console, états natifs et WASM identiques.
