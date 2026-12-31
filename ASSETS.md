# Assets - Pirates Reborn

## Provenance de cette livraison

Les trois assets ci-dessous proviennent du pack original fourni par le propriétaire : `/mnt/i/PIRATES-DEV-AUTONOME-02.zip`. Le pack a été extrait dans un répertoire temporaire isolé puis copié **à l'identique** (octet pour octet) dans le dépôt sur la branche `exp/pirates-dev-autonome-02`. Aucun asset protégé n'a été repris.

Le `ASSETS.md` original contenu dans le pack indique :
> Créations originales pour ce projet, produites par ChatGPT le 30 décembre 2026.
> - `sea_ambience.wav` et `port_ambience.wav` : Sound, ambiances originales sans musique demandée. Post-traitement : conversion mono PCM16 44100 Hz, raccord par fondu de 1 seconde, normalisation. Durée finale : 17 secondes. Décodage, niveau et raccord numérique contrôlés, écoute subjective non disponible ici.
> - `port-brise.png` : ImageGen, illustration originale de comptoir fictif, sans texte ou éléments d'interface.
> Ces éléments ne proviennent pas d'un jeu existant. Leur intégration et leur acceptation artistique restent à réaliser.

Lors d'une première phase de la session, le pack n'étant pas encore disponible, des assets temporaires avaient été générés par `scripts/generate_assets.py`. Ils ont été **entièrement remplacés** par les fichiers originaux ci-dessous ; le script reste dans le dépôt comme référence de la phase temporaire mais n'est plus la source des assets embarqués.

### `assets/audio/sea_ambience.wav`

- Origine : pack `/mnt/i/PIRATES-DEV-AUTONOME-02.zip`, audio original « Sound », sans musique.
- Format : PCM mono signé 16 bits, 44 100 Hz, 17,0 s (749 700 échantillons), boucle par fondu croisé de 1 s.
- Taille : 1 499 444 octets.
- SHA-256 : `7e8b0b270a54aa9ce87776b7e1a669c549607d4c236b8f7c703ed3986ed6c8ac`.
- Usage : boucle d'ambiance en mer (`AudioBus::Music`, `SoundId("pirates.ambience.sea")`), volume initial discret, embarquée par `include_bytes!` dans `src/sound.rs`.

### `assets/audio/port_ambience.wav`

- Origine : pack `/mnt/i/PIRATES-DEV-AUTONOME-02.zip`, audio original « Sound », sans musique.
- Format : PCM mono signé 16 bits, 44 100 Hz, 17,0 s (749 700 échantillons), boucle par fondu croisé de 1 s.
- Taille : 1 499 444 octets.
- SHA-256 : `0acc5dc057aef0a848e63a2cfff7e0c2ac403d023118bf91a278ea6086a2ee82`.
- Usage : boucle d'ambiance à quai / port (`AudioBus::Music`, `SoundId("pirates.ambience.port")`), embarquée par `include_bytes!` dans `src/sound.rs`.

### `assets/art/port-brise.png`

- Origine : pack `/mnt/i/PIRATES-DEV-AUTONOME-02.zip`, illustration originale « ImageGen » de comptoir fictif, sans texte ni interface.
- Format : PNG RGB 1672 × 941.
- Taille : 2 884 754 octets.
- SHA-256 : `a1d2e8eb1eccc1c9992d3fb1c98bd87e1509c724d81453ec76cd4f7795743598`.
- Usage : carte réelle « PORT-BRISE - ACCUEIL A QUAI » affichée à quai à Port-Brise dans la vue mer, non bloquante, retirée dès que le navire repart. Le fichier original 1672 × 941 est embarqué intact ; `src/draw.rs` le réduit à la volée une seule fois vers la vignette 192 × 108 via `Framebuffer::draw_image_fit` (`ImageFit::Contain`, `ImageFilter::Linear`, même proportion 16:9), puis la vignette est dessinée à chaque frame.

## Effets sonores

Aucun fichier supplémentaire : `src/sound.rs` synthétise quatre effets brefs à l'exécution avec `gotoo_pixel_engine::pcm16_mono_wav` (44 100 Hz, mono 16 bits), sans dépendance :

- `pirates.sfx.trade` : double note claire, à chaque transaction de marché confirmée ;
- `pirates.sfx.discovery` : arpège montant, à la découverte d'un site maritime ;
- `pirates.sfx.arrival` : timbre grave, à l'entrée dans un port ;
- `pirates.sfx.voyage` : courte fanfare, à l'accomplissement du Premier Voyage.

