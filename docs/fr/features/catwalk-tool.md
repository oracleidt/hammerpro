# Outil passerelle

L'outil passerelle construit des passerelles avec rambardes en brushes le long d'un chemin que vous tracez, comme les outils tuyau et route. Ouvrez-le avec le bouton **Passerelle** de la barre d'outils ou **Outils > Courbes et routes > Outil passerelle** (action `tool_catwalk`).

- Cliquez des points dans une vue 2D (ils suivent la grille, `Alt` sans magnétisme) ou sur des surfaces dans la vue 3D. Chaque point est un angle du chemin ; le sol suit la hauteur des points, un chemin peut donc monter.
- `Entrée` (ou un double clic, ou **Construire**) construit la passerelle, `Retour arrière` retire le dernier point, `Échap` efface le chemin.
- Les vues montrent le chemin et le fil de fer des brushes qui seront construits.

## Options

| Option | Par défaut | Effet |
|---|---|---|
| **Largeur** | 64 | Largeur du sol. |
| **Épaisseur du sol** | 4 | Épaisseur du sol sous le chemin. |
| **Hauteur des rambardes** | 40 | Hauteur de la main courante au-dessus du sol. |
| **Espacement des poteaux** | 64 | Distance maximale entre deux poteaux ; ils sont répartis régulièrement sur chaque partie droite. |
| **Taille des poteaux** et **Taille des rambardes** | 2 | Épaisseur des poteaux et des rambardes. |
| **Rambarde du milieu** | Oui | Ajoute une seconde rambarde à mi-hauteur. |
| **Rambardes** | Des deux côtés | Des deux côtés, Gauche, Droite ou Aucune. |

La passerelle utilise le matériau actuel et est créée comme un seul groupe de brushes du monde, sélectionné après la construction. Passez-la en `func_detail` (Outils > Opérations sur les brushes > Convertir en func_detail) pour la sortir du calcul de visibilité. Les angles se chevauchent pour éviter les trous ; les parties très raides ou verticales du chemin sont ignorées.

## MCP et scripts

`set_tool_options` sur l'outil passerelle prend `width`, `thickness`, `rail_height`, `post_spacing`, `post_size`, `rail_size`, `mid_rail` (on ou off), `sides` (both, left, right, none), `points` (`"x y z; x y z; ..."`), et les actions `build` et `clear`. `get_tool_options` les relit.
