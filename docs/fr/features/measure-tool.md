# Outil mesure

L'outil mesure mesure une distance sans rien sélectionner ni modifier. Ouvrez-le avec le bouton **Mesure** de la barre d'outils ou **Outils > Disposer > Outil mesure** (action `tool_measure`).

- **Vues 2D** : glissez d'un point à un autre. Les points suivent la grille ; maintenez `Alt` pour mesurer sans magnétisme.
- **Vue 3D** : glissez d'une surface à une autre. Les points sont les surfaces sous la souris.
- Les vues montrent la ligne avec sa longueur en unités et en mètres (1 unité = 2,54 cm), et l'écart sur X, Y et Z.
- Le panneau de l'outil et la barre d'état reprennent la mesure et donnent les deux points. **Effacer** ou `Échap` la retire ; un nouveau glissement la remplace.

La mesure reste visible dans toutes les vues pendant que vous vous déplacez, jusqu'à ce que vous l'effaciez ou quittiez l'outil.

## MCP et scripts

`get_tool_options` sur l'outil mesure donne `length`, `delta`, `start` et `end`. `set_tool_options` règle `start` et `end` (`"x y z"`) ou `clear`.

## Tourner autour d'un point

Pour faire tourner des objets autour d'un point de votre choix, utilisez le pivot déplaçable : le bouton **Pivot** de l'outil de sélection, ou **Outils > Disposer > Pivot déplaçable**. Glissez sa croix dans une vue 2D ; les rotations, mises à l'échelle, la fenêtre Transformer et le collage spécial tournent autour de lui.
