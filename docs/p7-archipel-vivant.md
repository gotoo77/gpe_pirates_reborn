# GO PIRATES-DEV-AUTONOME-04 — L'Archipel vivant

Branche : `exp/pirates-dev-autonome-04`
Worktree : `/home/gduval/dev/pirates-dev-autonome-04`
Base : `exp/pirates-dev-autonome-03` au SHA `a94bdc698335a8867c858bea1b53f204fd237ec2`
Pin GPE conservé : `9ea92c068795f4e924b4cb9dd50cbb9ff13d3ef5` (feature `outline-fonts`)

## 1. Trafic marchand autonome

- Nouveau module `src/traffic.rs` : trois navires PNJ avec identité, port d'origine, destination, marchandise, cargaison, capacité, position, cap, voilure, état (`À QUAI`, `EN ROUTE`, `LIVRAISON`) et compteur d'attente. Réemploi du sprite Brig du pack HD (`ShipKind::Brig`, `BRIG_HIGH`/`BRIG_LOW`) ; le joueur garde le Sloop.
- `Traffic::new(&mut Economy)` crée le monde vivant standard :
  - **La Belle-Brise** : 4 BOIS chargés à Port-Phare (stock 32 → 28), en route vers Port-Brise ;
  - **L'Étoile d'Anse** : à quai à Port-Phare, attente de 180 ticks avant de charger 4 BOIS pour Port-Anse ;
  - **Le Vent de Phare** : 4 OUTILS chargés à Port-Anse (stock 32 → 28), en route vers Port-Brise.
- Routes déterministes en points de passage (unités monde) entre les trois ports, vérifiées contre `navigation::blocked_segment` pour chaque paire de ports dans `traffic::tests::traffic_routes_never_cross_land` :
  - `0 → 1` : `[320,280] → [560,560] → [1000,560] → [1088,288]` ; `1 → 0` : l'inverse ;
  - `1 → 2` et `2 → 1` : `[1088,288] ↔ [1000,560] ↔ [736,640]` ;
  - `0 → 2` : `[320,280] ↔ [736,640]`.
- Déplacement en pas fixe de simulation (`TICK_MILLIS = 20 ms`, `NPC_SPEED = 6000` centièmes d'unité/s = 60 u/s), avec reste fractionnaire conservé. Chaque déplacement utilise `try_move` et `blocked_segment` : aucun passage par la terre, aucune téléportation.
- Détour local borné : si le cap direct est bloqué, les caps voisins (`±1`, `±2`, `±3` cases) sont tentés ; en cas de blocage complet, le navire attend et ne boucle jamais indéfiniment (le compteur `blocked_ticks` est saturant).
- Avancé uniquement par la simulation de jeu existante (`App::advance` → boucle de ticks 20 ms). Le trafic est suspendu par pause, carte, journal, marché, taverne et briefing, car ces interfaces possèdent les entrées et ne font pas avancer la simulation.
- `App::default()` reste un fixture silencieux (`world_alive = false`, aucun navire) pour préserver les tests historiques ; `App::with_living_world()`, `App::new_game()` et `App::with_main_menu()` activent le monde vivant, donc la nouvelle partie standard est vivante. `R` (nouvelle partie) réinitialise le trafic et les stocks de départ.

## 2. Économie connectée

- `src/economy.rs` ajoute trois opérations distinctes de la caisse et de la cale du joueur, qui n'y touchent jamais :
  - `npc_load(port, good, quantity)` : retire le lot du stock du port (refus atomique si stock insuffisant), met à jour `revision` ;
  - `npc_unload(port, good, quantity)` : dépose le lot au port (refus atomique si le stock dépasserait `STOCK_LIMIT = 40`), met à jour `revision` ;
  - `deliver_contract(port, good, quantity, reward)` : remise atomique d'un contrat (voir §4).
- Tous les transferts vérifient `quantity > 0`, `quantity <= STOCK_LIMIT`, les bornes de port/marchandise, et mettent à jour `revision` pour invalider les devis obsolètes. Aucun stock négatif, aucun stock > 40, aucun lot créé ou détruit : `stock total + cargaisons PNJ` reste constant hors évolution journalière préexistante (`Economy::sea_tick`), vérifié par `traffic::tests::traffic_is_deterministic_and_conserves_stock_plus_cargo`.
- **Destination pleine** : le navire passe en `Delivering`, réessaie à chaque tick, conserve sa cargaison intacte et émet un unique événement `PortFull` tant que le port reste plein ; une fois de la place libérée, il décharge et devient `À QUAI`. Testé par `traffic::tests::a_full_destination_waits_with_cargo_until_space_frees_up` et `contract::tests::a_full_destination_refuses_delivery_and_keeps_cargo`.
- **Manque de stock au chargement** : le navire reste à quai, réessaie toutes les 60 ticks avec un unique événement `Shortage`, sans boucle d'événements.
- Les prix restent calculés par les mécanismes existants (`Economy::quote`, prix marginaux) : une livraison PNJ augmente le stock et fait baisser le prix d'achat (test `npc_delivery_changes_stock_price_and_records_a_rumour` : `new_quote < initial_quote` pour 4 BOIS de plus à Port-Brise). Les observations restent datées (`Economy::observe`).
- Registre d'événements borné à `MAX_EVENTS = 16` (`VecDeque`), chaque événement portant jour, type (`Departure`, `Delivery`, `PortFull`, `Shortage`), port, marchandise, quantité, navire, stock après opération et texte lisible.

## 3. Taverne et personnages

- Nouveau module `src/tavern.rs` et écran `draw::tavern`.
- Accès à quai uniquement : action sémantique `TAVERN` (`"pirates.tavern"`, défaut clavier **E**, manette **RightTrigger**), ajoutée à `ACTION_SPECS` (12 actions réassignables via GPE, conflit et défauts gérés par `ControlConfiguration`). Le HUD affiche les libellés réellement mappés. Hors quai, **E** n'ouvre rien.
- Dans la taverne, aucun input de barre/voiles n'atteint le navire : la simulation est gelée et `advance_tavern` traite uniquement :
  - **Gauche/Droite** : changer d'interlocuteur (4 personnages en cycle, déclenché au front montant de la touche pour qu'un appui maintenu ne fasse pas défiler plusieurs personnages par frame) ;
  - **Entrée/Sud** : action principale de Mara (accepter le contrat ou livrer la cargaison) ;
  - **Tab/Nord** : abandon de contrat en deux temps (armer puis confirmer) ;
  - **Échap/Start ou Est** : sortir.
