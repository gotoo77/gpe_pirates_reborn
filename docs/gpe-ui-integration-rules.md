# Règle d'intégration UI pour les jeux GPE

Statut : règle d'intégration proposée issue du pilote Pirates Reborn (GO PIRATES-DEV-AUTONOME-05). Elle ne modifie ni GPE Core ni ses règles globales ; aucun changement de pin n'est demandé.

## Règle

**Toute interface visible d'un jeu GPE doit être réellement actionnable au clavier/manette ET au pointeur/tactile selon la plateforme, en utilisant les briques communes.**

Une action visible mais seulement peinte (bouton décoratif, indication « appuyez sur X » sans cible cliquable, cible trop petite, action qui ne fonctionne qu'à la souris, ou clic ignoré sur mobile) ne satisfait pas la règle. Inversement, ajouter des interactions tactiles ne doit pas casser les mappings clavier/manette persistants ni dupliquer la logique métier.

## Mise en œuvre de référence (Pirates Reborn)

1. **Entrées** : lire `gotoo_pixel_engine::Input` (`mouse_position`, `mouse_button(MouseButton::Left)`, `touches()`, `window_focused()`, `window_reset_generation()`). Ne jamais réinterpréter les coordonnées hôte/CSS : GPE les transforme déjà en coordonnées framebuffer via `Viewport` (lettrage, resize, plein écran, DPR côté plateforme). Convertir ensuite une seule fois framebuffer → espace logique de l'interface.
2. **Ciblage et gestes** : utiliser `gotoo_pixel_engine::ui::resolved::update` avec des `ResolvedTarget` dont le `Rect` est **le même** que celui dessiné. Laisser le noyau gérer capture à l'appui, activation au relâchement dans la cible, annulation, désactivation, survol et identité stable (`UiId`). Ne pas réimplémenter un second système d'états par écran.
3. **Menus et options** : `MenuStack` + `UiBuilder` + `UiInput { nav, pointer, touches }` ; les sliders et les boutons GPE acceptent alors souris/tactile sans changer la logique des pages. Ajouter des cibles `enabled: false` plutôt que supprimer silencieusement un bouton.
4. **Actions sémantiques** : clavier, manette, souris et tactile alimentent les mêmes `Controls`/actions (`market`, `tavern`, `pause`, etc.) et passent par les mêmes validations, confirmations et mutations. Pour un bouton virtuel, préférer des impulsions/commandes sémantiques aux événements bruts par frame.
5. **Tactile** : quand la plateforme expose de vrais événements tactiles, utiliser `ui::TouchControls` (ou `VirtualPad`/`ui::resolved`) plutôt qu'un second layout HTML. Prévoir un mode explicite si le tactile doit être visible au pointeur (souris seule) et un affichage conditionnel au toucher pour ne pas encombrer clavier/manette.
6. **États à couvrir** : survol, pression, focus clavier/manette, sélection, désactivation ; tap sans survol ; appui/relâchement hors cible ; annulation tactile ; perte de focus (`ResolvedState::synchronize_input`/`suspend`) ; changement de vue (réinitialiser les sources virtuelles pour ne laisser aucune action maintenue) ; blocage sous modale (les cibles du monde ne sont pas dans la surface active).
7. **Cibles** : environ 44 px CSS minimum sur écran tactile, ou justification d'adaptation (ex. HUD compact complété par des contrôles tactiles plus grands) ; aucun texte important tronqué ; boutons de retour visibles sur carte, journal, taverne, marché, options.
8. **Web** : un seul HTML de packaging (`web/index.html`) ; canvas 16:9 ; en portrait, indication de rotation lisible plutôt qu'une promesse de jeu jouable ; tester en vrai navigateur (événements DOM réels, DPR ≠ 1, resize) sans appeler les actions métier depuis JavaScript.
9. **Preuves** : tests unitaires sur la conversion de coordonnées et les cibles (720p/1080p/1440p, lettrage, resize) ; tests d'intégration sur les contrats d'action (double activation, annulation, modale, transaction unique, remise unique) ; playtest navigateur réel avec souris, tactile et clavier de non-régression ; captures avant/après.

## Limites connues à signaler honnêtement

- `Input` n'expose pas de constructeur public pour injecter souris/touches dans un test externe : séparer les tests sémantiques (`Controls`) des tests navigateur réels.
- Un événement tactile émulé (Playwright/CDP) n'est pas un test sur téléphone physique ; une manette simulée n'est pas une manette matérielle ; le GPU logiciel n'est pas une mesure de FPS réelle.
- Ne pas modifier GPE Core pour contourner une limite d'interface : documenter le manque et utiliser les primitives disponibles dans le jeu, ou demander un chantier moteur dédié.