## Ressources historiques

Les assets déjà présents avant la livraison P4 (`assets/ui-spike/*`, captures `docs/screenshots/p1-*`, `p11-*`, `p2x2-*`, `p3-*`) sont conservés sans modification. Aucun asset propriétaire n'est repris.

## Polices OFL (GO PIRATES-GPE-BASELINE-01)

Les trois polices sont copiées depuis le catalogue GPE P4 verrouillé (`gotoo-pixel-engine` au pin `9ea92c068795f4e924b4cb9dd50cbb9ff13d3ef5`, dossier `assets/fonts/p4/`, révision Google Fonts `5e35378e6bda803962ee6fd257e444a7d459660d`). Licence : SIL Open Font License 1.1, texte officiel conservé à côté de chaque police. Aucune police système ni ressource réseau n'est utilisée.

| Fichier | Famille / usage | Taille | SHA-256 |
|---|---|---:|---|
| `assets/fonts/cinzel/font.ttf` | Cinzel — titres, noms de notions, ports | 125 468 o | `f4d83d34d1f6c741193e4acf4b3dff9531e5a67b6aa65228d00a7db72a4e0f34` |
| `assets/fonts/ebgaramond/font.ttf` | EB Garamond — récits, journal, textes du monde | 851 176 o | `ef9512f92f6d579e5dc75af59a5a4b1b8b47d2eda89e00b954d44520e5369027` |
| `assets/fonts/lato/font.ttf` | Lato — données, HUD, marché, contrôles | 656 568 o | `d636e4683231f931eda222d588e944d082bfd3bdba02f928bee461c0f185b251` |

Chargement : `OutlineFont::from_bytes` de GPE via la feature `outline-fonts`, dans `src/typography.rs`, pour le rendu maison, et dans `src/menu.rs` pour les widgets GPE `MenuStack` / `UiStateStore`.

## Pack artistique HD (GO PIRATES-DEV-AUTONOME-03)

Source : `/mnt/i/PIRATES-DEV-AUTONOME-03.zip`, extrait dans un répertoire temporaire isolé puis copié **octet pour octet** dans `assets/art/`. Les fichiers originaux `ASSET-PACK.md` et `manifest.json` du pack sont conservés dans `assets/art/`. Tous ces PNG sont des créations originales pour Pirates Reborn (31/12/2026, selon le manifeste du pack) ; aucun asset d'un jeu existant n'est repris.

| Fichier | Dimensions / mode | Taille | SHA-256 |
|---|---|---:|---|
| `assets/art/port-phare.png` | 1672 × 941 RGB | 3 340 249 o | `7908c3bb8acf15b4e7749ef876f6c8509160451b1fa1e86622f15c6cd1a371e0` |
| `assets/art/port-anse.png` | 1672 × 941 RGB | 3 328 521 o | `551c6217920d81ef6bd33e146fe3f61f6ce88af4d1704f747b8ef17a6932149e` |
| `assets/art/ships-atlas.png` | 1254 × 1254 RGBA | 987 795 o | `b6cdd3f5c0c1509cb461667c2474749bc2eb43c8cc94de13091612a1db361218` |
| `assets/art/goods-atlas.png` | 1254 × 1254 RGBA | 1 820 618 o | `9ad41e944f150e645f9cb2a9e4dff5d5e00d916d74a58550ec3dc4486c0a54e5` |
| `assets/art/world-atlas.png` | 1536 × 1024 RGBA | 3 107 177 o | `0ccfa04056d3dac91384968a03e96792d035eca17d982ddbaf661029eba1bd1b` |

Le fichier `assets/art/port-brise.png` (1672 × 941 RGB, SHA-256 `a1d2e8eb1eccc1c9992d3fb1c98bd87e1509c724d81453ec76cd4f7795743598`) avait été fourni par le pack précédent et reste intact ; il sert aussi de fond au menu principal.

### Cellules utilisées