- Quatre interlocuteurs par port, sur les six cellules 512 × 512 du `portraits-atlas.png` (3 × 2) découpées séparément et centrées :
  - **Basile**, aubergiste (cellule 3) : annonce la dernière nouvelle consignée au registre de veille (jour + événement réel), ou dit que le registre est silencieux ;
  - **Marchand local** (Aurélia à Port-Brise cellule 0, Mathurin à Port-Phare cellule 1, Inès à Port-Anse cellule 2) : affiche le stock réel et les prix marginaux achat/vente réels de sa marchandise, avec commentaire de rareté/abondance ;
  - **Mara**, capitaine marchande (cellule 4) : offre de contrat, contrat en cours, manque ou cargaison prête, et remise ;
  - **Elias**, marin cartographe (cellule 5) : dernier événement du registre daté, nombre de découvertes et de notions du journal.
- Les rumeurs ne sont jamais inventées : `basile_line` et `elias_line` n'affichent que `traffic.latest_event()` réellement enregistré ; sans événement, ils le disent explicitement. Tests : `tavern::tests::*`.
- Décor `tavern.png` affiché en `ImageFit::Cover` à la taille physique (pas de déformation), mis en cache par dimensions dans `OnceLock`/`Mutex` ; le dialogue est mis en page par `typography::draw_block`. Interface HD, polices OFL et palette P03 conservées.

## 4. Contrats de transport

- Nouveau module `src/contract.rs`. Offres déterministes par port de départ (`offer_for`) :
  - Port-Brise : livrer **8 SUCRE** à Port-Phare, prime **120 OR** ;
  - Port-Phare : livrer **8 BOIS** à Port-Anse, prime **120 OR** ;
  - Port-Anse : livrer **8 OUTILS** à Port-Brise, prime **130 OR**.
