# Assets - Pirates Reborn

## Provenance de cette livraison (GO PIRATES-DEV-AUTONOME-02)

Le pack annoncé `/mnt/i/PIRATES-DEV-AUTONOME-02.zip` **n'était pas présent** dans l'environnement d'exécution (vérifié le 2026-12-30 à 22:56 puis à 23:04 : seul `/mnt/i/PIRATES-DEV-AUTONOME-02.md` existe, aucune occurrence de `sea_ambience.wav`, `port_ambience.wav` ou `port-brise.png` sur `/mnt/i`, `/home/gduval` ou `/tmp`). Aucun asset protégé n'a été repris. Les trois assets nommés par le mandat ont donc été **créés originaux** dans cette session par `scripts/generate_assets.py` (Python standard + Pillow déjà présents ; aucun téléchargement, aucune génération d'image par IA, aucune dépendance ajoutée au jeu). Ils sont fournis sous leur nom attendu et avec le format attendu afin que le jeu et les tests soient complets ; cette provenance est explicite et ne prétend pas remplacer les fichiers de ChatGPT absents.

Le propriétaire peut remplacer ces trois fichiers par ceux du pack s'il les fournit : les noms, formats et chemins sont identiques et `src/sound.rs` / `src/draw.rs` les embarquent par `include_bytes!`.

### `assets/audio/sea_ambience.wav`

- Origine : généré par `scripts/generate_assets.py` (bruit filtré déterministe, houle lente, écume, vent doux).
- Format : PCM mono signé 16 bits, 44 100 Hz, 17,0 s (749 700 échantillons), boucle par fondu croisé de 1 s.
- Taille : 1 499 444 octets.
- SHA-256 : `6b781395d1526df3743cacf35122026d7d9f591dc8f32c21aa89f545b26c1f7c`.
- Usage : boucle d'ambiance en mer (`AudioBus::Music`, `SoundId("pirates.ambience.sea")`), volume initial discret.

### `assets/audio/port_ambience.wav`

- Origine : généré par `scripts/generate_assets.py` (ressac calme, grincements de bois de quai, mouettes lointaines, timbre de bouée).
- Format : PCM mono signé 16 bits, 44 100 Hz, 17,0 s (749 700 échantillons), boucle par fondu croisé de 1 s.
- Taille : 1 499 444 octets.
- SHA-256 : `ba4c964893ca2243ac4a59db028737db86d272668f5034d98e7b522014363e87`.
- Usage : boucle d'ambiance à quai / port (`AudioBus::Music`, `SoundId("pirates.ambience.port")`).

### `assets/art/port-brise.png`

- Origine : dessin pixel-art original programmé par `scripts/generate_assets.py` (comptoir sucrier, toits bordeaux, quai, barriques, navire à deux mâts, palmiers, mer et ciel ; palette encre/mer/papier/bois/laiton, aucun texte ni UI).
- Format : PNG RGBA 192 × 108.
- Taille : 3 128 octets.
- SHA-256 : `69925c86ec4c6bc307634199195b3198990a5a286a5006afb6c8f8c2d4a86dee`.
- Usage : carte réelle « PORT-BRISE - ACCUEIL A QUAI » affichée à quai à Port-Brise dans la vue mer (non bloquante, disparaît dès que le navire repart).

## Effets sonores

Aucun fichier supplémentaire : `src/sound.rs` synthétise quatre effets brefs à l'exécution avec `gotoo_pixel_engine::pcm16_mono_wav` (44 100 Hz, mono 16 bits), sans dépendance :

- `pirates.sfx.trade` : double note claire, à chaque transaction de marché confirmée ;
- `pirates.sfx.discovery` : arpège montant, à la découverte d'un site maritime ;
- `pirates.sfx.arrival` : timbre grave, à l'entrée dans un port ;
- `pirates.sfx.voyage` : courte fanfare, à l'accomplissement du Premier Voyage.

## Ressources historiques

Les assets déjà présents avant cette livraison (`assets/ui-spike/*`, captures `docs/screenshots/p1-*`, `p11-*`, `p2x2-*`, `p3-*`) sont conservés sans modification. Aucun asset propriétaire n'est repris.
