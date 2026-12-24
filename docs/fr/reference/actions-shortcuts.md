[Documentation](../README.md) > Référence > Actions et raccourcis clavier | [English](../../en/reference/actions-shortcuts.md) | [Русский](../../ru/reference/actions-shortcuts.md) | [简体中文](../../zh/reference/actions-shortcuts.md)

# Actions et raccourcis clavier

Chaque commande de Hammer Pro 1.1.5 est une *action* : une seule entrée partagée par les menus, la barre d'outils, les raccourcis clavier, la palette de commandes (`Ctrl+P`), les fichiers `--script` et le serveur MCP (`run_action`, `list_actions`). Cette page liste les 355 actions, menu par menu, dans l'ordre où les menus les affichent.

Colonnes :

- **Commande** : le libellé de l'interface en français (précédé de son sous-menu s'il en a un).
- **Id** : l'identifiant stable, utilisé par `[keybindings]` dans `settings.toml`, par les scripts et par l'outil MCP `run_action`.
- **Par défaut** : le raccourci du jeu de raccourcis **Hammer Pro** (celui par défaut).
- **Hammer** / **Hammer++** : le raccourci quand ce jeu est choisi dans **Paramètres > Clavier > Jeu de raccourcis**, seulement s'il diffère de celui de Hammer Pro ("(aucun)" : pas de raccourci dans ce jeu).

Avec le jeu Hammer Pro, deux touches de Hammer marchent aussi en raccourcis supplémentaires, car elles n'entrent en conflit avec rien : `Maj+Q` (**Effacer la sélection**) et `Maj+R` (**Afficher la grille**). Les raccourcis que vous modifiez vous-même passent toujours avant le jeu choisi. Voir [Raccourcis clavier](../features/keyboard-shortcuts.md) pour changer un raccourci, les conflits et la fenêtre de référence `F1`.

