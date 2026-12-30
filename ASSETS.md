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
