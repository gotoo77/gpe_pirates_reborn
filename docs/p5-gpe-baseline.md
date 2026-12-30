# GPE Baseline - Menus, commandes, audio et typographie

Branche : `exp/pirates-gpe-baseline-01`
Worktree : `/home/gduval/dev/pirates-gpe-baseline-01`
Base : P4 `47348476c3cea18c2921b39bd1945d634fb302b8` (dernier P4 avec le pack d'assets fourni ; le GO cite aussi `c8320efec2c9682a9f3a5550d131784a24501ba7`, le commit P4 juste avant le remplacement des assets).
Pin GPE conservé : `9ea92c068795f4e924b4cb9dd50cbb9ff13d3ef5` (`outline-fonts` activé dans `Cargo.toml`).

## Résultat jouable

Le jeu démarre sur un **menu principal** illustré (l'illustration Port-Brise originale en fond) avec **JOUER / OPTIONS / QUITTER**. `JOUER` ouvre le briefing de mission conservé, qui mène à la barre. En jeu, `Échap` ouvre le **menu de pause** (REPRENDRE / OPTIONS / MENU PRINCIPAL / QUITTER). `OPTIONS` contient **AUDIO** (master, musique/ambiances, effets, interface), **COMMANDES** (11 actions réassignables clavier et manette, détection de conflit, restauration des défauts) et RETOUR. Les réglages sont persistés par `LocalStorage` de GPE (`pirates.audio.v1`, `pirates.controls.v1`).

L'interface a été retravaillée : marché façon comptoir marchand sur papier, journal façon carnet de capitaine relié, carte sur papier vieilli avec rose des vents et annotations, briefing en lettre de mission, HUD et menus en polices OFL embarquées. Les règles de navigation, de collision et d'économie ne sont pas modifiées ; les tests P1/P2/P3/P4 restent préservés.

### Lancement

```bash
cd /home/gduval/dev/pirates-gpe-baseline-01 && cargo run --locked --release --bin pirates-reborn
```

Commandes par défaut :
- Clavier : flèches (`gauche/droite` barre ou quantité, `haut/bas` voiles ou sélection), `Entrée` interagir/confirmer, `Tab` achat/vente, `H` journal, `M` carte, `S` son (preset discret → coupé → normal), `Échap` pause/retour, `R` nouvelle partie.
- Manette : D-pad barre/voiles/sélection, `Sud` interagir/confirmer, `Nord` achat/vente, `L1` journal, `Ouest` carte, `Start` pause/retour, `R1` son, `Select` nouvelle partie. La gouverne analogique (`LeftStickX`, seuil ±0,35) est conservée.
- Les indications du HUD et du marché sont générées depuis les associations actives (`app.controls`) et non plus codées en dur.

### Menu et Web

- `Quitter` en natif renvoie `GameResult::Exit`. Sur Web, `Quitter` ne ferme pas la page de force : le menu affiche « FERMEZ L'ONGLET POUR QUITTER LE JEU » et reste réactif.
- Le paquet Web est construit par `python3 -B scripts/package_web.py` ; `dist/` est ignoré par Git.

## Composants GPE effectivement réutilisés

| Brique GPE | Usage dans Pirates |
|---|---|
| `ui::menu::MenuStack` | Pile de pages unique pour menu principal, pause, options, audio, commandes, réassignation et capture. |
| `ui::menu::AudioSettings` | Source unique des 4 volumes (master, Music, Sfx, Ui), y compris pour les presets rapides `S`. |
| `ui::experimental::run_headless_styled` | Traitement des entrées de menu et de la logique des contrôles GPE sans rendu. |
| `ui::experimental::run_with_input_styled_outline` + `UiOutlineText` | Rendu des widgets de menu avec police contour OFL. |
| `UiTheme`, `UiStyleSheet`, `UiComponentStyle`, `UiStyleOverride` | Thème maritime, états focus/hover/actif des boutons et sliders. |
| `UiBuilder::button`, `slider_f32`, `keyed`, `text` | Contrôles réels des pages Options, Audio, Commandes et Réassignation. |
| `ControlConfiguration`, `ControlAction`, `BindingSlot`, `ControlContext`, `ControlMap`, `ActionId`, `ControlBinding`, `ConfigurationError` | Actions sémantiques, mappings clavier/manette par défaut, validation, détection de conflit, `apply_to`. |
| `ui::standard_menu_controls` | Navigation standard des menus (flèches/WASD/D-pad/stick + confirmation). |
| `Frame::storage` (`LocalStorage`) | Persistance des volumes et des associations. |
| `outline_text::OutlineFont`, `Framebuffer::draw_image_fit`, `Image::decode_png` | Typographie et illustration Port-Brise. |
| `Audio`, `AudioBus`, `SoundId`, `PlaybackId`, `pcm16_mono_wav` | Boucles d'ambiance mer/port et effets courts originaux. |

### Source unique du volume

`App::audio: AudioSettings` est la seule valeur de volume. Les sliders de la page Audio et le raccourci `S` la modifient ; `App::sync_audio` la transmet à `SoundDirector::sync`, qui applique dans l'ordre :
- `set_master_volume(master)` ;
- `set_bus_volume(Music, music)` pour les ambiances ;
- `set_bus_volume(Sfx, sfx)` pour les effets de jeu ;
- `set_bus_volume(Ui, ui)` pour l'effet de confirmation de menu.

Valeurs initiales : `master=0.80`, `music=0.30`, `sfx=0.45`, `ui=0.45`. Le preset `S` cycle `Discret → Coupé → Normal`, et toute valeur personnalisée est étiquetée `SON : PERSONNALISÉ`. Les paliers `PauseSettingsMenu::AudioSettings::default()` (1,0) ne sont pas utilisés comme défaut de jeu.

### Mapping sémantique et réassignation

Actions déclarées dans `src/controls.rs` (index stable, identifiant `pirates.*`, libellé français) :
- barre à gauche / barre à droite ; hisser / baisser les voiles ; ouvrir/confirmer ; achat/vente ; journal de bord ; carte ; pause/retour ; son ; nouvelle partie.

Chaque action possède un slot clavier et un slot manette éditables. Le flux réel :
1. `Menu principal → Options → Commandes` liste les actions avec leurs associations réelles clavier et manette.
2. Sélectionner une action → `CLAVIER` ou `MANETTE` → l'écran de capture attend une touche/bouton (Échap/Start/Est annule).
3. `ControlConfiguration::replace` valide la famille de source, détecte les conflits et refuse atomiquement en cas d'erreur ; le message français indique les actions en conflit (ex. `CONFLIT : BARRE À GAUCHE ET BARRE À DROITE PARTAGENT DÉJÀ CETTE COMMANDE`).
4. `RESTAURER LES COMMANDES PAR DÉFAUT` réapplique les défauts `ControlConfiguration::restore_defaults()` + `apply_to`.
5. Succès → mise à jour immédiate de `ControlMap`, des libellés HUD/marché, et sauvegarde dans `pirates.controls.v1`.

Les mutateurs de `Input` n'étant pas publics dans GPE, la détection d'une nouvelle touche au clavier/manette parcourt les tables locales exhaustives `KEYS` et `PAD_BUTTONS` et interroge `Input::key`/`gamepad_button_any` (voir mouvements proposés plus bas).

## Typographie et direction artistique

- **Cinzel** (`assets/fonts/cinzel/font.ttf`) : titres de menus, noms de notions du journal, noms de ports, titres de panneaux et cartouche du menu principal.
- **EB Garamond** (`assets/fonts/ebgaramond/font.ttf`) : récits, briefing, journal, devises des ports, texte courant de la carte et du marché.
- **Lato** (`assets/fonts/lato/font.ttf`) : données, HUD, contrôles, libellés de prix, menus GPE.
- Les trois fichiers TTF et leurs `OFL.txt` proviennent du catalogue GPE P4 au pin ; provenance et SHA-256 dans `ASSETS.md`. Aucun accès système ou réseau.
- Le texte accentué français est utilisé dans les menus, le briefing, le marché, le journal, le HUD et la carte. Un test vérifie la couverture des accents pour les trois polices et le rendu effectif (`tests/typography`).

### Avant / après (mêmes états, captures réelles)

| État | Avant (P4) | Après (GO3) |
|---|---|---|
| Accueil principal | `docs/screenshots/p4-intro.png` (briefing) | `docs/screenshots/go3-main-menu.png` |
| Briefing | `docs/screenshots/p4-intro.png` | `docs/screenshots/go3-briefing.png` |
| Port-Brise à quai | `docs/screenshots/p4-port-brise.png` | `docs/screenshots/go3-sea-port-brise.png` |
| Navigation en mer | `docs/screenshots/p4-sailing.png` | `docs/screenshots/go3-sailing.png` |
| Marché Port-Brise | `docs/screenshots/p4-market-brise.png` | `docs/screenshots/go3-market-brise.png` |
| Marché Port-Phare | `docs/screenshots/p4-market-phare-sell.png` | `docs/screenshots/go3-market-phare-sell.png` |
| Journal de bord | `docs/screenshots/p4-journal.png` | `docs/screenshots/go3-journal.png` |
| Pause | `docs/screenshots/p4-pause.png` | `docs/screenshots/go3-pause-menu.png` |
| Carte | `docs/screenshots/p4-chart.png` | `docs/screenshots/go3-chart.png` |

Nouveaux écrans et preuves navigateur :
- `docs/screenshots/go3-options.png`
- `docs/screenshots/go3-audio.png`
- `docs/screenshots/go3-controls.png`
- `docs/screenshots/go3-rebind.png`
- `docs/screenshots/go3-capture-conflict.png`
- `docs/screenshots/go3-browser-main.png`, `go3-browser-briefing.png`, `go3-browser-market.png`, `go3-browser-journal.png`, `go3-browser-controls-remapped.png`, `go3-browser-pause.png`

Note : la capture X11 native reste noire sous WSLg (limitation connue, déjà constatée en P2-X3/P4) ; les captures ci-dessus sont CPU déterministes et navigateur WebGPU réelles.

## Validation exécutée

### Gate canonique

```bash
cd /home/gduval/dev/pirates-gpe-baseline-01 && bash scripts/check.sh
```

**Résultat final : `GATE_EXIT=0`** (journal `/tmp/opencode/go3-gate-delivery.log`), avec :
- `cargo fmt --all -- --check`
- `cargo check --locked --all-targets`
- tests natifs : **20 tests lib** + suites d'intégration, dont :
  - `tests/gpe_baseline.rs` : **8/8**
- `tests/audio_direction.rs` : **5/5**
- `tests/first_voyage_experience.rs` : **8/8**
- `tests/trade_flow.rs` : **5/5**
- `tests/render.rs` : **5/5**
- `tests/adapter.rs` : **9/9**
- `tests/navigation.rs` : **9/9**
- `tests/coast.rs` : **2/2**
- `cargo clippy --locked --all-targets -- -D warnings`
- build release natif
- check et Clippy WASM
- `scripts/package_web.py`
- tests Python : `Ran 30 tests ... OK (skipped=16)` (skips PowerShell préexistants)
- `node --test web/boot.test.mjs`
- `git diff --check`

### Tests ciblés ajoutés

`tests/gpe_baseline.rs` couvre :
- flux menu principal → briefing → prise de barre ;
- pause via `step`/menu GPE, gel de la simulation, reprise, absence de fuite d'input ;
- page Audio : modification d'un slider → `App::audio` → `NoopAudio` (master/Music/Sfx/Ui) ;
- réassignation clavier effectuée par le menu (capture `A`), conflit détecté sans mutation, restauration des défauts par le bouton du menu ;
- capture manette refusant une touche clavier (`SOURCE INVALIDE`) et acceptant un bouton manette ;
- persistance audio + commandes via un `LocalStorage` de test ;
- `Quitter` natif → requête de sortie unique ;
- rendu distinct et lecture seule des vues menu/options/audio/commandes ;
- reset conservant les préférences et fermant les états transitoires.

`tests/audio_direction.rs` vérifie les 7 sons enregistrés une seule fois, la boucle unique port/mer, l'absence de doublon, pause/reprise/reset, les 3 bus appliqués depuis `AudioSettings`, les 4 effets et l'absence de blocage si `register_wav` échoue.

### Démarrage natif

```bash
cd /home/gduval/dev/pirates-gpe-baseline-01 && cargo run --locked --release --bin pirates-reborn
```

Le binaire release a été lancé sous WSLg (`DISPLAY=:0`) ; la fenêtre réelle est constatée par :
`0x600002 "Pirates Reborn - Premier voyage | 19.1 ms | 79 FPS": ("pirates-reborn" "pirates-reborn")  1440x810+38+59`
Le processus `./target/release/pirates-reborn` reste actif et le journal de lancement est vide (aucune erreur audio/runtime). La capture X11 native WSLg étant noire, les preuves visuelles sont les captures CPU et navigateur.

### Navigateur WebGPU

```bash
cd /home/gduval/dev/pirates-gpe-baseline-01
python3 -m http.server 8765 --bind 127.0.0.1 --directory dist
PLAYWRIGHT_MODULE=/home/gduval/dev/otterhome/e2e/node_modules/playwright SOFTWARE_WEBGPU=1 node scripts/verify_browser.cjs
```

- **EXIT=0**, **1118 frames**, 0 erreur console, états natifs/WASM navigation et économie identiques, captures dans `target/browser-check/`.
- Le script optionnel a été adapté au nouvel enchaînement menu principal → briefing → mer → marché (sans supprimer d'assertion existante). Ses attentes clavier sont passées de 60 à 120 ms après une défaillance transitoire de timing sous SwiftShader (capture prise avant le tick de vente) ; les passes suivantes sont vertes.
- Playtest navigateur séparé (menu principal, briefing, marché avec achat, voile, journal, carte, pause, Options, Commandes, réassignation réelle de `Barre à gauche` vers `A`, retour en jeu) : **EXIT=0**, 371 frames, 0 erreur console. La capture `go3-browser-controls-remapped.png` montre la ligne `BARRE À GAUCHE - CLAVIER: A | MANETTE: D-PAD G`.

### Mesures de rendu CPU (mêmes conditions machine)

`cargo run --locked --release --example measure` :

| Mesure | Avant P4 (`measure-original-assets.log`) | Après GO3 (`go3-measure.log`) |
|---|---|---|
| Tick CPU (100 000 ticks) | 0,028 µs | 0,026 µs |
| Premier dessin 960×540 | 42,733 ms | 106,178 ms (rastérisation initiale des polices, une seule fois) |
| Dessin 1000 frames 960×540 | 0,617 ms | 0,976 ms |
| Premier dessin 1280×720 | 1,772 ms | 2,039 ms |
| Dessin 1000 frames 1280×720 | 1,166 ms | 1,235 ms |

Le coût en régime établi reste sous 1 ms par frame à 960×540. Le premier dessin plus long correspond au décodage de la police outline et au cache de glyphes. Ce sont des mesures CPU du framebuffer, pas une promesse de FPS GPU.

## Sons effectivement intégrés

- `assets/audio/sea_ambience.wav` : boucle mer embarquée par `include_bytes!`, PCM mono 16 bits 44,1 kHz, 17 s.
- `assets/audio/port_ambience.wav` : boucle port/quai, même format.
- `pirates.sfx.ui.confirm` : effet court de confirmation de menu (bus Ui).
- Effets courts inchangés : `pirates.sfx.trade`, `pirates.sfx.discovery`, `pirates.sfx.arrival`, `pirates.sfx.voyage`.
- **Écoutes humaines : aucune.** Les tests prouvent les appels backend, l'enregistrement unique, les transitions et les volumes appliqués ; ils ne prouvent pas la qualité perçue du mix. La sonde WebAudio décrite dans `docs/p4-immersion.md` reste la preuve technique du démarrage après interaction Web ; aucun test d'écoute réelle n'a été simulé.

## Manques GPE constatés et delta minimal proposé

1. **`PauseSettingsMenu` fermé sur 3 pages** (`Pause`, `Settings`, `Audio`) et propriétaire de sa `MenuStack` : impossible d'y ajouter une page `Commandes`/`Réassignation` sans dupliquer un second gestionnaire. Delta proposé : permettre l'injection de pages supplémentaires ou consacrer officiellement `MenuStack` comme composition unique (ce que le candidat fait), avec `PauseSettingsMenu` comme exemple de page Audio.
2. **Pas de fonction libre d'application audio** : `apply_audio` n'existe que sur `PauseSettingsMenu`, inutilisable quand l'écran Audio est composé via `MenuStack`. Delta proposé : `pub fn apply_audio_settings(audio: &mut dyn Audio, settings: &AudioSettings) -> Result<(), AudioError>` dans `ui::menu` (ou `audio`), réutilisée par `PauseSettingsMenu` et les jeux.
3. **Énumération des entrées et libellés de binding absents** : `Input` n'expose pas publiquement les touches/boutons pressés et `Key`/`GamepadButton` n'ont pas de `ALL`, libellé ou parseur public. Le jeux possède donc `KEYS`, `PAD_BUTTONS`, `key_label`, `pad_label` et la détection de capture. Delta proposé : exposer les tables et `ControlBinding::label()`/parse stable, ou un helper `pressed_binding(&Input)`.
4. **Pas de codec de persistance** pour `AudioSettings` / `ControlConfiguration` : `LocalStorage` fonctionne, mais chaque jeu doit inventer son format. Delta proposé : helpers optionnels d'encodage/décodage validé, ou documenter un format commun (le candidat utilise deux clés texte `pirates.audio.v1` et `pirates.controls.v1`).
5. **Catalogue de polices GPE incomplet** : `ui::fonts::BuiltinOutlineFont` n'expose que Figtree/Exo 2/Unbounded alors que les TTF OFL Cinzel, EB Garamond et Lato sont dans les assets GPE. Delta proposé : ajouter ces familles au catalogue public ou documenter la copie avec licence. `OutlineFont` n'a pas d'helpers publics `draw_centered`/`draw_right` ; le jeu les recompose avec `measure` + `draw`.
6. **Menu principal** : GPE n'a pas de composant de menu principal prêt à l'emploi ; `MenuStack` + widgets suffisent avec une composition jeu (fond illustré, cartouche, boutons). À inscrire dans le contrat des futurs jeux GPE comme patron recommandé plutôt que comme shell figé.

## Limites réelles

- Les associations matérielles manette n'ont pas été testées sur un contrôleur physique ; seules les entrées synthétiques clavier/manette et le rendu des menus sont couverts.
- Aucun playtest humain naïf n'a été conduit dans cette passe ; l'acceptation artistique reste soumise à Gotoo.
- La capture X11 native de WSLg renvoie du noir ; la fenêtre native et le processus ont été vérifiés par `xwininfo`/processus, et le rendu par captures CPU et navigateur WebGPU.
- Pas de changement de GPE Core, du pin, de l'économie, de la navigation ou des collisions ; P2.0 et le laboratoire restent gelés. Aucun merge.
