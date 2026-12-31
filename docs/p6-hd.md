# GO PIRATES-DEV-AUTONOME-03 - Pirates Reborn HD

Branche : `exp/pirates-dev-autonome-03`
Worktree : `/home/gduval/dev/pirates-dev-autonome-03`
Base : `exp/pirates-gpe-baseline-01` au SHA `82534b976d7c66bd9edca47fbdbc0e748883481c`
Pin GPE conservé : `9ea92c068795f4e924b4cb9dd50cbb9ff13d3ef5` (feature `outline-fonts`)

## 1. Rendu HD réel et configurable

- `src/lib.rs` ouvre désormais la fenêtre en **1920 × 1080 par défaut** (framebuffer réel 1920 × 1080, pas une fenêtre 1440 × 810 contenant un framebuffer 960 × 540).
- Variable de lancement `PIRATES_RESOLUTION=720p|1080p|1440p` : choisit la taille du framebuffer et de la fenêtre native (1280 × 720, 1920 × 1080, 2560 × 1440). Défaut : `1080p`.
- Menu `Options → Affichage` : choix de la **résolution logique de rendu** `720p (1280 × 720)`, `1080p (1920 × 1080)` (défaut) ou `1440p (2560 × 1440)`. Le choix s'applique immédiatement et est persisté dans `pirates.display.v1`.
  - Si la résolution logique correspond au framebuffer hôte (cas par défaut 1080p sur hôte 1080p), le dessin est fait directement dans le framebuffer 1920 × 1080.
  - Sinon, le jeu dessine réellement à la résolution logique choisie dans un tampon dédié puis le présente dans la fenêtre (720p = rendu 1280 × 720 mis à l'échelle, 1440p = suréchantillonnage 2560 × 1440 réduit vers l'hôte). Ce n'est pas un étirement d'un rendu 960 × 540.
- **Distinction explicite** :
  - espace logique d'interface et de monde : 960 × 540 unités ;
  - échelle de rendu = largeur logique / 960 (1,333 à 720p, 2 à 1080p, 2,667 à 1440p) ;
  - étendue de caméra et distances de gameplay inchangées (`camera_for` continue de cadrer 960 × 540 unités monde, `Simulation` inchangée).
- Le `View` de `src/draw.rs` dessine chaque primitive à la résolution physique : traits d'épaisseur mise à l'échelle, texte contour à taille multipliée, art des îles régénéré par échelle, carte générée aux dimensions physiques de la carte, icônes et navire échantillonnés depuis les atlas à la taille physique.
- Plein écran : raccourci natif GPE existant `F11` / `Alt+Entrée` ; fenêtre redimensionnable par défaut (GPE), `Framebuffer` logique conservé et présenté dans la surface.
- Le menu `Affichage` affiche les résolutions réellement disponibles ; aucun réglage factice. La sous-commande `PIRATES_RESOLUTION` règle la taille hôte au lancement, le menu règle la résolution logique à chaud.

## 2. Typographie et interface

- Polices OFL embarquées depuis le catalogue GPE P4 : **Cinzel** (titres, notions, ports), **EB Garamond** (journal, récits, devises), **Lato** (HUD, données, marché, contrôles). Fichiers et licences dans `assets/fonts/` ; provenance et SHA-256 dans `ASSETS.md`.
- Tous les textes des menus GPE, du HUD, du marché, du journal, de la carte, du briefing et des annonces passent par `OutlineFont` de GPE (plus aucune police bitmap générique sur ces écrans).
- Accents français intégrés et testés (`tests/typography`, captures réelles : « Marché », « Entrée / Sud : ouvrir le marché », « Échap », « Partie »).
- Direction artistique retravaillée selon les références fournies :
  - **Menu principal** : illustration port-brise originale en plein cadre HD, cartouche de titre en Cinzel, boutons GPE sur panneau marin.
  - **Journal** : page de parchemin reliée façon carnet de capitaine, coutures de reliure, emblèmes à l'encre, titres Cinzel, textes EB Garamond, registre en bas de page, rose des vents et citation « Le monde est un livre. » quand le carnet est encore court.
  - **Marché** : en-tête bois/titre Cinzel, cartes marchandises sur parchemin avec les icônes originales du pack, bon d'échange clair, carnet de course sombre, prix exacts et gain conservés.
  - **Carte maritime** : papier vieilli, lignes de rhumb, îles hachurées, rose des vents, noms de ports et annotations, cadre bois/laiton.
  - **HUD / pause / menus** : hiérarchie Cinzel/Garamond/Lato, libellés provenant des touches réellement mappées, état du son, résolution.
