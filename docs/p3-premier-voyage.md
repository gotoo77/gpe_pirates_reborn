# P3 - Premier Voyage

Branche : `exp/pirates-dev-autonome-01`
Worktree : `/home/gduval/dev/pirates-dev-autonome-01`
Base : `exp/p2-first-voyage-autonomous-20261230` (`8188743b53181c6aacc3a28de4cef693f4548521`), issu de P2-X3 `4c73b195ad4b19abe79f8096e8015a184592d16e`.

## Mission

Rendre Pirates Reborn présentable et compréhensible en 5 à 10 minutes sans explication extérieure, tout en préservant les règles existantes de navigation et d'économie, les tests et les worktrees préexistants.

## Ce qui est jouable

- **Briefing d'ouverture** (écran de titre) : rôle de capitaine, boucle en trois étapes, vent, commandes. `Entrée / South` prend la barre. `R` recommence directement, sans rejouer le briefing.
- **Objectif facultatif Premier Voyage** : panneau HUD en trois états (acheter, vendre hors du port d'achat, accompli) avec prochaine étape, plus annonce à l'accomplissement. Il n'impose aucune route et n'altère ni les prix ni la navigation.
- **Marché** : identité du port dans l'en-tête, quantité réglable et pas de 5 avec Maj (ou gâchettes), montant exact à payer / à recevoir, **gain estimé** pendant la sélection de vente et **gain réalisé** dans le retour de transaction. La comptabilité de coût moyen reste une présentation dans `App` ; `Economy` est inchangée.
- **Navigation lisible** : marqueurs de ports hors écran avec distance, noms et titres des ports sur la mer et la carte, points d'intérêt visibles.
- **Journal de bord (`H` / North)** : sept notions accrochées à des situations réelles (cabotage, fret et arrimage, exclusif colonial, amer, flibustier, lettre de marque, chasse-partie). Il gèle le monde comme la carte, se ferme avec `H`, `Échap` ou North, et ne comporte aucun score de complétion. `R` le réinitialise.
- **Découvertes maritimes** : un tonneau à la dérive dans le passage sud de Port-Brise et l'épave du Cormoran à l'est de Port-Anse. Elles n'ajoutent ni or ni marchandise et ne modifient pas l'économie ; elles débloquent une notion et un repère sur la carte.
- **Identité des ports** : Port-Brise, comptoir sucrier ; Port-Phare, havre des charpentiers ; Port-Anse, atelier des outils, chacun avec une devise courte affichée à l'ouverture et en pause.
- **Pause** : panneau des commandes, rappel de l'objectif ou devise du port.
- **Contrôles** : clavier et manette comme en P1/P2, plus `H` / North pour le journal et Maj / gâchettes pour les pas de 5.

## Validation effectuée

```bash
cd /home/gduval/dev/pirates-dev-autonome-01 && bash scripts/check.sh
```

Résultat : **EXIT=0**. Le gate couvre `cargo fmt --check`, `cargo check --locked --all-targets`, `cargo test --locked --all-targets`, Clippy strict natif, build release, check et Clippy WASM, packaging Web, tests Bash/Python, tests du chargeur Web et `git diff --check`. Journal complet conservé dans `/tmp/opencode/gate1.log` lors de la session (les tests `test_up_ps1` sont explicitement `skipped 'PowerShell inaccessible : tests up.ps1 NOT RUN'`, comportement préexistant).

Tests ajoutés (`tests/first_voyage_experience.rs`, 8 tests) :

- briefing d'ouverture : attend une confirmation, ne mute pas la simulation, reset sans briefing ;
- journal : collecte par actions réelles (marché, achat, ports, site maritime), gel du monde, reset ;
- quantité rapide : pas de 5 et bornes 1..30 ;
- découverte maritime : sans effet sur l'or, la cargaison ou les stocks, expiration du bandeau ;
- gain de vente : gain affiché exact et remise à zéro du coût ;
- Premier Voyage accompli par la route réelle Port-Brise -> Port-Phare du fixture existant ;
- vues intro / port / journal / marché distinctes et rendu en lecture seule.

Tous les tests P1/P2 existants restent verts, y compris les 5 tests `tests/trade_flow.rs` et les 5 tests `tests/render.rs` (un premier refactor du rendu a fait échouer le test de visibilité du navire sous les overlays ; l'ordre de dessin du navire après les panneaux a été rétabli avant validation).

### Navigateur WebGPU

```bash
python3 -m http.server 8765 --bind 127.0.0.1 --directory dist
PLAYWRIGHT_MODULE=/home/gduval/dev/otterhome/e2e/node_modules/playwright SOFTWARE_WEBGPU=1 node scripts/verify_browser.cjs
```

Résultat : **EXIT=0**, Chromium 140 headless (WebGPU SwiftShader), 1005 frames, aucune erreur console, état complet natif/WASM identique, état économique natif/WASM identique, captures dans `target/browser-check/`. Le script optionnel `scripts/verify_browser.cjs` comportait une référence préexistante non définie `expectedTrade` ; elle a été complétée par l'extraction de `TRADE_STATE=` du test natif, sans retirer aucune assertion. Un playtest interactif séparé (script externe `/tmp/opencode/playtest.cjs`) a piloté clavier souris/entrée/sortie/journal/carte/pause dans Chromium avec 227 frames et zéro erreur.

### Démarrage natif

```bash
cd /home/gduval/dev/pirates-dev-autonome-01 && cargo run --locked --release --bin pirates-reborn
```

Le binaire release a été lancé sous WSLg (`DISPLAY=:0`). `xwininfo -root -tree` a constaté la fenêtre réelle :

`0x600002 "Pirates Reborn - Premier voyage | 8.4 ms | 82 FPS": ("pirates-reborn" "pirates-reborn")  1440x810+38+59`

Le processus reste actif jusqu'à l'arrêt volontaire. La capture X11 de cette fenêtre est noire sous WSLg (limitation d'affichage/compositeur déjà connue dans les rapports P2-X3) ; les captures de rendu CPU du même code et les captures navigateur WebGPU sont fournies dans `docs/screenshots/p3-*.png`.

## Limites connues

- Pas de sauvegarde, pas de son, pas de souris dans cette passe.
- Les tests matériels manette et un vrai playtest humain sur cinq joueurs ne sont pas réalisés ; seules les entrées clavier simulées et les tests automatisés sont prouvés.
- Le script `verify_browser.cjs` reste une aide optionnelle hors gate ; ses captures `web-*` couvrent le rendu navigateur.
- Aucun merge, aucun changement de GPE Core, aucune modification des worktrees préexistants.
