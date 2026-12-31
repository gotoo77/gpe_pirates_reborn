# ASSET-NEEDS — besoins éventuels d'assets pour une passe ultérieure

Aucun nouvel asset n'est nécessaire pour la livraison P05 : les améliorations visuelles réutilisent les atlas originaux déjà présents dans `assets/art/` (`world-atlas.png`, `ships-atlas.png`, `goods-atlas.png`, `port-*.png`, `tavern.png`, `portraits-atlas.png`). Aucun asset externe non tracé n'a été ajouté et aucun faux asset procédural n'est présenté comme une illustration originale.

Si une passe artistique ultérieure veut aller plus loin, les ressources suivantes seraient utiles (aucune n'est bloquante) :

| Ressource | Dimensions / format | Orientation / couleurs / alpha | Emplacement prévu | Rôle |
|---|---|---|---|---|
| Planche de terrain d'île tileable (forêt tropicale, savane, rochers, plage) | 512 × 512 PNG RGBA ou tuiles 64 × 64 | vue du dessus, éclairage doux sud-est, verts tropicaux, alpha uniquement pour les bords | `assets/art/islands-atlas.png` à créer | Remplacer le bruit de couleur de sol par des textures illustrées cohérentes avec les décors P03 |
| Sprites de production : canne à sucre, pile de bois, forge | 128 × 128 PNG RGBA chacun | vue 3/4 ou dessus cohérente avec `world-atlas.png`, objet centré avec marge transparente de 12 px | `assets/art/production-atlas.png` à créer | Remplacer les petits dessins vectoriels `sugar_canes`, `timber_stack`, `forge_mark` par des illustrations originales |
| Écume et sillage | 256 × 64 PNG RGBA, ou 4 × 4 frames 64 × 64 | blanc/turquoise, alpha doux, animation de 4 frames | `assets/art/sea-foam.png` à créer | Écume côtière et sillage plus organiques tout en gardant un cache borné |
| Panneau de HUD et bouton (9-slice) | 64 × 64 PNG RGBA avec marges 16 px | bois/laiton ou parchemin, états normal/survol/appui | `assets/art/hud-ui.png` à créer | Uniformiser les boutons cliquables du HUD et des modales |

Rappel : toute ressource ajoutée devra être originale, tracée dans `ASSETS.md` (origine, dimensions, taille, SHA-256, cellules utilisées) et jamais affichée en atlas complet.