- Un seul contrat actif à la fois (`ContractBook::active`) ; états `Accepted`, `Delivered`, `Abandoned`. Accepter est gratuit et ne crée aucune marchandise : le joueur achète lui-même le lot au marché normal (les tests vérifient caisse et cale inchangées à l'acceptation). Aucune route n'est imposée et aucune échéance n'est imposée.
- La prime est la **récompense totale de la remise**, en remplacement de la vente ordinaire du lot : règle écrite dans le résumé de l'offre, la phrase de Mara et l'écran de contrat.
- Remise atomique (`ContractBook::deliver` → `Economy::deliver_contract`) au bon port, seulement si un contrat est actif, la quantité exacte est en cale et le port peut recevoir le lot (`stock + quantité <= 40`). Sinon refus explicite (`NoContract`, `WrongPort`, `NotEnoughCargo`, `PortFull`) sans aucune mutation. En cas de succès : le lot quitte la cale, entre dans le stock du port, la prime est créditée une seule fois, le contrat actif est vidé et classé `last` ; un second appui ne peut pas repayer.
- Lisibilité : le HUD affiche `N : marché | E : taverne` à quai ; le journal affiche la ligne d'état du contrat (`ContractBook::status_line`) ; la taverne affiche la progression de cargaison, l'état et le résultat (`+120 OR`, refus, acceptation, abandon) ; les annonces temporaires `CONTRAT ACCEPTÉ` / `CONTRAT LIVRÉ` reprennent destination, marchandise, quantité et prime.
- La remise est enregistrée dans le Premier Voyage comme une vente au port de destination (mise à jour du journal, sans effet sur la récompense).

## 5. Boucle jouable de bout en bout

1. Quitter le briefing (**Entrée**), rester à quai à Port-Brise.
2. Appuyer sur **E** (taverne), passer chez Mara (**Gauche/Droite**), accepter avec **Entrée** : la commission « 8 SUCRE à Port-Phare — prime fixe de 120 OR » est enregistrée, sans coût.
3. Sortir (**Échap**), ouvrir le marché (**Entrée**), acheter 8 SUCRE (**Droite** pour la quantité, **Entrée** pour confirmer), fermer (**Échap**).
4. Hisser les voiles (**Haut**) et naviguer vers Port-Phare en évitant Grande Dorsale ; les navires PNJ circulent indépendamment et le HUD affiche la ligne de contrat.
5. À Port-Phare, **E** puis Mara : remettre la cargaison avec **Entrée**. Le lot est déposé au stock de Port-Phare, la prime de 120 OR est créditée, le HUD et le journal passent à « Dernier contrat livré ».

Playtest déterministe complet : `tests/living_archipelago.rs::full_contract_loop_accept_buy_travel_deliver_and_get_paid` et l'exemple `examples/capture.rs` (captures `go4-*`).

## 6. Captures HD (1920 × 1080)

- `docs/screenshots/go4-tavern-basile-1080.png` — taverne de Port-Brise, Basile, dernière nouvelle du registre.
- `docs/screenshots/go4-tavern-local-1080.png` — marchand local Aurélia (stock et prix réels).
- `docs/screenshots/go4-tavern-mara-offer-1080.png` — offre de contrat de Mara.
- `docs/screenshots/go4-tavern-mara-active-1080.png` — contrat accepté.
- `docs/screenshots/go4-tavern-delivery-1080.png` — Mara à Port-Phare avec 8 SUCRE, prête à livrer.
- `docs/screenshots/go4-tavern-delivered-1080.png` — prime reçue.
- `docs/screenshots/go4-contract-delivered-1080.png` — HUD après livraison.
- `docs/screenshots/go4-journal-contract-1080.png` — journal avec l'état du contrat.
- `docs/screenshots/go4-traffic-sea-1080.png` — navires PNJ en mer avec nom et cargaison.
- `docs/screenshots/go4-living-port-brise-1080.png` — port vivant.
- `docs/screenshots/go4-browser-*.png` — mêmes écrans clés capturés dans Chromium WebGPU (voir § Navigateur WebGPU).

Reproduction : `cargo run --locked --example capture -- /tmp/opencode/go4-caps` puis conversion PPM → PNG (`ffmpeg`).

## 7. Validation

### Gate canonique

Commande : `bash scripts/check.sh` dans `/home/gduval/dev/pirates-dev-autonome-04` (journal `/tmp/opencode/go4-final-gate2.log`).

Résultat réel : **`EXIT=0`**.

- `cargo fmt --all -- --check`, `cargo check --locked --all-targets`, `cargo build --locked --release`, `cargo check`/`clippy --target wasm32-unknown-unknown`, `python3 -B scripts/package_web.py`, `bash -n up.sh scripts/check.sh`, `git diff --check` : ok.
- `cargo clippy --locked --all-targets -- -D warnings` : ok, aucun avertissement.
- `cargo test --locked --all-targets` : **39** tests lib (dont 3 `tavern`, 4 `traffic`, 6 `contract`, 8 `economy`), 0 test d'exemple, 9 `adapter`, 5 `audio_direction`, 2 `coast`, 8 `first_voyage_experience`, 10 `gpe_baseline`, **6 `living_archipelago`**, 9 `navigation`, 6 `render`, 5 `trade_flow`, 2 `navigation_probe` ; suites de documentation/exemples vides : 0. Aucun échec, aucun ignoré.
- Python `unittest` : `Ran 30 tests ... OK (skipped=16)` — 16 skips PowerShell préexistants (`test_up_ps1.PowerShellUpTests`, environnement sans PowerShell).
- `node --test web/boot.test.mjs` : 1 test, 1 pass, 0 fail.

### Tests ciblés ajoutés

- `economy` : `npc_load`/`npc_unload` bornés et atomiques, `deliver_contract` atomique et paiement unique, refus sans mutation (total 8/8 dans `--lib economy`).
- `traffic` : routes sans terre, déterminisme et conservation `stocks + cargaisons`, premier déchargement PNJ modifiant le prix d'achat, destination pleine conservant la cargaison (4/4 `traffic::tests`).
- `contract` : offres déterministes et compatibles avec la cale, un seul actif, refus mauvais port/quantité, paiement unique, destination pleine, abandon et nouvelle offre (6/6 `contract::tests`).
- `tavern` : mapping des six cellules 3 × 2, dialogues fondés uniquement sur les événements enregistrés, chiffres réels et état de contrat (3/3 `tavern::tests`).
- `tests/living_archipelago.rs` (6) : `App::new_game()`/`App::with_main_menu()` activent bien les 3 navires et les prélèvements initiaux tandis que `App::default()` reste silencieux ; trafic déterministe et suspendu en pause/carte/journal/marché/taverne ; livraison PNJ → stock → prix → rumeur → caisse/cale joueur inchangées ; boucle complète accepter/acheter/naviguer (fixture `brise-phare.txt`)/livrer/payer une seule fois ; abandon explicite et reset ; taverne ouverte seulement à quai et input navire bloqué.
- `tests/gpe_baseline.rs` : table des commandes à 12 actions (défaut `TAVERN` = `E` / `RightTrigger`), rebinding manette compatible ; les tests historiques restent verts.

### Performances (exemple `measure`, build release)

Exécuté avec `cargo run --locked --release --example measure` (CPU local uniquement ; la présentation GPU et le ressenti humain restent des vérifications séparées) :

| Mesure | Résultat |
|---|---:|
| Tick de simulation seul (100 000 ticks) | 0,025 µs |
| Trafic + économie (100 000 ticks, 3 PNJ) | 0,015 µs / tick |
| Dessin monde vivant 1920 × 1080 (3 PNJ) | 4,111 ms / frame |
| Dessin taverne 1920 × 1080 | 4,093 ms / frame |
| Dessin 960 × 540 (fixture silencieux) | 1,060 ms / frame |
| Dessin 1280 × 720 | 1,683 ms / frame |
| Dessin 1920 × 1080 (fixture silencieux) | 4,094 ms / frame |
| Dessin 2560 × 1440 | 7,752 ms / frame |

Le décor de taverne et les portraits sont décodés une fois puis mis en cache par taille : le premier dessin inclut le décodage, les mesures ci-dessus sont des moyennes sur 200 ou 1000 frames après échauffement.

### Navigateur WebGPU

- `python3 -m http.server 8765 --bind 127.0.0.1 --directory dist` puis `PLAYWRIGHT_MODULE=/home/gduval/dev/otterhome/e2e/node_modules/playwright SOFTWARE_WEBGPU=1 node scripts/verify_browser.cjs` : **EXIT=0**, Chromium `140.0.7339.16`, GPU logiciel SwiftShader (vendor `google`, architecture `swiftshader`), **1107 frames**, 0 erreur console, états `nativeWasmState` et `nativeWasmTradeState` identiques natif/WASM. Moyenne mesurée dans ce navigateur logiciel : 44,298 ms / frame.
- Playtest réel complémentaire dans Chromium headless (`/tmp/opencode/playtest-go4.cjs`, même serveur `dist`) : **EXIT=0**, **963 frames**, **0 erreur**. Scénario exécuté à l'écran : menu → briefing → Port-Brise à quai → **E** ouvre la taverne, le monde est figé → Basile → Aurélia (stock/prix réels) → Mara → **Entrée** accepte le contrat (sans coût) → marché, achat de 8 SUCRE → navigation réelle vers Port-Phare → taverne → Mara affiche « Vous avez 8 SUCRE à bord… prime de 120 OR » → **Entrée** livre → « Marchandise remise. Prime reçue : +120 OR. », caisse 360 OR, cale 0/30, journal « Dernier contrat livré : 8 SUCRE à PORT-PHARE (+120 OR) ».
- Captures navigateur ajoutées : `docs/screenshots/go4-browser-tavern.png`, `go4-browser-port-phare.png`, `go4-browser-mara-delivery.png`, `go4-browser-delivered.png`, `go4-browser-hud-delivered.png`, `go4-browser-journal.png`.

### Limites connues

- Les navires PNJ sont déterministes et empruntent des routes fixes entre les trois ports ; aucun combat, abordage ni interaction directe avec eux n'est ajouté (hors périmètre).
- Le temps continue de passer pour le trafic et la simulation pendant que le joueur est à quai dans le monde normal (comme avant pour la simulation) ; l'économie ne s'écoule qu'en mer (`Economy::sea_tick`), et toutes les modales gèlent la simulation.
- Aucun test d'écoute humaine du son ni de manette physique réelle n'a été réalisé ; les mêmes limites WSLg (captures X11 noires) et Chromium SwiftShader/WebGPU logiciel s'appliquent que dans les livraisons précédentes.
- Le SHA final de la branche est celui du commit de livraison indiqué dans le message final ; aucun merge automatique n'est effectué et P2.0 reste gelé.