Les touches qui ne sont pas des actions (voler dans la vue 3D avec `Z Q S D`, les gestes de la souris, les touches d'un outil actif, celles de la vue joueur) sont décrites sur les pages des outils : [Caméra et navigation](../features/camera-navigation.md), [Outil de sélection](../features/selection-tool.md), [Vue joueur](../features/player-view.md).

`Ctrl+B` (`snap_to_grid`) commence le biseau de l'arête sous le curseur seulement dans l'[outil biseau](../features/bevel-tool.md). Depuis les outils Sélection et Vertex, `Maj+J` (`tool_bevel`) ouvre l'outil biseau sur l'arête de brush sous le curseur dans la vue 3D, ou sur les arêtes choisies.


## Menu Fichier

| Commande | Id | Par défaut | Hammer | Hammer++ |
|---|---|---|---|---|
| Nouvelle map | `new_map` | `Ctrl+N` |  |  |
| Ouvrir une map... | `open_map` | `Ctrl+O` |  |  |
| Ouvrir la dernière map modifiée | `open_last_map` |  |  |  |
| Fermer | `close_map` | `Ctrl+F4` |  |  |
| Fermer les autres maps | `close_other_maps` |  |  |  |
| Enregistrer | `save_map` | `Ctrl+S` |  |  |
| Enregistrer sous... | `save_map_as` | `Ctrl+Maj+S` |  |  |
| Enregistrer comme nouvelle version... | `save_as_new_version` |  |  |  |
| Importer une map dans la map actuelle... | `import_map` |  |  |  |
| Exporter la sélection en VMF... | `export_selection` |  |  |  |
| Exporter une copie... | `export_copy` |  |  |  |
| Exporter à nouveau | `export_again` | `Alt+B` |  |  |
| Exporter en OBJ... | `export_obj` |  |  |  |
| Importer les props depuis le jeu | `import_from_game` |  |  |  |
| Ouvrir une archive... | `open_archive` |  |  |  |
| Décompilateur de BSP... | `open_bsp` |  |  |  |
| BSP Sniffer... | `bsp_sniffer` |  |  |  |
| Importer un modèle (FBX, OBJ, glTF)... | `import_model` |  |  |  |
| Importer des modèles (lot)... | `import_models_batch` |  |  |  |
| Compiler et lancer... | `run_map` | `Ctrl+F9` | `F9` | `F9` |
| Compiler maintenant | `compile_now` | `F9` | `Ctrl+F9` | `Ctrl+F9` |
| Annuler la compilation | `cancel_compile` |  |  |  |
| Compilation par lots... | `batch_compile` |  |  |  |
| Lancer la map dans le jeu | `launch_game` |  |  |  |
| Recharger la map dans le jeu | `reload_in_game` |  |  |  |
| Construire et enregistrer en contenu... | `build_content` |  |  |  |
| Publier sur le Workshop... | `publish_workshop` |  |  |  |
| Quitter | `exit` |  |  |  |
| Importer une carte de hauteur... | `import_heightmap` |  |  |  |
| Exporter une carte de hauteur... | `export_heightmap` |  |  |  |
| Importer des masques de blend... | `import_blend_masks` |  |  |  |
| Exporter les masques de blend... | `export_blend_masks` |  |  |  |

## Menu Édition

| Commande | Id | Par défaut | Hammer | Hammer++ |
|---|---|---|---|---|
| Annuler | `undo` | `Ctrl+Z` |  |  |
| Rétablir | `redo` | `Ctrl+Y` |  |  |
| Rechercher des entités... | `find_entities` | `Ctrl+Maj+F` |  |  |
| Rechercher et remplacer dans les entités... | `find_replace_text` | `Ctrl+Alt+R` | `Ctrl+Maj+R` | `Ctrl+Maj+R` |
| Couper | `cut` | `Ctrl+X` |  |  |
| Copier | `copy` | `Ctrl+C` |  |  |
| Coller | `paste` | `Ctrl+V` |  |  |
| Collage spécial... | `paste_special` | `Ctrl+Maj+V` |  |  |
| Supprimer | `delete` | `Suppr` |  |  |
| Dupliquer | `duplicate` | `Ctrl+D` |  |  |
| Duplication en série... | `array_duplicate` | `Ctrl+Maj+D` |  |  |
| Copier les keyvalues | `copy_keyvalues` |  |  |  |
| Coller les keyvalues | `paste_keyvalues` |  |  |  |
| Tout sélectionner | `select_all` | `Ctrl+A` | `Ctrl+Maj+A` | `Ctrl+Maj+A` |
| Effacer la sélection | `select_none` | `Ctrl+Maj+A` | `Maj+Q` | `Maj+Q` |
| Inverser la sélection | `invert_selection` | `Ctrl+I` | `Ctrl+Maj+I` | `Ctrl+Maj+I` |
| Sélection de faces précédente | `face_selection_back` | `Alt+Z` |  |  |
| Sélection de faces suivante | `face_selection_forward` | `Alt+Y` |  |  |
| Mode de sélection > Groupes | `select_mode_groups` |  |  |  |
| Mode de sélection > Objets | `select_mode_objects` |  |  |  |
| Mode de sélection > Solides | `select_mode_solids` |  |  |  |
| Élément de sélection > Objets entiers | `select_element_object` | `Shift+4` |  |  |
| Élément de sélection > Sommets | `select_element_vertex` | `Shift+1` |  |  |
| Élément de sélection > Arêtes | `select_element_edge` | `Shift+2` |  |  |
| Élément de sélection > Faces | `select_element_face` | `Shift+3` |  |  |
| Mode de sélection > Ignorer les groupes | `toggle_ignore_groups` | `Ctrl+W` |  |  |
| Sélection d'arêtes > Sélectionner la boucle d'arêtes | `edge_select_loop` |  |  |  |
| Sélection d'arêtes > Sélectionner l'anneau d'arêtes | `edge_select_ring` |  |  |  |
| Sélection d'arêtes > Agrandir la sélection | `edge_grow` |  |  |  |
| Sélection d'arêtes > Réduire la sélection | `edge_shrink` |  |  |  |
| Sélection d'arêtes > Sélectionner le contour | `edge_select_boundary` |  |  |  |
| Propriétés | `properties` | `Alt+Entrée` |  |  |
| Modifier la couleur... | `edit_color` | `C` |  |  |
| Définir la couleur d'affichage... | `set_display_color` |  |  |  |
| Couleurs d'affichage aléatoires | `random_display_colors` |  |  |  |
| Couleurs d'affichage par défaut | `reset_display_colors` |  |  |  |
| Définir la distance maximale... | `set_max_distance` |  |  |  |
| Renommer et mettre à jour les références... | `rename_update_references` |  |  |  |

## Menu Map

| Commande | Id | Par défaut | Hammer | Hammer++ |
|---|---|---|---|---|
| Grille plus fine | `grid_smaller` | `[` |  |  |
| Grille plus large | `grid_larger` | `]` |  |  |
| Afficher la grille | `toggle_grid` | `Maj+G` | `Maj+R` | `Maj+R` |
| Magnétisme de grille | `toggle_snap` | `Maj+W` |  |  |
| Grille 3D sur les faces | `toggle_grid_3d` | `P` |  |  |
| Grilles > Grille globale | `grid_mode_global` |  |  |  |
| Grilles > Une grille par vue | `grid_mode_per_view` |  |  |  |
| Grilles > Grille personnalisée | `grid_mode_custom` |  |  |  |
| Grilles > Grille de la sélection | `grid_mode_selection` |  |  |  |
| Grilles > Grille depuis la sélection | `grid_from_selection` |  |  |  |
| Grilles > Grille depuis la face | `grid_from_face` |  |  |  |
| Grilles > Attacher la grille à la sélection | `attach_grid` |  |  |  |
| Grilles > Détacher la grille de la sélection | `detach_grid` |  |  |  |
| Grilles > Gestionnaire de grilles... | `grid_manager` |  |  |  |
| Grilles > Pivoter la grille de 45 degrés | `rotate_grid_45` |  |  |  |
| Grilles > Aligner la grille sur l'arête ou la face sélectionnée | `align_grid_to_selection` |  |  |  |
| Vérifier les problèmes | `check_problems` | `Alt+P` |  |  |
| Rapport des entités | `entity_report` |  |  |  |
| Aller à un id de brush ou d'entité... | `go_to_brush` | `Ctrl+Maj+G` |  |  |
| Soundscapes... | `edit_soundscapes` |  |  |  |
| Ressources de la map | `show_map_assets` |  |  |  |
| Vérifier les fuites | `check_leaks` |  |  |  |
| Fermer l'ouverture par un areaportal | `seal_areaportal` |  |  |  |
| Suggestions de func_detail... | `show_detail_suggestions` |  |  |  |
| Optimiser la map... | `show_optimize` |  |  |  |
| Analyser l'optimisation | `analyze_optimization` |  |  |  |
| Afficher les visleaves et les portails | `toggle_visleaves` |  |  |  |
| Comparer avec une autre map... | `compare_maps` |  |  |  |
| Insérer la galerie d'entités | `entity_gallery` |  |  |  |
| Charger le pointfile de fuite... | `load_pointfile` |  |  |  |
| Décharger le pointfile | `unload_pointfile` |  |  |  |
| Charger le fichier de portails... | `load_portal_file` |  |  |  |
| Décharger le fichier de portails | `unload_portal_file` |  |  |  |
| Portails et visibilité... | `show_portal_viewer` |  |  |  |
| Construire les portails (géométrie seule) | `build_portals` | `Ctrl+Maj+P` |  |  |
| Charger un nav mesh... | `load_nav_mesh` |  |  |  |
| Propriétés de la map... | `map_properties` |  |  |  |
| Informations sur la map | `map_info` |  |  |  |
| Éclairage > Reconstruire les cubemaps | `rebuild_cubemaps` |  |  |  |
| Éclairage > Écrire les cubemaps dans la map compilée | `write_cubemaps` |  |  |  |
| Éclairage > Précalculer l'éclairage | `bake_lighting` |  |  |  |
| Éclairage > Précalculer autour de la caméra | `bake_around_camera` |  |  |  |
| Éclairage > Arrêter le précalcul | `stop_bake` |  |  |  |
| Éclairage > Sélectionner les faces à petite échelle de lightmap | `select_tiny_lightmap_faces` |  |  |  |

## Menu Affichage

| Commande | Id | Par défaut | Hammer | Hammer++ |
|---|---|---|---|---|
| Vue de dessus | `view_top` | `F2` |  |  |
| Vue de côté | `view_side` | `F3` |  |  |
| Vue de face | `view_front` | `F4` |  |  |
| Vue 3D texturée | `view_3d_textured` | `F5` |  |  |
| Vue 3D unie | `view_3d_flat` | `Maj+F5` |  |  |
| Vue 2D suivante | `cycle_view_2d` | `Tab` |  |  |
| Vue logique 2D | `view_logical` |  |  |  |
| Vue logique | `show_logical_view` |  |  |  |
| Mode de rendu 3D > Texturé | `render_textured` | `Alt+1` |  |  |
| Mode de rendu 3D > Couleurs unies | `render_flat` | `Alt+2` |  |  |
| Mode de rendu 3D > Filaire | `render_wireframe` | `Alt+3` |  |  |
| Mode de rendu 3D > Texturé + arêtes du mesh | `render_textured_wire` | `Alt+4` |  |  |
| Mode de rendu 3D > Aperçu de l'éclairage | `render_lit` | `Alt+5` |  |  |
| Mode de rendu 3D > Texturé sans ombrage | `render_unshaded` | `Alt+6` |  |  |
| Mode de rendu 3D > Groupes de lissage | `render_smoothing_groups` | `Alt+7` |  |  |
| Mode de rendu 3D > Grille de lightmap | `render_lightmap_grid` | `Alt+8` |  |  |
| Mode de rendu 3D > 3D Correction colorimétrique | `render_color_corrected` | `Alt+9` |  |  |
| Mode de rendu 3D > Aperçu de l'éclairage précalculé | `render_baked` | `Ctrl+F5` |  |  |
| Mode de rendu 3D > Aperçu de l'éclairage en ray tracing | `render_ray_traced` | `Ctrl+Shift+F5` |  |  |
| Afficher les modèles | `toggle_models` |  |  |  |
| Afficher les aides et sprites | `toggle_helpers` |  |  |  |
| Afficher les textures outils | `toggle_tool_textures` |  |  | `Ctrl+Maj+F2` |
| Images de fond... | `background_images` |  |  |  |
| Options d'affichage > Informations de la vue 3D | `toggle_view_info` | `O` |  |  |
| Options d'affichage > Boîtes englobantes | `toggle_bounds_overlay` |  |  |  |
| Options d'affichage > Dimensions réelles | `toggle_real_dimensions` | `Alt+M` |  |  |
| Options d'affichage > Afficher les overlays | `toggle_overlays` |  |  |  |
| Options d'affichage > Afficher les connexions | `toggle_connections` |  |  |  |
| Options d'affichage > Afficher les objets d'éditeur | `toggle_editor_objects` |  |  | `Alt+O` |
| Options d'affichage > Afficher les icônes des entités | `toggle_entity_icons` |  |  |  |
| Options d'affichage > Afficher les entités ponctuelles | `toggle_point_entities` |  |  |  |
| Options d'affichage > Afficher les noms des entités en 2D | `toggle_entity_names` |  |  |  |
| Options d'affichage > Aides de toutes les entités | `toggle_helpers_all` |  |  |  |
| Options d'affichage > Afficher les cordes | `toggle_ropes` |  |  |  |
| Options d'affichage > Simuler les cordes | `simulate_ropes` |  |  |  |
| Options d'affichage > Effets de rendu | `toggle_render_effects` |  |  |  |
| Options d'affichage > Aperçu du ciel | `toggle_sky_preview` |  |  |  |
| Options d'affichage > Skybox 3D | `toggle_skybox_3d` | `Alt+V` |  |  |
| Options d'affichage > Modèles de collision | `toggle_collision_models` |  |  |  |
| Options d'affichage > Aperçu du brouillard | `toggle_fog_preview` |  |  |  |
| Options d'affichage > Matériaux animés | `toggle_animated_materials` |  |  |  |
| Options d'affichage > Animer les modèles | `toggle_animated_models` |  |  |  |
| Options d'affichage > Fondu des modèles | `toggle_model_fade` |  |  |  |
| Options d'affichage > Matériaux opaques | `toggle_opaque_materials` |  |  |  |
| Options d'affichage > Pentes praticables | `toggle_walkable` |  |  |  |
| Options d'affichage > Afficher les displacements | `toggle_displacements` |  |  |  |
| Options d'affichage > Limite de distance circulaire | `toggle_radius_culling` |  |  |  |
| Options d'affichage > Surligner les brushes invalides | `toggle_invalid_brushes` |  |  |  |
| Options d'affichage > Utiliser en jeu la sky_camera affichée | `use_sky_camera_in_game` |  |  |  |
| Options d'affichage > Maillage des displacements en vue 2D | `toggle_disp_mesh_2d` |  |  |  |
| Options d'affichage > Praticabilité des displacements | `toggle_disp_walkable` |  |  |  |
| Options d'affichage > Afficher le nodraw | `toggle_nodraw` |  |  |  |
| Options d'affichage > Afficher les collisions des modèles | `toggle_collision_only` |  |  |  |
| Options d'affichage > Aperçu de l'eau | `toggle_water_preview` |  |  |  |
| Options d'affichage > Aperçu des detail props (herbe) | `toggle_detail_preview` |  |  |  |
| Options d'affichage > Aperçu des fog_volume | `toggle_fog_volumes` |  |  |  |
| Options d'affichage > Texture des fog_volume | `toggle_fog_volume_texture` |  |  |  |
| Options d'affichage > Aperçu des poissons | `toggle_fish_preview` |  |  |  |
| Options d'affichage > Poissons qui nagent | `toggle_fish_swim` |  |  |  |
| Options d'affichage > Reflets des cubemaps | `toggle_cubemaps` |  |  |  |
| Options d'affichage > Aperçu de l'heure de la journée | `toggle_time_of_day` |  |  |  |
| Options d'affichage > Courbes de niveau sur les displacements | `toggle_contour_lines` |  |  |  |
| Créer un cycle jour et nuit | `create_day_night_cycle` |  |  |  |
| Options d'affichage > Couleurs des objets en 2D | `toggle_object_colors_2d` |  |  |  |
| Options d'affichage > Couleurs des objets en 3D filaire et plat | `toggle_object_colors_3d` |  |  |  |
| Options d'affichage > Teinter les brushes func_detail | `toggle_detail_tint` |  |  |  |
| Options d'affichage > Afficher les clusters visibles | `toggle_pvs` |  |  |  |
| Options d'affichage > Afficher le nav mesh | `toggle_nav_mesh` |  |  |  |
| Options d'affichage > Afficher les particules | `toggle_particles` |  |  |  |
| Options d'affichage > Particules de la sélection uniquement | `toggle_particles_selected` |  |  |  |
| Options d'affichage > Aperçu des effets de volume | `toggle_entity_fx` |  |  |  |
| Options d'affichage > Vue joueur | `toggle_player_view` | `F6` |  |  |
| Options d'affichage > Prévisualiser les entités color_correction | `toggle_color_correction_preview` |  |  |  |
| Aperçu de l'environnement > Afficher les soundscapes | `toggle_soundscape_view` |  |  |  |
| Aperçu de l'environnement > Entendre les soundscapes dans la vue joueur | `toggle_soundscape_hearing` |  |  |  |
| Masquer la sélection | `hide_selected` | `H` |  |  |
| Masquer le reste | `hide_unselected` | `Ctrl+Maj+H` |  |  |
| Tout afficher | `unhide_all` | `U` |  |  |
| Utiliser les cordons | `toggle_cordon` |  |  |  |
| Déplacer vers un visgroup... | `move_to_visgroup` |  |  |  |
| Retirer de tous les visgroups | `remove_from_all_visgroups` |  |  |  |
| Créer un visgroup des objets masqués | `hidden_to_visgroup` |  |  |  |
| Centrer les vues 2D sur la sélection | `center_2d` | `Ctrl+E` |  |  |
| Centrer la vue 3D sur la sélection | `center_3d` | `Ctrl+Maj+E` |  |  |
| Agrandir la vue | `maximize_view` | `Maj+Z` |  |  |
| Agrandir la fenêtre | `toggle_fullscreen` | `F11` |  |  |
| Zoom avant des vues 2D | `zoom_2d_in` | `+` |  |  |
| Zoom arrière des vues 2D | `zoom_2d_out` | `-` |  |  |
| Réinitialiser le partage des vues | `reset_view_splits` |  | `Ctrl+A` | `Ctrl+A` |
| Distance d'affichage plus courte | `far_plane_closer` |  |  |  |
| Distance d'affichage plus longue | `far_plane_farther` |  |  |  |
| Caméra 3D fluide | `toggle_camera_smoothing` |  |  |  |
| Panneaux > Navigateur de textures | `show_texture_browser` |  |  |  |
| Panneaux > Navigateur de modèles | `show_model_browser` |  |  | `Maj+F10` |
| Panneaux > Propriétés de l'entité | `show_entity_properties` |  |  |  |
| Panneaux > Visgroups | `show_visgroups` |  |  |  |
| Panneaux > Arborescence | `show_outliner` |  |  |  |
| Panneaux > Historique des modifications | `show_history` |  |  |  |
| Panneaux > Barre d'outils | `show_toolbar` |  |  |  |
| Panneaux > Palette d'outils | `show_tool_palette` |  |  |  |
| Panneaux > Barre d'état | `show_status_bar` |  |  |  |
| Panneaux > Palette d'outils sur deux colonnes | `tool_palette_two_columns` |  |  |  |
| Panneaux > Barre d'outils sur deux lignes | `toolbar_two_rows` |  |  |  |
| Panneaux > Réinitialiser la barre d'outils | `reset_toolbar` |  |  |  |
| Panneaux > Navigateur de sons | `show_sound_browser` |  |  | `Maj+F12` |
| Panneaux > Navigateur de particules | `show_particle_browser` |  |  | `Maj+F11` |
| Panneaux > Aperçu des particules... | `particle_preview` |  |  |  |
| Panneaux > Éclairage | `show_lighting` |  |  |  |
| Panneaux > Prefabs | `show_prefabs` |  |  |  |

## Menu Outils

| Commande | Id | Par défaut | Hammer | Hammer++ |
|---|---|---|---|---|
| Parcourir les textures... | `browse_textures` | `Maj+F9` |  |  |
| Rechercher et remplacer des textures... | `replace_textures` | `Ctrl+Maj+R` | (aucun) | (aucun) |
| Grouper | `group` | `Ctrl+G` |  |  |
| Dégrouper | `ungroup` | `Ctrl+U` |  |  |
| Lier à une entité | `tie_to_entity` | `Ctrl+T` |  |  |
| Renvoyer au monde | `move_to_world` | `Ctrl+Maj+W` |  |  |
| Transformer en func_detail | `convert_to_detail` | `Ctrl+Alt+D` |  |  |
| Sélectionner les candidats func_detail... | `select_detail_candidates` |  |  |  |
| Creuser (carve) | `carve` | `Ctrl+Maj+C` |  |  |
| Rendre creux | `make_hollow` | `Ctrl+H` |  |  |
| Fusionner en un solide convexe | `merge_convex` |  |  |  |
| Aligner la sélection sur la grille | `snap_to_grid` | `Ctrl+B` |  |  |
| Transformer... | `transform_dialog` | `Ctrl+M` |  |  |
| Verrouillage des textures | `toggle_texture_lock` | `Maj+L` |  |  |
| Verrouillage de l'échelle des textures | `toggle_texture_scale_lock` | `Maj+K` |  |  |
| Poser au sol | `move_to_floor` | `Alt+N` |  |  |
| Coller au plafond | `move_to_ceiling` | `Alt+U` |  |  |
| Aligner chaque objet sur la grille | `snap_to_grid_individually` | `Ctrl+Maj+B` |  |  |
| Centrer les origines | `center_origins` |  |  |  |
| Rotation Z aléatoire | `random_rotate` |  |  |  |
| Options de rotation Z aléatoire... | `random_rotate_dialog` |  |  |  |
| Pivot déplaçable | `toggle_pivot` |  |  |  |
| Poser au sol, aligné sur la surface | `move_to_floor_aligned` | `Ctrl+Alt+N` |  |  |
| Coller au plafond, aligné sur la surface | `move_to_ceiling_aligned` | `Ctrl+Alt+U` |  |  |
| Fusionner les brushes | `merge_brushes` | `Ctrl+Maj+M` |  |  |
| Intersection de brushes | `intersect_brushes` | `Ctrl+Maj+K` |  |  |
| Union de brushes | `union_brushes` |  |  |  |
| Décaler la face... | `inset_face` |  |  |  |
| Décalage interactif (I) | `inset_interactive` | `I` |  |  |
| Extrusion interactive (E) | `extrude_interactive` | `E` |  |  |
| Extruder selon la normale | `extrude_along_normal` | `Alt+Maj+E` |  |  |
| Direction d'extrusion : suivante (chaque normale, moyenne, axe) | `extrude_cycle_direction` |  |  |  |
| L'extrusion agrandit le brush | `toggle_extrude_grow` |  |  |  |
| Nodraw sur les faces cachées... | `nodraw_hidden_faces` |  |  |  |
| Blocs nodraw sous les displacements | `nodraw_under_displacements` | `Ctrl+Alt+C` |  |  |
| Remplir d'eau | `fill_with_water` | `Ctrl+Alt+W` |  |  |
| Créer une skybox 3D depuis la sélection | `make_3d_skybox` |  |  |  |
| Relier deux arêtes | `bridge_edges` | `Ctrl+Alt+B` |  |  |
| Triangles compilés | `toggle_compiled_triangles` |  |  |  |
| Rogner les faces de l'overlay | `trim_overlay_faces` |  |  |  |
| Lier chacun à sa propre entité | `tie_each_to_entity` | `Ctrl+Maj+T` |  |  |
| Modifier la courbe | `curve_edit` |  |  |  |
| Modifier la route | `road_edit` |  |  |  |
| Générateur de trottoirs... | `road_sidewalk` |  |  |  |
| Générateur de bordures et caniveaux... | `road_curb` |  |  |  |
| Fondre le terrain sur la route... | `road_terrain` |  |  |  |
| Modifier les détails de route... | `roadside_edit` |  |  |  |
| Aligner > Aligner à gauche | `align_left` |  |  |  |
| Aligner > Aligner à droite | `align_right` |  |  |  |
| Aligner > Aligner en haut | `align_top` |  |  |  |
| Aligner > Aligner en bas | `align_bottom` |  |  |  |
| Aligner > Centrer horizontalement | `align_center_horizontal` |  |  |  |
| Aligner > Centrer verticalement | `align_center_vertical` |  |  |  |
| Retourner > Retourner X | `flip_x` |  |  |  |
| Retourner > Retourner Y | `flip_y` |  |  |  |
| Retourner > Retourner Z | `flip_z` |  |  |  |
| Retourner > Retourner horizontalement | `flip_horizontal` | `Ctrl+L` |  |  |
| Retourner > Retourner verticalement | `flip_vertical` |  | `Ctrl+I` | `Ctrl+I` |
| Insérer un point de chemin après la sélection | `path_insert_point` |  |  |  |
| Supprimer des points de chemin et relier | `path_remove_point` |  |  |  |
| Poser sur la cible | `place_on_top` | `Alt+T` |  |  |
| Plaquer contre le mur | `place_against_wall` | `Alt+L` |  |  |
| Plaquer contre le mur, dos au mur | `place_against_wall_away` | `Alt+Maj+L` |  |  |
| Placer à côté de la cible | `place_next_to` | `Alt+X` |  |  |
| Reposer les objets flottants | `settle_floating` | `Alt+Maj+N` |  |  |
| Ajuster au sol (appuis) | `fit_to_ground` | `Alt+G` |  |  |
| Aperçu de la forme | `show_shape_preview` | `Alt+Maj+M` |  |  |
| Créer un prefab... | `create_prefab` | `Ctrl+R` |  |  |
| Insérer le prefab à sa taille d'origine | `insert_original_prefab` | `Alt+Maj+C` |  |  |
| Semis par matériau... | `scatter_by_material` |  |  |  |
| Placement physique (chute et pose) | `physics_placement` |  |  |  |
| Convertir les brushes en prop | `brushes_to_prop` |  |  |  |
| Convertir le prop en brushes... | `prop_to_brushes` |  |  |  |
| Générer le nav mesh | `generate_nav_mesh` |  |  |  |
| Combiner des props... | `combine_props` |  |  |  |
| Options des props (Propper)... | `propper_options` |  |  |  |
| Éditeur de shaders... | `shader_editor` |  |  |  |
| Éditeur de VTF... | `vtf_editor` |  |  |  |
| Envoyer vers Blender | `send_to_blender` |  |  |  |
| Mettre à jour depuis Blender | `pull_from_blender` |  |  |  |
| Arrêter le lien direct avec Blender | `stop_blender_link` |  |  |  |
| Installer l'add-on Blender | `install_blender_addon` |  |  |  |
| Démarrer le lien direct avec Garry's Mod | `live_link_start` |  |  |  |
| Arrêter le lien direct | `live_link_stop` |  |  |  |
| État du lien direct... | `live_link_panel` |  |  |  |
| Déclencher une entrée dans le jeu... | `live_link_fire_input` |  |  |  |
| Téléporter le joueur à la caméra 3D | `live_link_teleport` |  |  |  |
| Ramener le joueur | `live_link_teleport_back` |  |  |  |
| Le joueur suit la caméra 3D | `live_link_camera_to_game` |  |  |  |
| La caméra 3D suit le joueur | `live_link_camera_from_game` |  |  |  |
| Renvoyer toutes les modifications au jeu | `live_link_resync` |  |  |  |
| Retirer l'addon du lien direct de Garry's Mod | `live_link_remove_addon` |  |  |  |
| Éditeur de sons... | `sound_editor` |  |  |  |
| Éditeur de correction des couleurs... | `color_correction_editor` |  |  |  |
| Instances > Créer une instance depuis la sélection... | `create_instance` | `Alt+S` |  |  |
| Instances > Modifier l'instance | `edit_instance` |  |  |  |
| Instances > Fusionner les instances sélectionnées | `collapse_instances` |  |  |  |
| Instances > Fusionner toutes les instances... | `collapse_all_instances` |  |  |  |
| Instances > Instances : masquées | `instances_hidden` |  |  |  |
| Instances > Instances : teintées | `instances_tinted` |  |  |  |
| Instances > Instances : normales | `instances_normal` |  |  |  |
| Outil de sélection | `tool_select` | `Maj+S` |  |  |
| Outil caméra | `tool_camera` | `Maj+C` |  |  |
| Outil entité | `tool_entity` | `Maj+E` |  |  |
| Outil bloc | `tool_block` | `Maj+B` |  |  |
| Application de texture | `tool_texture` | `Maj+A` |  |  |
| Appliquer la texture actuelle | `apply_current_texture` | `Maj+T` |  |  |
| Outil décal | `tool_decal` | `Maj+D` |  |  |
| Outil overlay | `tool_overlay` | `Maj+O` |  |  |
| Outil de découpe | `tool_clip` | `Maj+X` |  |  |
| Outil tranche | `tool_slice` | `Maj+Y` |  |  |
| Outil extruder / creuser | `tool_extrude` | `Maj+I` |  |  |
| Outil biseau | `tool_bevel` | `Maj+J` |  |  |
| Outil vertex | `tool_vertex` | `Maj+V` |  |  |
| Outil displacement | `tool_displacement` | `Maj+P` |  |  |
| Outil polygone | `tool_polygon` | `Maj+N` |  |  |
| Outil courbe | `tool_curve` | `Maj+U` |  |  |
| Outil route | `tool_road` |  |  |  |
| Outil tuyau | `tool_pipe` |  |  |  |
| Outil passerelle | `tool_catwalk` |  |  |  |
| Outil spline | `tool_spline` |  |  |  |
| Outil cordon | `tool_cordon` |  |  |  |
| Outil mesure | `tool_measure` |  |  |  |
| Outil chemin | `tool_path` |  |  |  |
| Outil sprinkle | `tool_sprinkle` |  |  |  |
| Scinder la face | `vertex_split_face` | `Ctrl+F` |  |  |
| Mettre les sommets à l'échelle... | `vertex_scale` | `Alt+E` |  |  |
| Souder les sommets sélectionnés | `vertex_weld` |  |  |  |
| Souder les sommets par distance | `vertex_weld_distance` |  |  |  |
| Supprimer les faces et arêtes dégénérées | `vertex_cleanup` |  |  |  |
| Faire glisser la boucle d'arêtes... | `edge_slide` |  |  |  |
| Faire tourner les sommets... | `vertex_rotate` |  |  |  |
| Lisser la boucle du displacement | `disp_smooth_loop` |  |  |  |
| Fixer la hauteur de la boucle du displacement | `disp_loop_height` |  |  |  |
| Subdiviser les displacements | `disp_subdivide` |  |  |  |
| Inverser l'alpha des displacements | `disp_invert_alpha` |  |  |  |
| Ajouter du bruit aux displacements... | `disp_noise` |  |  |  |
| Bruit fractal sur les displacements... | `disp_fractal_noise` |  |  |  |
| Érosion thermique des displacements... | `disp_thermal_erosion` |  |  |  |
| Érosion hydraulique des displacements... | `disp_hydraulic_erosion` |  |  |  |
| Fusionner les hauteurs des displacements | `disp_blend_heights` |  |  |  |
| Limiter la pente des displacements | `disp_limit_slope` |  |  |  |
| Uniformiser la pente des displacements | `disp_uniform_slope` |  |  |  |
| Sélectionner les displacements par pente | `disp_select_by_slope` |  |  |  |
| Displacement en maillage... | `disp_to_mesh` |  |  |  |
| Générer un terrain... | `generate_terrain` |  |  |  |
| Maillage en displacement... | `mesh_to_disp` |  |  |  |
| Plaquer les displacements sur un maillage... | `disp_conform_mesh` |  |  |  |
| Daller la sélection avec des displacements... | `disp_tile_selection` |  |  |  |
| Verrouillage UV (outil sommets) | `toggle_uv_lock` |  |  |  |
| Recharger le contenu depuis le disque | `reload_content` |  |  |  |
| Reconstruire l'index du contenu | `rebuild_content_index` |  |  |  |
| Serveur MCP | `toggle_mcp_server` |  |  |  |
| Installer MCP dans Claude, Codex et Gemini | `mcp_install` |  |  |  |
| MCP... | `mcp_panel` |  |  |  |
| Palette de commandes... | `command_palette` | `Ctrl+P` |  |  |
| Options... | `settings` | `Ctrl+,` |  |  |

## Menu Fenêtre

| Commande | Id | Par défaut | Hammer | Hammer++ |
|---|---|---|---|---|
| Disposition > Enregistrer la disposition... | `save_layout` |  |  |  |
| Disposition > Réinitialiser la disposition | `reset_layout` |  |  |  |
| Console | `show_console` | `` ` `` |  |  |
| Map suivante | `next_map` | `Ctrl+Tab` |  |  |
| Map précédente | `previous_map` | `Ctrl+Maj+Tab` |  |  |

## Menu Aide

| Commande | Id | Par défaut | Hammer | Hammer++ |
|---|---|---|---|---|
| Raccourcis clavier | `keyboard_shortcuts` | `F1` |  |  |
| Documentation | `open_docs` |  |  |  |
| Signaler un problème | `report_issue` |  |  |  |
| Rechercher des mises à jour... | `check_for_updates` |  |  |  |
| Copier le rapport de performances | `copy_performance_report` |  |  |  |
| Aide de l'entité | `entity_help` |  |  |  |
| À propos de Hammer Pro | `about` |  |  |  |

## Éditeur de particules (Outils > Contenu et éditeurs)

| Action | Raccourci | Rôle |
|---|---|---|
| `particle_editor` | Aucun | Ouvre l'éditeur PCF intégré et sélectionne l'effet de l'entité sélectionnée si son fichier peut être chargé sans abandonner les modifications en cours. |

Voir [Particules](../features/particles.md).

## Palette de commandes uniquement

| Commande | Id | Par défaut | Hammer | Hammer++ |
|---|---|---|---|---|
| Gizmo en repère local | `toggle_gizmo_local` | `Ctrl+J` |  |  |
| Changer le mode du gizmo (déplacer, pivoter, échelle) | `cycle_gizmo_mode` |  |  |  |
| Changer le mode d'édition 3D (gizmo, cadre, aucun) | `cycle_edit_mode` |  |  | `X` |
| Installer la mise à jour disponible | `install_update` |  |  |  |
| Créer un brush hint | `make_hint_brush` |  |  |  |
| Mode caméra : appliquer la texture à la face visée | `fly_apply_texture` | `T` |  |  |
| Mode caméra : appliquer la texture à tout le brush visé | `fly_apply_texture_brush` | `F` |  |  |
| Mode caméra : prélever la texture de la face visée | `fly_pick_texture` | `V` |  |  |
| Mode caméra : aligner la texture de la face visée sur la vue | `fly_align_texture` | `N` |  |  |

## Touches dans l'outil de découpe

Quand l'outil de découpe est actif, ces touches vont d'abord à l'outil (elles l'emportent sur les raccourcis de la carte qui utilisent la même touche) :

| Touche | Rôle |
|---|---|
| `Maj+X` (à nouveau), `Tab`, `Maj+Tab` | Alterner les morceaux conservés : les deux, l'avant, l'arrière. |
| `Entrée` | Découper. |
| `Échap` | Effacer les points de découpe. |
| `C` | Mode trois points dans les vues 2D. |
| `X` | Alterner l'axe de la coupe `Maj` + clic dans la vue 3D : Auto, X, Y, Z. |
| `O` | Afficher ou masquer les mesures. |
| `Maj` + clic (3D) | Plan d'axe passant par le point cliqué. |
| `Ctrl` + clic (3D) | Plan de la face cliquée. |
| `Alt` (maintenu) | Sans magnétisme. |

Voir [Outil de découpe](../features/clip-tool.md).

## Touches dans l'outil tranche

Quand l'outil tranche est actif, ces entrées vont d'abord à l'outil :

| Touche | Rôle |
|---|---|
| `Maj+Y` (à nouveau), `Tab`, `O` | Alterner entre de gauche à droite et de haut en bas. |
| Molette (3D), `Maj` + molette (2D) | Plus ou moins de segments, de 1 à 64. |
| Clic gauche, `Entrée` | Appliquer les coupes. |
| Clic droit, `Échap` | Remettre la position au centre de l'objet. |
| `Alt` (maintenu) | Sans magnétisme. |

Voir [Outil tranche](../features/slice-tool.md).

## Touches dans l'outil bloc

Pendant la création d'une forme (glissement, boîte en attente, ou étapes de base et de hauteur en 3D) :

| Touche | Rôle |
|---|---|
| Molette | Un côté de plus ou de moins (cylindre, pointe, sphère, arche, tore, pilier), une marche (escalier, escalier en colimaçon) ou un segment d'arc (encadrement de porte avec arche). La vue ne zoome pas pendant ce temps. |
| `Maj` + molette | Le même nombre par 4. |
| `Ctrl` + molette | Inchangé : taille de la grille ou zoom de toutes les vues 2D. |
| `Entrée` | Créer la forme en attente. |
| `Échap` | L'annuler (la molette zoome de nouveau). |
| `Alt` (maintenu) | Sans magnétisme. |

Voir [Outil bloc](../features/block-tool.md#changer-le-nombre-avec-la-molette).

## Touches dans l'outil tuyau

Pendant le placement du tracé d'un tuyau :

| Touche | Rôle |
|---|---|
| `Maj` + molette | Un côté de plus ou de moins sur un tuyau rond (5 à 48), une tranche par coude de plus ou de moins sur un tuyau carré (1 à 32). La molette seule zoome toujours. |
| `Entrée`, double clic | Créer le tuyau. |
| `Retour arrière` | Retirer le dernier point. |
| `Échap` | Annuler le tracé. |

Voir [Outil tuyau](../features/pipe-tool.md).

## Touches dans l'outil spline

| Touche | Effet |
|---|---|
| Clic | Ajouter un point après le point sélectionné (sur la surface dans la vue 3D). |
| Glisser un point | Le déplacer (sur les surfaces dans la vue 3D). |
| `Ctrl` + clic sur la courbe | Y insérer un point. |
| `Maj` + molette, `Alt` + molette | Roulis (5 degrés par cran) et largeur (0,1 par cran) du point sélectionné. |
| `Entrée`, double clic | Générer, ou appliquer les changements d'une spline modifiée. |
| `Suppr` | Supprimer le point sélectionné. |
| `Retour arrière` | Retirer le dernier point d'une nouvelle spline. |
| `Échap` | Désélectionner le point, puis annuler. |

Les actions `spline_edit` (Modifier la spline) et `spline_bake` (Figer la spline en objets ordinaires) sont dans Outils > Courbes et routes. Voir [Outil spline](../features/spline-tool.md).

## Touches dans l'outil courbe

| Touche | Rôle |
|---|---|
| `Maj` + molette | Plus ou moins de subdivisions pendant le tracé ou l'ajustement de la courbe (2 à 4096). La molette seule zoome toujours. |
| `Entrée` | Valider, puis créer. |
| `Retour arrière` | Retirer le dernier point. |
| `Échap` | Annuler la courbe. |

Voir [Outil courbe](../features/curve-tool.md).

## Pages liées

- [Raccourcis clavier](../features/keyboard-shortcuts.md)
- [Palette de commandes](../features/command-palette.md)
- [Référence des paramètres](settings.md)
- [Commandes de script](script-commands.md)
- [Serveur MCP](mcp-server.md)

---
[Retour à l'index de la documentation](../README.md)
