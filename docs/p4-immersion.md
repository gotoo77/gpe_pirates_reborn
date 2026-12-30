# P4 - Immersion et direction artistique (GO PIRATES-DEV-AUTONOME-02)

Branche : `exp/pirates-dev-autonome-02`
Worktree : `/home/gduval/dev/pirates-dev-autonome-02`
Base : P3 `1b80b2cd4bd77220bae8b35f1fdc60fcef337936` (`exp/pirates-dev-autonome-01`).
Pin GPE conservé : `9ea92c068795f4e924b4cb9dd50cbb9ff13d3ef5`.

## Note sur le pack de mission

Le pack `/mnt/i/PIRATES-DEV-AUTONOME-02.zip` a été fourni après la première phase de la session. Les trois assets temporaires (`sea_ambience.wav`, `port_ambience.wav`, `port-brise.png`) ont été remplacés octet pour octet par les fichiers originaux du pack. Provenance, formats et SHA-256 exacts dans [`ASSETS.md`](../ASSETS.md). L'illustration originale 1672 × 941 est embarquée intacte et réduite à la vignette 192 × 108 par `Framebuffer::draw_image_fit` (`ImageFit::Contain`, `ImageFilter::Linear`).

## 1. Son jouable

- Deux boucles embarquées : mer (`pirates.ambience.sea`) et port (`pirates.ambience.port`), PCM mono 16 bits 44,1 kHz, 17 s, boucle par fondu.
- `src/sound.rs` : `SoundDirector` enregistre les six sons une seule fois, applique les volumes par bus, démarre/arrête la boucle uniquement sur changement d'ambiance réel, ne relance jamais une boucle chaque frame.
- Transitions :
  - port / marché / briefing / journal / carte au port → ambiance port ;
  - en mer (y compris journal/carte en mer) → ambiance mer ;
  - pause → boucle arrêtée, reprise → réallumage ;
  - reset → retour à Port-Brise, arrêt de la boucle en cours puis ambiance port ;
  - retour marché/carte/journal sans changement de lieu → aucun doublon, aucun nouvel enregistrement.
- Effets brefs synthétisés à l'exécution avec `pcm16_mono_wav` : confirmation de marché, découverte en mer, arrivée au port, Premier Voyage accompli. Aucune musique continue.
- Commande claire : `S` (ou clic stick droit) cycle `SON : DISCRET` (défaut) → `SON : COUPE` → `SON : NORMAL` → `SON : DISCRET`. L'état est affiché dans le briefing, le HUD et la pause.
- Tolérance aux pannes : toutes les erreurs audio sont ignorées ; si l'enregistrement échoue (périphérique absent), le jeu continue silencieusement et ne ressaye pas en boucle.
- Démarrage Web : GPE active son contexte audio à la première interaction ; le briefing accepte `Entrée`/clic pour prendre la barre sans bloquer le jeu si l'audio reste muet.

### Preuves audio

- `tests/audio_direction.rs` (5 tests) utilise un backend d'observation `RecordingAudio` implémentant `gotoo_pixel_engine::Audio` : vérifie l'enregistrement unique (6 sons), le démarrage unique de la boucle port et mer, l'absence de doublon après marché/carte/journal, l'arrêt en pause et le redémarrage, le reset, le cycle de volume (volumes de bus 0,28/0,45 en discret, 0,50/0,65 en normal, 0 en coupé), les quatre effets sur événements réels, et l'absence de blocage quand `register_wav` échoue.
- `src/sound.rs` teste aussi la validité RIFF/WAVE et la taille exacte des deux ambiances embarquées (17 s à 44 100 Hz mono 16 bits).
- **Écoute humaine : aucune vérification d'écoute subjective n'a été effectuée.** Les tests prouvent les appels au backend et l'absence d'erreur, pas la qualité sonore perçue. Le lancement natif release (window `"Pirates Reborn - Premier voyage | 11.0 ms | 96 FPS"`, fenêtre `1440x810`, aucun message d'erreur audio dans le log) et le navigateur headless (0 erreur console) confirment le démarrage.

## 2. Navigation vivante

- Côtes : bandes d'écume et de hauts-fonds irrégulières par bruit déterministe (4 couleurs d'eau existantes uniquement, géométrie de `land_contains` et collisions inchangées).
- Terres : plus de variations de végétation, clairières, dégradés de sable ; ajout de détails thématiques validés sur terre : cannes à sucre à Port-Brise, piles de bois à Port-Phare, marque de forge à Port-Anse.
- Mer : vagues et éclats animés en plus des traînées existantes, sans hasard dynamique.
- Navire : ombre portée sur l'eau et éclaboussure de proue quand les voiles sont hissées ; silhouette et collision inchangées.
- Villages/ports : fumée lente au-dessus des toits, quais et feux de port existants conservés, libellés de port avec leur titre (COMPTOIR SUCRIER, HAVRE DES CHARPENTIERS, ATELIER DES OUTILS).

## 3. Port et interface

