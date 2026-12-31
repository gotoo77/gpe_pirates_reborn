# GO PIRATES-DEV-AUTONOME-05 — Une mer à toucher

Branche : `exp/pirates-dev-autonome-05`
Worktree : `/home/gduval/dev/pirates-dev-autonome-05`
Base : `exp/pirates-dev-autonome-04` au SHA `84442e7983a87129cbd888ac84186d51abe63e21`
Pin GPE conservé : `9ea92c068795f4e924b4cb9dd50cbb9ff13d3ef5` (feature `outline-fonts`)

## 1. Règles d'intégration GPE pour les interfaces

Nouveau document de référence : [Règles d'intégration UI GPE](gpe-ui-integration-rules.md). Règle retenue : **toute interface visible d'un jeu GPE doit être actionnable au clavier/manette ET au pointeur/tactile selon la plateforme, en utilisant les briques communes**. Aucun changement de GPE Core n'a été effectué.

Briques réellement utilisées :
- `gotoo_pixel_engine::Input` : `mouse_position()`, `mouse_button(MouseButton::Left)`, `touches()` (`TouchPhase::{Started, Moved, Ended, Cancelled}`), `window_focused()`, `window_reset_generation()`.
- `gotoo_pixel_engine::Viewport` (déjà utilisé par GPE) pour la conversion surface/CSS/lettrage vers le framebuffer.
- `gotoo_pixel_engine::ui::resolved` (`ResolvedState`, `ResolvedTarget`, `UiId`, `UiInput`, `UiPointerInput`) pour capturer le geste, gérer survol, appui, activation au relâchement dans la cible, annulation, désactivation et éviter les doubles activations.
- `gotoo_pixel_engine::ui::menu::MenuStack`, `UiBuilder`, widgets boutons et sliders, `ControlConfiguration` / `ControlMap` pour les menus, options audio, affichage, remapping et captures de touches.
- `gotoo_pixel_engine::ui::TouchControls` pour les commandes de navigation à l'écran (multi-touch réel).
- Le `TouchMode` du jeu (`Auto`, `Visible`, `Hidden`) expose `COMMANDES À L'ÉCRAN` dans `Options → Affichage`.

**Manque moteur constaté** : aucun blocage GPE n'a nécessité de modification du moteur. Deux limites de l'API publique sont documentées et contournées dans le jeu, sans changer GPE :
1. `Input` n'a pas de constructeur public permettant d'injecter des événements souris/tactile depuis un test d'intégration externe ; les tests unitaires du jeu utilisent donc un instantané sémantique (`Controls::pointer*`) et les événements réels sont vérifiés dans Playwright.
2. `winit 0.30` en Web multiplie les coordonnées pointeur/tactile par `devicePixelRatio` alors que `devicePixelContentBoxSize` du canvas testé reste en pixels CSS ; `web/index.html` neutralise donc `devicePixelRatio` côté page (commentaire explicite dans le fichier) afin que les coordonnées restent en CSS px et que GPE les mappe correctement vers le framebuffer via son `Viewport`.

## 2. Priorité 1 — Interfaces multimodales

- Nouveau module `src/interface.rs` : toutes les cibles interactives, en espace logique 960 × 540, partagées par le dessin et le hit-testing (`UiTarget`, `UiId` stables, `update_pointer`). Les cibles désactivées restent visibles mais ne peuvent ni être survolées ni activées.
- Conversion unique : GPE fournit déjà `Input` en coordonnées framebuffer (transformation CSS/DPR/viewport/lettrage incluse). `framebuffer_to_logical` convertit framebuffer → 960 × 540, puis `MenuSystem` convertit vers l'espace de sa surface via l'origine du panneau. `logical_to_framebuffer` permet les tests aller-retour. Aucune double transformation.
- Couverture réelle :
  - **Menu principal / pause / options audio / affichage / commandes / réassignation / capture / retour** : `MenuSystem` transmet désormais `UiInput { nav, pointer, touches: &[] }` à GPE. Les boutons et sliders GPE sont cliquables, glissables, activables au tap ; survol et pression sont soulignés, le focus clavier/manette conserve le style GPE. `Options → Affichage` ajoute le bouton `COMMANDES À L'ÉCRAN : AUTO / VISIBLES / MASQUÉES`. Le remapping reste effectif (test `menu_options_display_sliders_and_control_remapping_are_pointer_driven`) et la page de capture affiche `CLAVIER` ou `MANETTE` attendu.
  - **Marché** : cartes Sucre / Bois / Outils cliquables, onglets Acheter / Vendre, boutons `-5`, `-`, `+`, `+5` (modification rapide explicite au pointeur), confirmation, bouton `FERMER` dans l'en-tête. Le pas de 5 clavier (`Maj`) est conservé. Une activation = une transaction (pas de double achat, pas d'achat sur relâchement hors zone ou annulation).
  - **Taverne** : onglets des quatre interlocuteurs, bouton principal (accepter / remettre), bouton secondaire d'abandon en deux temps (`ABANDONNER` puis `CONFIRMER L'ABANDON`), bouton `FERMER`.
  - **HUD** : boutons cliquables `MARCHÉ`, `TAVERNE`, `CARTE`, `JOURNAL`, `PAUSE`. `MARCHÉ` et `TAVERNE` sont dessinés gris/éteints et désactivés en mer ; actifs à quai. Le panneau d'accueil de port ajoute `MARCHÉ`, `TAVERNE` et `MASQUER`.
  - **Carte / journal** : bouton `FERMER` visible et cliquable en haut à droite ; le bas du journal affiche l'état du contrat.
  - **Briefing** : bouton `Entrée / Sud / clic : prendre la barre` cliquable.
- Gestion des gestes : `resolved::update` capture l'appui, n'active qu'au relâchement dans la même cible, abandonne sur relâchement extérieur, annule sur `TouchPhase::Cancelled`/perte de focus (`ResolvedState::suspend()`), et les modales changent complètement la liste de cibles : aucun clic ne traverse une modale.
- États visuels : survol (bordure claire et fond éclairci), pression (bordure/or fond), focus clavier/manette (styles GPE), sélection (marchandise, onglet, interlocuteur), désactivation (couleur éteinte, cible `enabled: false`).

## 3. Priorité 2 — Premier voyage sans clavier

- `TouchControls` GPE configuré dans `interface::touch_controls_config` et dessiné au-dessus de la scène en mode jeu uniquement (jamais dans un menu ou une modale) :
  - D-pad : gauche/droite = barre, haut/bas = hisser/baisser les voiles.
  - Boutons : `M` = action contextuelle (`INTERACT`), `P` = pause, `C` = carte, `J` = journal.
  - Les boutons sont dimensionnés à environ 180 px pour le D-pad et 84 px pour les boutons à 1080p (mise à l'échelle de la surface), placés au-dessus du HUD. Le HUD reste entièrement cliquable/tappable et donne accès au marché et à la taverne.
- Multi-touch : `TouchControls` suit un contact propriétaire pour le D-pad et des contacts indépendants pour les boutons. Test navigateur : doigt 1 sur `barre droite` + doigt 2 sur `journal` ouvre le journal, puis le relâchement libère toutes les actions (vérifié par stable HUD après fermeture et par `reset_touch`).
- Mode : `Auto` (visible au premier toucher grâce à `TouchVisibility::AfterFirstTouch`), `Visibles` (utilisable à la souris seule pour la navigation), `Masquées`. Le mode est modifiable dans `Options → Affichage` ; il n'encombre donc jamais le jeu clavier/manette par défaut.
- Bossage déterministe de la barre virtuelle : les intents tactiles `pirates.touch.{left,right,up,down}` sont convertis en impulsions au front montant (un pas de barre par appui), consommées par la boucle de simulation fixe. Un appui maintenu ne fait pas défiler plusieurs caps et un relâchement ne laisse aucune action maintenue. Le clavier/manette garde exactement sa barre continue d'origine.
- Flux complet au doigt vérifié dans Chromium paysage 844 × 390, DPR 2, `hasTouch: true, isMobile: true` : menu → briefing → taverne → Mara → accepter → marché → `+5`, `+`, `+` → acheter 8 SUCRE → contrôles virtuels → naviguer vers Port-Phare → taverne → Mara → remettre → `+120 OR` → journal → carte → retour. Le même flux est exécuté à la souris seule (contrôles virtuels `Visibles`) dans le même script. Captures : `docs/screenshots/go5-browser-touch-*.png` et `go5-browser-mouse-*.png`.
- Paysage : `web/index.html` dimensionne le canvas en 16:9 (`min(100vw, 100vh * 16 / 9)`), sans second HTML de jeu. En portrait, un panneau `Tournez votre appareil en paysage pour jouer à Pirates Reborn.` est affiché ; le portrait n'est pas qualifié pour le jeu.
- Correction DPR Web : sur le build testé, `devicePixelRatio = 2` doublait les coordonnées pointeur/tactile dans winit 0.30 ; `web/index.html` neutralise cette échelle avant le chargement WASM pour rester en pixels CSS cohérents avec `devicePixelContentBoxSize`. Vérifié par clic souris et tap tactile avec DPR 2, puis redimensionnement de 1100 × 700 à 1000 × 640.

## 4. Priorité 3 — Direction artistique

- **Îles** (`draw::build_island_art`) : suppression du damier vert répétitif et des palmiers vectoriels primitifs isolés. La terre utilise maintenant un bruit multi-échelle (grosses masses, clairières, dithering fin) assombri vers l'intérieur, avec des palettes distinctes :
  - Île de la Brise : plaine de canne à sucre (tons clairs, plantations de palmes + cannes de sucre auprès du comptoir) ;
  - Île du Phare : bois et chantier (forêt dense, piles de bois, phare conservé) ;
  - Île de l'Anse : île rocheuse et forge (rochers, marques de forge, teintes olive) ;
  - Grande Dorsale : massif sauvage dense (forêt sombre, rochers, aucun village).
  Les vrais sprites `world-atlas.png` (palmiers, forêt, rochers, village) sont utilisés en massifs regroupés par zones, avec contrôle d'empreinte sur la terre ferme ; la géométrie `land_contains` et les frontières navigables ne sont pas modifiées.
- **Mer** (`draw::ocean`) : bandes de houle larges ancrées dans le monde et animées par l'horloge de simulation, ondulations moyennes, éclats plus clairs, écume ; les hauts-fonds turquoise et l'écume côtière restent dans les tons d'origine. Sillage orienté selon le cap et la vitesse pour le navire joueur et pour chaque navire PNJ.
- **Ports** : l'illustration n'est plus une carte centrée qui masque le navire. `port_welcome` dessine un panneau ancré à gauche (`PORT_PANEL`, x 14..238, y 78..338) avec l'illustration 200 × 112, le nom du port, `ACCUEIL À QUAI`, les boutons `MARCHÉ`, `TAVERNE` et `MASQUER` ; il s'efface dès que le navire quitte le port et peut être masqué manuellement. Les trois illustrations restent distinctes par port.
- **Navigation** : libellé `VOUS` au-dessus du navire joueur, navires PNJ en Brig distincts avec nom et cargaison ; les étiquettes PNJ sont placées par priorité et évitent les panneaux, les étiquettes de port, le navire joueur et les autres navires (placement alternatif dessous, puis nom seul, puis masquage). Les repères de ports hors écran restent bornés à l'écran.
- **HUD** : HUD condensé en deux bandes utiles : statistiques, puis boutons d'action cliquables + or/cale/jour + boussole. Les consignes sont regroupées en une ligne de pied de page, le texte manette redondant est retiré du HUD (il reste dans Options → Commandes), et le bas de page n'est plus coupé. Les actions indisponibles en mer sont grisées. Cibles : `src/interface.rs::MARKET_BUTTON`, `TAVERN_BUTTON`, `CHART_BUTTON`, `JOURNAL_BUTTON`, `PAUSE_BUTTON`.
- **Carte** (`draw::build_chart_art`) : masque issu de la vraie géométrie du monde, hachures diagonales sur les terres, double liseré de côte, diffusion turquoise pâle autour des côtes, sondes, échelle en unités et rose des vents ; les marqueurs dynamiques (ports, sites, navire joueur) restent calculés par la même projection exacte.
- **Journal** : bouton `FERMER` visible, ligne d'état du contrat, identité carnet conservée.

Aucun nouvel asset externe n'a été introduit. Les besoins futurs éventuels de texture sont consignés dans [ASSET-NEEDS.md](../ASSET-NEEDS.md), sans bloquer cette livraison.

## 5. Captures avant / après

Les captures « avant » de P04 restent dans `docs/screenshots/hd-*` et `docs/screenshots/go4-*`. Captures P05 (1920 × 1080, rendu CPU déterministe sauf mention navigateur) :

| Écran | P04 (avant) | P05 (après) |
|---|---|---|
| Menu principal | `docs/screenshots/hd-main-menu-1080.png` | `docs/screenshots/go5-main-menu.png` |
| Mer / Port-Brise à quai | `docs/screenshots/hd-sea-1080.png` | `docs/screenshots/go5-sea-port-brise.png` |
| Port-Phare | `docs/screenshots/hd-port-phare-1080.png` | `docs/screenshots/go5-port-phare.png` |
| Port-Anse | `docs/screenshots/hd-port-anse-1080.png` | `docs/screenshots/go5-port-anse.png` |
| Marché | `docs/screenshots/hd-market-1080.png` | `docs/screenshots/go5-market.png` |
| Taverne — Basile | `docs/screenshots/go4-tavern-basile-1080.png` | `docs/screenshots/go5-tavern-basile.png` |
| Taverne — marchand local | `docs/screenshots/go4-tavern-local-1080.png` | `docs/screenshots/go5-tavern-local.png` |
| Taverne — Mara offre / livraison | `docs/screenshots/go4-tavern-mara-offer-1080.png`, `go4-tavern-delivered-1080.png` | `docs/screenshots/go5-tavern-mara-offer.png`, `go5-tavern-delivered.png` |
| Carte | `docs/screenshots/hd-chart-1080.png` | `docs/screenshots/go5-chart.png` |
| Journal | `docs/screenshots/hd-journal-1080.png` | `docs/screenshots/go5-journal.png` |
| Trafic en mer | `docs/screenshots/go4-traffic-sea-1080.png` | `docs/screenshots/go5-traffic-sea.png` |
| Commandes tactiles (paysage) | sur boucle P04 : aucun écran tactile | `docs/screenshots/go5-touch-landscape.png` |
| Navigateur tactile : en mer / Port-Phare / livraison / journal | — | `docs/screenshots/go5-browser-touch-sailing.png`, `go5-browser-touch-port-phare.png`, `go5-browser-touch-delivered.png`, `go5-browser-touch-journal.png` |
| Navigateur souris : Port-Phare / livraison / journal / carte | — | `docs/screenshots/go5-browser-mouse-port-phare.png`, `go5-browser-mouse-delivered.png`, `go5-browser-mouse-journal.png`, `go5-browser-mouse-chart.png` |
| Indication paysage portrait | — | `docs/screenshots/go5-browser-portrait-hint.png` |

Reproduction CPU : `cargo run --locked --release --example capture -- /tmp/opencode/go5-final-caps` puis conversion PPM → PNG (`ffmpeg`). Captures navigateur : `target/browser-pointer/*.png` après `scripts/verify_pointer.cjs`.

## 6. Validation

### Gate canonique

Commande : `bash scripts/check.sh` dans `/home/gduval/dev/pirates-dev-autonome-05` (journal `/tmp/opencode/go5-final-gate.log`).

Résultat réel : **`GATE_EXIT=0`**.

- `cargo fmt --all -- --check`, `cargo check --locked --all-targets`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo build --locked --release`, `cargo check`/`clippy --target wasm32-unknown-unknown`, `python3 -B scripts/package_web.py`, `bash -n up.sh scripts/check.sh`, `git diff --check` : OK.
- Rust : **44** tests lib (dont `interface` 5, `tavern` 3, `traffic` 4, `contract` 6), `adapter` 9, `audio_direction` 5, `coast` 2, `first_voyage_experience` 8, `gpe_baseline` 10, `living_archipelago` 6, `navigation` 9, **`pointer_interface` 11**, `render` 6, `trade_flow` 5, `navigation_probe` 2 ; 0 échec, 0 ignoré.
- Python `unittest` : `Ran 30 tests ... OK (skipped=16)` — 16 skips PowerShell préexistants (pas de PowerShell dans l'environnement).
- `node --test web/boot.test.mjs` : 1 pass, 0 fail.

### Tests ciblés ajoutés

- `src/interface.rs` (5 tests) : conversion framebuffer → logique à 720p/1080p/1440p et bornes, aller-retour logique/framebuffer, lettrage via `Viewport` puis conversion logique, cibles désactivées non survolées/non activées, capture/relâchement hors cible/annulation, cible tactile configurée (D-pad, boutons, placement au-dessus du HUD, modes Auto/Visible/Hidden).
- `tests/pointer_interface.rs` (11 tests) : menu principal → briefing → pause → reprise par clic ; HUD à quai vs en mer ; marché par clic (choix marchandise, onglet, `+5`, `-`, `+`, transaction unique, pas de double achat) ; relâchement hors cible et annulation ; tap tactile identique à la souris ; taverne (interlocuteurs, acceptation sans coût, abandon avec confirmation) ; remise de contrat par clic payée une seule fois ; panneau de port ancré, masquable et restauré en quittant le port ; modales gelant le monde et bloquant les cibles du HUD ; options, affichage, mode tactile, slider audio glissé et remapping clavier toujours effectif ; impulsion de barre virtuelle unique par appui.
- `tests/gpe_baseline.rs`, `tests/living_archipelago.rs`, etc. : conservés et verts (12 actions GPE, trafic, économie, contrats).
- `scripts/verify_pointer.cjs` (nouveau) : playtest navigateur réel, décrit ci-dessous.

### Tests navigateur réels (Playwright/Chromium headless, WebGPU SwiftShader)

- `PLAYWRIGHT_MODULE=/home/gduval/dev/otterhome/e2e/node_modules/playwright SOFTWARE_WEBGPU=1 node scripts/verify_browser.cjs` : **EXIT=0**, Chromium `140.0.7339.16`, GPU logiciel `google/swiftshader`, **1001 frames**, 0 erreur console, états natif/WASM identiques (`nativeWasmState`, `nativeWasmTradeState`). Moyenne mesurée dans ce navigateur logiciel : **52,049 ms/frame**.
- `PLAYWRIGHT_MODULE=... node scripts/verify_pointer.cjs` : **EXIT=0** en 2 min 01 s, Chromium `140.0.7339.16`, **882 frames** dans le parcours souris, **1478 frames** dans le parcours tactile, **0 erreur console**. Le script n'appelle aucune action métier depuis JavaScript : il utilise `page.mouse.move/click/down/up` sur le canvas WebGPU et, pour le tactile, `Input.dispatchTouchEvent` de Chromium (vrais événements `pointerdown/up` `pointerType: "touch"` + `touchstart/end` convertis par winit en `Input::touches`).
  - **Souris seule** (`mouse-01` à `mouse-19`) : menu → options → affichage → mode `COMMANDES À L'ÉCRAN : VISIBLES` → retour → jouer → briefing → taverne → Mara → accepter → marché → `+5`, `+`, `+` → acheter 8 SUCRE → fermer → navigation complète avec contrôle virtuel souris (D-pad affiché) → arrivée Port-Phare vérifiée par échantillonnage du panneau de port (`(20, 200)` = INK) → taverne → Mara → remise (+120 OR, l'écran change) → second clic = nouvelle offre, pas une seconde prime → journal → fermer → carte → fermer → retour au monde.
  - **Tactile mobile paysage** (`844 × 390`, DPR 2, `hasTouch: true`, `isMobile: true`) : même boucle complète sans clavier, avec taps tactiles, achat par tap, navigation par D-pad tactile, arrivée vérifiée par le panneau de port, remise du contrat, journal/carte avec retour. Multi-touch explicite : contact 1 sur barre droite + contact 2 sur `J` ouvre le journal ; après relâchement, le HUD est stable et aucune commande ne reste maintenue.
  - **DPR 2 + redimensionnement** : contexte 1100 × 700 à `deviceScaleFactor: 2`, clic sur `JOUER` vérifié, redimensionnement à 1000 × 640, clic sur `PRENDRE LA BARRE` vérifié.
  - **Portrait** : message `Tournez votre appareil en paysage...` vérifié visible ; le portrait n'est pas considéré comme un mode de jeu qualifié.
- Limites des preuves navigateur : GPU logiciel SwiftShader, pas de téléphone physique, pas de test de latence réelle ; les touches sont des événements tactiles Chromium émulés, pas un écran tactile matériel. Le parcours souris/tactile vérifie le rendu et les changements d'écran réels, les états économiques exacts étant couverts par les tests Rust et les captures inspectées.

### Mesures avant / après (mêmes conditions)

**Rendu CPU (`cargo run --locked --release --example measure`, exécutions séquentielles)** :

| Mesure | P04 (`84442e7`) | P05 | Écart |
|---|---:|---:|---:|
| Tick Simulation (100 000) | 0,029 µs | 0,043 µs | bruit même ordre |
| Dessin 960 × 540 (1000 frames) | 1,230 ms | 1,338 ms | +0,108 ms |
| Dessin 1280 × 720 | 1,945 ms | 2,011 ms | +3,4 % |
| Dessin 1920 × 1080 | 4,997 ms | 5,650 ms | +13,1 % |
| Dessin 2560 × 1440 | 8,984 ms | 9,292 ms | +3,4 % |
| Dessin monde vivant 1080p (3 PNJ) | 4,687 ms | 4,876 ms | +4,0 % |
| Dessin taverne 1080p | 4,401 ms | 4,267 ms | −3,0 % |
| Premier dessin 1080p (art paresseux inclus) | 54,151 ms | 60,530 ms | +11,8 % |

Conclusion : pas de dégradation substantielle ; le rendu reste très inférieur à 16,7 ms par frame à 1080p/1440p en CPU local. Ces chiffres ne sont pas une promesse de 60 FPS GPU : la présentation réelle dépend de la machine et du navigateur.

**Taille Web** : `pirates_bg.wasm` P04 `27 094 906` octets → P05 `27 191 354` octets (+96 448 octets, +0,36 %) ; `dist` ≈ 27 Mo dans les deux cas.

**Démarrage Web** (temps réel depuis `page.goto` jusqu'à 30 puis 100 frames, 3 essais alternés, Chromium/SwiftShader, très variable) :
- P04 : 30 frames `[4204, 3220, 3014]` ms ; 100 frames `[8175, 6860, 6618]` ms.
- P05 : 30 frames `[2727, 4493, 5311]` ms ; 100 frames `[6602, 8810, 14496]` ms.
La taille ajoutée est marginale ; la variance provient du rendu logiciel WebGPU, pas d'un chargement supplémentaire mesuré.

**Démarrage natif** (apparition de la fenêtre dans `xwininfo -root -tree`, 3 essais) : P04 `[492, 58, 89]` ms (premier essai à froid), P05 `[67, 89, 89]` ms.

## 7. Commandes

Natif :
```bash
cd /home/gduval/dev/pirates-dev-autonome-05 && cargo run --locked --release --bin pirates-reborn
```

Web :
```bash
cd /home/gduval/dev/pirates-dev-autonome-05 && python3 -B scripts/package_web.py && python3 -m http.server 8765 --bind 127.0.0.1 --directory dist
# puis ouvrir http://127.0.0.1:8765/
```

Commandes générales (clavier / manette) inchangées : `Entrée`/Sud marché/confirmer, `E`/gâchette droite taverne, flèches barre/voiles, `Tab`/Nord achat-vente, `Échap`/Start pause-retour, `H` journal, `M` carte, `S` son, `R` nouvelle partie ; réassignables dans Options → Commandes.

## 8. Limites restantes

- Pas de test sur téléphone physique ni sur manette physique ; pas de test d'écoute audio humain (comme dans les livraisons précédentes).
- Pas d'outil `xdotool`/`ydotool` installé dans cet environnement : la souris native n'a pas pu être injectée dans la fenêtre native ; sa logique est la même entrée GPE que le Web (tests Rust + Playwright).
- Le navigateur de test utilise WebGPU logiciel SwiftShader ; les FPS réels ne sont pas qualifiés.
- Le portrait n'est pas jouable : indication de rotation seulement.
- Le mode `COMMANDES À L'ÉCRAN` n'est pas persisté entre sessions (réglage de session) ; les préférences audio/commandes/résolution existantes restent persistées.
- Aucun nouvel asset artistique ; les améliorations réutilisent les atlas P03/P04. Les souhaits de textures futures sont dans `ASSET-NEEDS.md`.
- Aucun changement des règles d'économie joueur, de navigation, de collision, du trafic/contrats existants, du pin GPE ou de P2.0/P2.0 lab.