- Le panneau redondant « Premier Voyage accompli » reste supprimé quand l'annonce temporaire le répète ; les chevauchements déjà corrigés sont conservés.

## 3. Intégration du pack artistique HD

Pack `/mnt/i/PIRATES-DEV-AUTONOME-03.zip` copié sans modification dans `assets/art/` (provenance, tailles, SHA-256 et cellules dans `ASSETS.md` et `assets/art/manifest.json`).

- **Port-Brise, Port-Phare, Port-Anse** : les trois illustrations 1672 × 941 sont utilisées dans les accueils à quai réels respectifs (`source` distincte par port, jamais de réemploi d'un port pour un autre). Port-Brise sert aussi de fond du menu principal.
- **Navires** : cellules Sloop voiles hautes/basses isolées, pivot coque (50 %, 70 %), rotation 16 caps, transparence préservée ; Brig conservé en réserve comme indiqué par le pack.
- **Marchandises** : cellules Sucre, Bois, Outils découpées aux bornes du manifeste et affichées dans les cartes du marché ; Or, Tonneau et Carte disponibles.
- **Décors** : cellules palmiers, forêt tropicale, rochers, maisons et phare utilisées sur les îles ; le phare est placé à Port-Phare ; chaque empreinte est vérifiée sur la terre ferme, la géométrie de collision reste inchangée.
- Les atlas ne sont jamais affichés entiers. Les tests vérifient bornes, transparence, marges et différences des cellules.

### Recherche des anciens travaux graphiques

Recherche effectuée dans tous les branches/refs et dans les fichiers non commités des worktrees préexistants. Seuls des assets de marché locaux non commités existent dans `/home/gduval/dev/pirates-p2x1-da1deb3/assets/market-v01/` (`parchment-panel.png`, `port-brise-background.png`, `port-brise-counter.png`, `sugar-sack.png`, `timber-bundle.png`, `tools-crate.png`). Ils ont été inspectés en lecture seule ; leurs sujets (sucre, bois, outils, Port-Brise) sont déjà couverts par le pack HD plus récent, cohérent et documenté par `manifest.json`, et ces anciens fichiers n'ont pas de provenance commitée. Décision : ne pas les réintroduire, conserver le worktree préexistant intact.

## 4. Briques GPE et fonctionnalités conservées

Conservées intégralement depuis `exp/pirates-gpe-baseline-01` :
- `MenuStack`, widgets `UiBuilder` (boutons, sliders), `UiTheme`/`UiStyleSheet`, `AudioSettings`, `ControlConfiguration`/`ControlMap` pour les 11 actions réassignables clavier/manette avec conflits et défauts, `LocalStorage` (`pirates.audio.v1`, `pirates.controls.v1`, nouveau `pirates.display.v1`), `OutlineFont`, `Audio`/`AudioBus`/`pcm16_mono_wav`.
- Briefing, marché, carte, journal, Premier Voyage, découvertes maritimes, 3 ports, audio mer/port et effets, pause GPE, menu principal Jouer / Options / Quitter.
- Aucun changement des règles économiques, de navigation, de collision, ni de GPE Core ou de son pin.

## 5. Validation

### Gate canonique

```bash
cd /home/gduval/dev/pirates-dev-autonome-03 && bash scripts/check.sh
```

Résultat final : **`EXIT=0`** (journal `/tmp/opencode/go3-final-gate.log`).
Suites : 22 tests lib, `adapter` 9, `audio_direction` 5, `coast` 2, `first_voyage_experience` 8, `gpe_baseline` 10, `navigation` 9, `render` 6, `trade_flow` 5, `navigation_probe` 2 ; Python `Ran 30 tests ... OK (skipped=16)` (skips PowerShell préexistants) ; tests JS du chargeur PASS.

### Tests ciblés ajoutés ou adaptés

- `src/display.rs` : ratios 16:9, aller-retour des trois résolutions, défaut 1080p.
- `src/typography.rs` : chargement des trois TTF OFL, couverture des accents, rendu de texte accentué pour chaque police.
- `src/draw.rs` : atlas marchandises/monde/navires bornés, transparents et distincts ; Emblèmes et rendu du marché.
- `tests/render.rs` : sprites de navire tournés sur 16 caps, voiles hautes/basses distinctes, transparence, alignement du sprite et visibilité aux coins du monde et sur la carte ; test historique du glyphe de secours conservé.
- `tests/gpe_baseline.rs` : menu principal, pause/reprise, audio, **Affichage et persistance de la résolution**, réassignation clavier/manette, conflits, défauts, persistance, rendu HD en lecture seule.
- `tests/audio_direction.rs` et `tests/first_voyage_experience.rs` : préservés et verts.

### Navigateur WebGPU

- `scripts/verify_browser.cjs` : **EXIT=0**, Chromium 140 headless WebGPU SwiftShader, **1055 frames**, 0 erreur console, états natifs/WASM navigation et économie identiques.
- Captures navigateur réelles en 1080p : `docs/screenshots/hd-browser-main.png` (menu), `docs/screenshots/hd-browser-port-phare.png` (arrivée Port-Phare avec l'illustration Port-Phare), ainsi que les captures complètes dans `target/browser-check/`.

### Mesures CPU de rendu

`cargo run --locked --release --example measure` (`/tmp/opencode/go3-measure.log`) :

| Résolution | Premier dessin (cache + polices) | Régime établi (1000 frames) |
|---|---:|---:|
| 960 × 540 (base historique) | 131,782 ms | 1,132 ms |
| 1280 × 720 (720p) | 22,890 ms | 1,838 ms |
| 1920 × 1080 (1080p, défaut) | 42,840 ms | 4,551 ms |
| 2560 × 1440 (1440p) | 79,254 ms | 8,266 ms |

Tick simulation : 0,027 µs (100 000 ticks). Ces mesures sont des coûts CPU de rendu framebuffer (pas une mesure GPU ni une promesse de FPS sur tout matériel). Le premier dessin inclut le décodage unique des polices et des atlas ; les suivants sont stables.

## 6. Limites réelles

- Aucune écoute subjective ni playtest humain n'a été réalisé ; l'acceptation artistique reste à Gotoo.
- Les entrées manette physiques et le basculement plein écran F11/Alt+Entrée par touches réelles n'ont pas été exercés par un humain ; le code GPE correspondant est inchangé et la fenêtre native a été vérifiée par `xwininfo`/processus. La capture X11 native WSLg reste noire ; les captures CPU et navigateur WebGPU sont fournies.
- La capture navigateur utilise le rendu logiciel SwiftShader ; les temps de frame Web ne sont pas représentatifs d'un GPU réel.
- Le réglage `Affichage` agit sur la résolution logique de rendu (et sur la netteté/échelle) ; la taille de la fenêtre hôte native est choisie au lancement par `PIRATES_RESOLUTION` (défaut 1920 × 1080) car l'API publique de GPE fixe le framebuffer à `run()` ; une fenêtre redimensionnable est gérée par GPE.
- Pas de sauvegarde de partie, pas de souris dans le jeu, pas de musique continue. Aucun merge.