- `assets/art/port-brise.png` est intégré comme carte réelle « PORT-BRISE - ACCUEIL A QUAI » visible à quai à Port-Brise, sans transition bloquante ; la carte disparaît dès que le navire quitte le port.
- Marché : devise du port ajoutée dans l'en-tête à côté de l'identité, en plus du titre ; toutes les données, devis exacts, cale et contrôles sont conservés.
- Journal : même navigation, mais chaque notion porte désormais un emblème dessiné (navire, barrique, pièce, phare, pavillon, lettre scellée, rose des vents) pour renforcer sa lisibilité.
- Bandeau redondant supprimé : quand le Premier Voyage est accompli, le panneau permanent « PREMIER VOYAGE ACCOMPLI » reste seul, l'annonce temporaire n'est plus dessinée en double (le `Notice` reste présent pour le son et les tests).
- Chevauchements corrigés : la carte Port-Brise est placée dans l'eau libre au centre, sans recouvrir le libellé de Grande Dorsale, le navire, le point d'intérêt du tonneau ou les marqueurs de ports ; la pause a été agrandie pour accueillir la ligne de son sans écraser la devise.

## Comparaison avant/après (mêmes états)

Avant = P3 `1b80b2c` (captures historiques conservées) ; après = ce candidat.

| État | Avant (P3) | Après (P4) |
|---|---|---|
| Port-Brise / accueil à quai | `docs/screenshots/p11-start-960.png` | `docs/screenshots/p4-port-brise.png` |
| Navigation en mer | `docs/screenshots/p11-sailing-960.png` | `docs/screenshots/p4-sailing.png` |
| Marché Port-Brise | `docs/screenshots/p2x2-market-cargo.png` | `docs/screenshots/p4-market-brise.png` |
| Marché Port-Phare / vente | `docs/screenshots/p3-market-phare-sell.png` | `docs/screenshots/p4-market-phare-sell.png` |
| Premier Voyage accompli | `docs/screenshots/p3-voyage-complete.png` | `docs/screenshots/p4-voyage-complete.png` |
| Journal de bord | `docs/screenshots/p3-journal-complete.png` | `docs/screenshots/p4-journal.png` |
| Carte / pause | `docs/screenshots/p3-pause.png` | `docs/screenshots/p4-pause.png` |
| Rendu navigateur WebGPU | `docs/screenshots/p3-browser-intro.png` | `docs/screenshots/p4-browser-intro.png` |

Captures navigateur réelles : `p4-browser-intro.png`, `p4-browser-port.png`, `p4-browser-market.png`, `p4-browser-journal.png`, `p4-browser-pause.png`.

## Mesures de rendu (CPU, mêmes conditions machine)

`cargo run --locked --release --example measure` dans chaque worktree :

| Mesure | Avant P3 | Après P4 |
|---|---|---|
| Tick CPU (100 000 ticks) | 0,029 µs | 0,026 µs |
| Premier dessin 960×540 (art paresseux inclus) | 11,511 ms | 11,128 ms |
| Dessin 1000 frames 960×540 | 0,675 ms | 0,683 ms |
| Dessin 1000 frames 1280×720 | 1,277 ms | 1,311 ms |

Le surcoût CPU du rendu dessiné reste très faible (environ 1 % à 960×540, 2,7 % à 1280×720). Ces mesures sont des coûts CPU du framebuffer, pas une mesure GPU ni une promesse de FPS.

Après remplacement par l'illustration originale 1672 × 941 (décodée et réduite une seule fois au premier dessin, puis vignette mise en cache) : premier dessin 960×540 **42,733 ms** (coût ponctuel du décodage PNG de 2,88 Mo et du redimensionnement), dessin 1000 frames 960×540 **0,617 ms**, 1000 frames 1280×720 **1,166 ms**. Le rendu en régime établi n'est donc pas dégradé.

## Validation navigateur

- `scripts/package_web.py` : PASS.
- `scripts/verify_browser.cjs` avec Playwright/Chromium headless + WebGPU SwiftShader : EXIT=0, 909 frames, 0 erreur console, états natifs/WASM navigation et économie identiques, captures dans `target/browser-check/`.
- Playtest interactif externe (intro, marché, achat, voile, journal, carte, pause) : EXIT=0, 220 frames, 0 erreur console.
- Sonde WebAudio dédiée (`scripts/verify_audio_web.cjs`, Playwright) : avant interaction, 1 source audio démarrée, contexte `suspended`, 0 reprise ; après clic canvas, contexte `running`, 1 reprise, toujours **1 seule** source démarrée (aucun doublon) ; après `Entrée`, toujours 1 source, 0 erreur console. Le démarrage de la boucle utilise donc bien l'activation GPE à la première interaction sans relancer de boucle.
- Les captures navigateur `p4-browser-*` proviennent de ce cycle réel avec le candidat final.

## Limites

- Les ambiances et l'illustration sont les fichiers originaux du pack ChatGPT fourni ; l'acceptation artistique et l'écoute subjective restent à faire par Gotoo.
- Aucune écoute humaine n'a eu lieu : les preuves audio sont des appels observés sur backend, pas une validation subjective du mix ou du caractère immersif.
- Pas de tests matériels manette ni de playtest humain ; pas de nouvelle sauvegarde, pas de souris dans cette passe.
- L'acceptation artistique finale reste à Gotoo ; ce document ne la déclare pas acquise.
- Aucun changement de GPE Core, des règles économiques, de navigation ou de collision ; P2.0 et le laboratoire restent gelés.

## Commandes

```bash
cd /home/gduval/dev/pirates-dev-autonome-02 && cargo run --locked --release --bin pirates-reborn
cd /home/gduval/dev/pirates-dev-autonome-02 && bash scripts/check.sh
cd /home/gduval/dev/pirates-dev-autonome-02 && cargo run --locked --release --example capture
```