- **Navires** (`ships-atlas.png`) : Sloop voiles hautes `(210, 8, 500, 550)` et Sloop voiles basses `(770, 8, 1030, 550)`. Chaque cellule est découpée avec ses bornes, pivot au centre de la coque `(50 %, 70 %)`, tournée en 16 caps et réduite à la taille physique de rendu. Le Brig reste en réserve, conformément au pack.
- **Marchandises** (`goods-atlas.png`) : Sucre `(0, 115, 395, 605)`, Bois `(395, 155, 854, 605)`, Outils `(854, 115, 1254, 630)` affichés en `ImageFit::Contain` dans les cartes du marché. Or, Tonneau et Carte restent disponibles dans l'atlas.
- **Décors** (`world-atlas.png`) : palmiers, forêt tropicale, rochers, maisons, quai/entrepôt et phare. Les cellules utilisées sont isolées et validées sur l'alpha avant placement sur terre ; le phare est placé à Port-Phare et le village sur chaque île. La géométrie de collision `land_contains` n'est pas modifiée.

Les atlas sources ne sont jamais affichés entiers comme sprites. La transparence, les bornes et la distinction des cellules sont vérifiées par `draw::tests::atlas_cells_are_bounded_transparent_and_distinct`, `render::atlas_ship_sprites_are_rotated_distinct_transparent_and_sails_change` et les tests de rendu HD.

## Pack artistique P04 — L'Archipel vivant (GO PIRATES-DEV-AUTONOME-04)

Source : `/mnt/i/PIRATES-DEV-AUTONOME-04.zip`, extrait dans `/tmp/opencode/pirates-go4` puis copié **octet pour octet** dans `assets/art/`. Les documents originaux du pack sont conservés à côté des images : `assets/art/ASSET-PACK-P04.md` (SHA-256 `695c2f16a349fbab5b39589c51dd087b64b472f6e9e268ad9187c18fcdd5f472`) et `assets/art/manifest-p04.json` (SHA-256 `e976fa6a208d05b23061a659e864a11b5f930a7d877bef186620470dfa423356`). Ces deux PNG sont des créations originales pour Pirates Reborn ; aucun asset d'un jeu existant n'est repris. Les assets P03 (navires, marchandises, décors, ports) restent intacts et réutilisés.

| Fichier | Dimensions / mode | Taille | SHA-256 |
|---|---|---:|---|
| `assets/art/tavern.png` | 1672 × 941 RGB | 2 616 571 o | `f9bbffe7f9c4539d25bb040bc20c3487f0272d825e2c1a964ff9a4a88360c4d7` |
| `assets/art/portraits-atlas.png` | 1536 × 1024 RGBA | 2 848 260 o | `f6aa03a01aa2d9b9132ce2bde5a54da75712bfc303eeb996682481061e7228ed` |

### Utilisation

- **`tavern.png`** : illustration pleine écran du décor de taverne à quai, affichée en `ImageFit::Cover` (plein cadre, proportions d'origine conservées, aucun étirement) dans l'écran de taverne (`src/draw.rs::tavern`). Le fichier original est embarqué intact par `include_bytes!`, décodé une seule fois dans un cache `OnceLock`, puis mis à l'échelle une seule fois par taille d'écran dans un cache ; l'interface de dialogue et les portraits sont dessinés par-dessus.
- **`portraits-atlas.png`** : planche de six bustes en 3 colonnes × 2 lignes de cellules carrées 512 × 512. Chaque personnage utilise une seule cellule, découpée séparément via `tavern::portrait_cell` (jamais la planche entière) et affichée en `ImageFit::Contain` dans un cadre carré réservé ; le décodage de l'atlas et la mise à l'échelle de chaque cellule sont mis en cache (`OnceLock` / `Mutex`). Correspondance retenue : ligne haute Aurélia (cellule 0, marchande de sucre à Port-Brise), Mathurin (cellule 1, charpentier à Port-Phare), Inès (cellule 2, maître de forge à Port-Anse) ; ligne basse Basile (cellule 3, aubergiste), Mara (cellule 4, capitaine marchande), Elias (cellule 5, marin cartographe). Les fonctions de marchand local sont adaptées par port par `tavern::speaker` ; toutes les cellules restent transparentes sur leurs marges et sont vérifiées par `tavern::tests::speakers_use_the_six_portrait_cells_in_a_three_by_two_grid`.


## P05 — Une mer à toucher (aucun nouvel asset)

GO PIRATES-DEV-AUTONOME-05 n'a introduit aucun fichier graphique ni audio supplémentaire. Les améliorations visuelles (`build_island_art`, `ocean`, `port_welcome`, `build_chart_art`) réutilisent exclusivement les atlas et illustrations P03/P04 déjà tracés ci-dessus. Les ressources qui pourraient être utiles à une passe ultérieure sont décrites dans `ASSET-NEEDS.md`, sans être requises pour la livraison.
