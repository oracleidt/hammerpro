[Documentation](../README.md) > Fonctionnalités > Propper | [English](../../en/features/propper.md) | [Русский](../../ru/features/propper.md) | [简体中文](../../zh/features/propper.md)

# Propper

Propper transforme des brushes et des displacements sélectionnés en modèle compilé, avec collision optionnelle, niveaux de détail et matériaux de mélange cuits, et les remplace par un `prop_static`, un `prop_dynamic` ou un `prop_physics` mobile. Unpropper fait l'inverse : il reconstruit un prop en brushes modifiables.

## Ouvrir Propper

| Commande | Où | Ce qu'il faut |
|---|---|---|
| **Convertir les brushes en prop...** | Menu **Outils**, et un bouton de la palette d'outils | Des brushes sélectionnés (du monde ou d'entités). Grisé sinon : « Sélectionnez les brushes à transformer en prop ». |
| **Convertir le prop en brushes...** | Menu **Outils**, et un bouton de la palette d'outils | Une entité `prop_*` sélectionnée dont le `model` est un `.mdl`. Grisé sinon : « Sélectionnez un prop à retransformer en brushes ». |
| **Options des props (Propper)...** | Menu **Outils** | Rien. |

Aucune n'a de raccourci par défaut (attribuez-en un dans **Paramètres > Clavier**).

## Convertir les brushes en prop

### Fenêtre de création

**Convertir les brushes en prop...** ouvre une fenêtre à quatre onglets avec un aperçu 3D texturé intégré. Réglez les options avant de cliquer sur **Créer le prop**. **Annuler** ou Échap ferme la fenêtre sans exporter de fichiers ni remplacer les brushes.

| Onglet | Options |
|---|---|
| **Modèle** | **$modelname** : chemin et nom relatifs à `models/` (préfixe `models/` et extension `.mdl` facultatifs ; lettres, chiffres, `_ - .` et `/` seulement), dossier du contenu exporté, dossier des sources QC/SMD, physique, `$staticprop`, masse et LOD. |
| **Collision** | Trois niveaux : **Aucune collision**, **Boîte** (une boîte englobante) et **Précise**. Précise propose **Pièces des brushes d’origine** (un morceau convexe par brush), **Une enveloppe convexe**, **Décomposition convexe** (plusieurs morceaux convexes qui suivent la forme, façon VHACD) et **Modifier les pièces convexes** (manuel). L’enveloppe et la décomposition ont **Morceaux max** (1 à 40) et **Sommets max par morceau** (8 à 128), enregistrés dans `lab.collision_max_pieces` et `lab.collision_max_hull_vertices` ; le mode précis choisi est retenu (`lab.propper_collision_mode`). La collision est obligatoire pour les props physiques. |
| **Éclairage et limites** | Régler `$illumposition` avec les champs XYZ ou son marqueur. Choisir les limites automatiques ou un `$bbox` personnalisé : champs minimum/maximum, huit coins et axes colorés dans la vue 3D ; le point central déplace toute la boîte sans changer sa taille. Les coordonnées sont locales à l’origine du modèle, au centre de la sélection. |
| **Matériaux** | **$modelname** à nouveau (le même champ que dans l’onglet Modèle) au-dessus de **$cdmaterials**. Les matériaux déjà en `VertexLitGeneric` gardent leurs chemins de matériaux et de textures par défaut. Les matériaux convertis/cuits sont exportés sous `$cdmaterials`, relatif à `materials/`. Décochez **Réutiliser les matériaux VertexLitGeneric** pour tout copier dans ce dossier, VMT et dépendances VTF compris. Choisir `$surfaceprop` dans toutes les surfaces déclarées par le jeu monté, y compris les surfaces personnalisées, ou utiliser automatiquement le matériau dominant. |

**Modifier la collision à la main.** Dans **Modifier les pièces convexes**, choisissez une pièce (**Ajouter une boîte** et **Supprimer la pièce** ajoutent et retirent des pièces), puis ce que vous déplacez : **Sommets**, **Arête** ou **Face**. Les poignées de ce type s’affichent sur la pièce (celles des arêtes et des faces sont en leur milieu) et la poignée choisie est surlignée avec ses arêtes. Faites glisser une poignée, ou un de ses axes colorés pour rester sur cet axe : une arête déplace ses deux sommets ensemble, une face tous ses sommets. **Aligner sur la grille** (activé par défaut, `lab.propper_collision_snap`) pose les sommets déplacés sur la grille de l’éditeur et déplace les arêtes et faces par pas entiers de grille. Les champs XYZ donnent la position exacte d’un sommet ou du centre d’une arête ou d’une face. Chaque pièce reste convexe : un déplacement qui pousserait un sommet à l’intérieur de la pièce ou sur un autre sommet est refusé avec un message et la pièce garde sa dernière forme valide. Passer en édition manuelle depuis la décomposition ou l’enveloppe donne une copie modifiable de ces pièces. La barre de l’aperçu affiche le nombre de morceaux (« 12 morceaux convexes »). Par MCP, `edit_prop_collision` choisit le mode, déplace sommets, arêtes et faces, ajoute ou retire des pièces et règle `$modelname` et `$cdmaterials` de la fenêtre ouverte ; `preview_collision` renvoie l’enveloppe ou la décomposition de n’importe quels brushes avec un dessin.

Glisser avec le clic droit fait tourner la vue, le clic milieu la déplace et la molette zoome. Les surimpressions de collision, de limites et du point d’éclairage sont indépendantes ; **Cadrer** inclut le modèle et les points modifiables. L’aperçu se met à jour pendant les modifications.

**Aperçu des niveaux de détail.** Au-dessus de l’aperçu 3D, la ligne **Niveau de détail** a un bouton par niveau (**LOD 0** est le modèle complet, puis LOD 1, LOD 2...). Cliquez sur l’un d’eux pour voir ce niveau dans l’aperçu avec ses matériaux : tournez, déplacez et zoomez comme pour le modèle complet, et cochez **Fil de fer** pour voir ses triangles. Le survol d’un bouton donne son nombre de triangles, la part du modèle complet qu’il garde, sa valeur de bascule `$lod` et la distance approximative à laquelle le jeu passe à ce niveau. La ligne sous les boutons répète ces informations pour le niveau affiché. Les niveaux sont faits par le même simplificateur que l’export : l’aperçu montre ce qui sera compilé. Modifiez **Chacun garde**, **Niveaux** ou une distance de bascule dans l’onglet **Modèle** et l’aperçu et les nombres suivent un instant plus tard (la simplification tourne en arrière-plan ; une roue tourne pendant le calcul). **Auto selon la distance** (`lab.propper_lod_auto`) choisit le niveau d’après la distance de la caméra comme le jeu (écran 1080p, champ de vision 75 par défaut) : dézoomez à la molette pour voir les niveaux changer, la ligne donne la distance de la caméra et le niveau affiché. Cliquer sur un bouton de niveau le désactive. Via MCP, `preview_prop_lods` renvoie les mêmes nombres par niveau et un dessin de chaque niveau, et choisit le niveau affiché par la fenêtre.

Lors de l’adaptation des matériaux de brushes aux modèles, le convertisseur adapte aussi la teinte statique des reflets à l’espace colorimétrique du shader de modèle, conserve l’alignement du détail sur la transformation de base et transfère les variantes de shader vers VertexLitGeneric. Les matériaux de modèles existants conservent leurs paramètres. Les shaders de brushes et de modèles ont des fonctions différentes : vérifiez en jeu les proxies personnalisés et les transformations indépendantes de masque de reflet.

La case `$staticprop` crée un `prop_static` lorsqu’elle est cochée, un `prop_dynamic` lorsqu’elle est décochée ; elle est désactivée pour un `prop_physics` mobile. Par défaut : collision activée, masse de 10 kg, quatre LOD à 50 %. **Options des props (Propper)...** conserve les valeurs par défaut du type, de la collision, de la masse et des LOD (`lab.propper_physics`, `lab.propper_static`, `lab.propper_collision`, `lab.propper_mass`, `lab.model_lod`). Les chemins et la géométrie manuelle se règlent dans la fenêtre de création. La fenêtre retient ce que vous avez utilisé la dernière fois : le dossier du modèle, le dossier du contenu exporté, le dossier des sources QC/SMD, un dossier `$cdmaterials` personnalisé, `$surfaceprop` et la case de réutilisation des matériaux. Le chemin du modèle démarre dans le dernier dossier avec le dernier nom et le prochain numéro libre (`doorway01`, puis `doorway02`, en sautant les noms déjà utilisés dans la carte ou sur le disque). La flèche à côté du chemin du modèle liste les dossiers récents et donne un nouveau nom libre dans le dossier courant. **Combiner des props** retient de la même façon son dossier de modèle et sa destination.

Les props créés reçoivent `angles` `0 0 0`, et les outils de rotation, le gizmo et **Transformer...** (Ctrl+M) tournent aussi les props sans clé `angles` (anciens props créés, entités écrites à la main) : leur origine tourne autour du pivot et leurs angles sont écrits.

Via MCP, réglez les valeurs par défaut avec `set_setting`, sélectionnez les brushes puis lancez `brushes_to_prop`. Vérifiez la fenêtre et cliquez sur **Créer le prop**. Entrée valide lorsqu’aucun champ de texte n’a le focus clavier.

### Avant de commencer

- Garry's Mod doit être configuré (**Paramètres > Jeu**) ou détecté, et un compilateur de modèles doit exister : celui choisi dans **Paramètres > Compilation > Compilateur de modèles**, sinon le studiomdl du jeu (`bin/win64/studiomdl.exe`, sinon `bin/studiomdl.exe`). Des messages vous préviennent quand le dossier du jeu ou le compilateur manque.
- Sélectionnez les brushes et displacements qui forment le prop. Seules leurs faces visibles comptent ; une sélection sans aucune donne « La sélection n'a aucune face visible pour faire un prop. »

### Ce qui se passe

1. La géométrie est collectée. Les faces gardent leur matériau et leur alignement de texture (ombrage plat, comme des brushes). Les displacements gardent leurs normales lissées ; comme en jeu, seule la face déplacée d'un brush displacement existe.
2. La propriété de surface est celle choisie dans la liste, ou celle du matériau dominant en mode automatique.
3. Un modèle ne peut pas utiliser les matériaux de mélange (`WorldVertexTransition`) des displacements : chaque displacement concerné reçoit un rectangle d'un atlas de texture (4096 texels de large au plus) où les deux textures sont mélangées par l'alpha peint, comme le fait le shader (avec `$blendmodulatetexture`, la texture `$detail`, et les bump maps mélangées en une normal map). Un matériau `VertexLitGeneric` affiche le résultat. Le reste du modèle garde ses matériaux.
4. Les niveaux de détail sont faits selon les réglages partagés (voir plus bas).
5. La collision utilise le mode choisi. Par défaut, les pièces d’origine conservent chaque brush comme une partie convexe, faces d’outils comprises. Les displacements sont découpés en dalles descendant de 8 unités sous leur surface. Les modes enveloppe, décomposition, boîte et manuel utilisent la géométrie affichée dans l’aperçu de collision. Le QC reçoit `$concave` et `$maxconvexpieces` seulement quand la collision a plus d’un morceau.
6. Les sources QC/SMD sont écrites dans le dossier choisi. studiomdl compile dans un dossier de travail privé. Le modèle, ses données de sommets/collision et les matériaux copiés sont vérifiés puis exportés dans `models/` et `materials/` du dossier de contenu choisi. La console affiche la sortie du compilateur.
7. Le dossier exporté est monté dans l’éditeur. Les brushes sont remplacés par le type de prop choisi, en une étape d’annulation. Si la map a changé pendant la compilation, les fichiers sont exportés mais les brushes d’origine sont conservés.

La notification et la console donnent le résultat : niveaux de détail avec leur nombre de triangles, pièces de collision, propriété de surface, et la taille de l'atlas cuit s'il y en a un.

## Options des props (Propper)

Cette fenêtre regroupe les options de création ci-dessus. L'[import de modèles](model-import.md) partage les LOD dans `[lab.model_lod]` ; le type physique et la collision de cette fenêtre s'appliquent à la conversion de brushes.

| Option | Effet | Défaut |
|---|---|---|
| **Niveaux de détail (LOD)** | Crée des versions simplifiées du modèle que le jeu affiche de loin (moins de triangles, même apparence). | Activé |
| **Niveaux** | Niveaux sous le modèle complet, de 3 à 6. Les gros modèles en ont un ou deux de plus. | 4 |
| **Chacun garde** | Part des triangles du niveau précédent que garde chaque niveau, de 20 à 90 %. Les petits modèles sont réduits plus doucement. | 50 % |

Chaque LOD de 1 à 6 possède une case **Distance automatique**. Décochez-la pour saisir son propre seuil, avec des décimales si nécessaire, ou cochez-la pour retrouver le calcul automatique. Les derniers niveaux servent aussi aux LOD supplémentaires des modèles complexes. Les valeurs sont conservées dans `lab.model_lod.distances` (`0` signifie automatique), partagées avec l’import de modèles et exportées dans l’ordre croissant. Un seuil inférieur ou égal au précédent est relevé au-dessus de celui-ci. Ce sont les seuils Source `$lod` : la distance réelle dépend aussi du FOV et de la résolution.

Les seuils automatiques doublent à chaque niveau. La simplification préserve les bords entre matériaux, les trous et la silhouette : les zones plates sont réduites en premier. Les faces cachées entre les brushes du prop qui se touchent sont laissées hors des niveaux de détail. Les arêtes vives entre les faces planes des brushes sont aussi simplifiées, avec un coût qui grandit avec le changement de forme, et le placage de texture de chaque face suit son plan : un prop fait de brushes atteint la part demandée comme un modèle lisse. Un niveau s’arrête plus tôt seulement là où aller plus loin casserait la forme (une boîte reste une boîte) ; la ligne de l’aperçu donne alors la part demandée. La fenêtre rappelle aussi comment la collision et les matériaux de mélange sont traités. **Fermer** ou `Échap` la ferme.

**Compilateur de modèles.** Propper, Combiner des props et **Compiler un QC...** du navigateur de modèles utilisent le programme choisi dans **Paramètres > Compilation > Compilateur de modèles** (`compile.model_compiler`, absent : le studiomdl du jeu) avec `-game <dossier> -nop4 -verbose`, les arguments de `compile.model_compiler_args`, puis le fichier QC. NekoMDL remplace studiomdl tel quel (ses options, comme `-maxbones 128`, vont dans les arguments). Le code de sortie décide du succès, et la console montre la sortie du compilateur. Si le programme choisi n'existe plus, le message le nomme. L'[import de modèles](model-import.md) a son propre compilateur intégré et ne l'appelle jamais. Par MCP, `set_model_compiler` le lit et le change avec `confirm: true` (`set_setting` refuse les chemins de programmes). Les exécutions automatisées (`--script`) ne compilent jamais de modèles.

## Combiner des props

**Outils > Placement et props > Combiner des props...** (aussi dans le menu du clic droit des vues, actif quand au moins deux `prop_static` sont sélectionnés) fusionne les `prop_static` sélectionnés en un nouveau modèle statique, comme Propper++ : moins d'appels de rendu, car le moteur dessine un maillage par matériau du nouveau modèle au lieu d'un par prop et par matériau.

La fenêtre montre le nombre de props, les triangles, les appels de rendu avant et après, et les morceaux de collision, et propose :

| Option | Effet |
|---|---|
| **Modèle** | Chemin sous `models/`, par défaut `hammerpro/combined/<map>_<hash>`. |
| **Destination** | Dossier de contenu où le modèle est exporté, par défaut le dossier du jeu (comme Propper). |
| **Origine** | **Centre** de la sélection ou **Bas** (centre du bas, pratique pour poser au sol). |
| **Collision** | Fusionne la collision des props : les morceaux convexes de chaque `.phy`, ou une enveloppe convexe du maillage quand un modèle n'en a pas. Les props avec `solid 0` n'ajoutent pas de collision. |
| **Morceaux de collision (max)** | Au-delà (32 par défaut, 128 au plus), les morceaux de chaque prop, puis des props voisins, sont fusionnés en enveloppes convexes. |
| **Niveaux de détail (LOD)** | Décochez pour garder tous les détails du modèle fusionné à toute distance. L'option de compilation `-mergenolod` fait de même pour `-mergestaticprops`. |
| **Garder les originaux (cachés)** | Les props d'origine vont dans le visgroup caché `Combined props (originals)` au lieu d'être supprimés. Avec **Compiler les objets cachés** activé ils seraient aussi compilés : la fenêtre vous prévient. |

Ce qui se passe :

1. Le maillage de chaque prop est lu depuis ses `mdl`, `vvd` et `vtx` avec son body group, placé selon son origine, ses angles et son échelle, et le matériau de son **skin** est appliqué (des skins différents d'un même modèle deviennent des matériaux différents).
2. Les triangles sont groupés par matériau, les niveaux de détail sont refaits avec les [réglages de LOD des modèles](#options-des-props-propper), le modèle est écrit en SMD et QC (`$staticprop`) puis compilé avec le **compilateur de modèles** de **Paramètres > Compilation** (le studiomdl du jeu par défaut, NekoMDL ou un autre remplaçant si vous l'avez choisi).
3. Les props sont remplacés par un seul `prop_static` en une étape d'annulation. Leurs clés d'éclairage communes (`disableshadows`, `disablevertexlighting`, `disableselfshadowing`, `ignorenormals`, `disableflashlight`...) sont copiées ; les distances de fondu sont copiées si tous les props sont d'accord, sinon abandonnées avec un avertissement ; `solid` vaut 6 si un des props était solide.

Refus, avec un message clair : une entité qui n'est pas un `prop_static`, un modèle avec des os ou des animations (plus d'un os), des props aux options d'éclairage différentes (combinez-les en groupes séparés), un modèle manquant, ou plus de 150000 triangles.

Tout le modèle combiné est éclairé depuis une seule origine d'éclairage comme tout prop statique : combinez des props proches qui reçoivent la même lumière. MCP : `combine_props` (avec `dry_run` pour seulement planifier).

## Convertir le prop en brushes (Unpropper)

La fenêtre **Convertir le prop en brushes** travaille sur le premier prop sélectionné (`prop_static`, `prop_dynamic`, `prop_physics` ou tout `prop_*` avec un modèle `.mdl`). Elle lit le modèle dans le contenu du jeu, avec les bodygroups de sa clé `body`, les matériaux de son `skin`, et son origine, ses angles et son échelle. La fenêtre affiche le chemin du modèle, son nombre de triangles de rendu, et s'il a un modèle de collision (« Modèle de collision : N pièces convexes (une brush chacune). » ou « Pas de modèle de collision : les brushes sont construites depuis le maillage de rendu. »).

| Option | Effet | Défaut |
|---|---|---|
| **Forme depuis** - **Automatique** | Le modèle de collision quand le modèle en a un (les brushes exactes d'un prop fait avec Hammer Pro), sinon le maillage de rendu. | Choisi |
| **Forme depuis** - **Modèle de collision** | Une brush par pièce convexe du modèle de collision. Refusé pour un modèle qui n'en a pas. | |
| **Forme depuis** - **Maillage de rendu (pièces convexes)** | Des brushes construites depuis les parties convexes du maillage visible : proches du modèle, approximatives sur les formes courbes ou creuses. | |
| **Mettre les brushes dans** | **func_detail** (un nouveau), ou **Le monde** (groupées quand il y a plusieurs brushes). | func_detail |
| **Garder le prop** | Laisse le prop dans la map à côté des brushes. | Désactivé |

Ces choix sont enregistrés (`unprop_shape`, `unprop_detail`, `unprop_keep_prop` dans `[lab]`). **Convertir** (`Entrée`) lance la conversion, **Annuler** (`Échap`) ferme la fenêtre.

Chaque face de brush reprend le matériau et l'alignement de texture des triangles du modèle posés dessus ; les faces que le modèle ne dessine pas (faces cachées, faces nodraw et d'outils des brushes d'origine) reçoivent `tools/toolsnodraw`. Les nouveaux brushes sont sélectionnés, le prop est supprimé sauf si vous le gardez, le tout en une seule étape d'annulation. Une notification indique le nombre de brushes, de faces texturées et de faces nodraw, combien de brushes ne font qu'approcher le modèle, et combien de parties étaient trop petites ou trop plates pour devenir une brush.

Limites : 20000 triangles de rendu au plus pour reconstruire, et 4096 brushes au plus par modèle. Une carte Source entière compile au plus 8192 brushes (et 65536 faces de brushes), un modèle peut donc prendre la moitié de ce budget et pas plus : un modèle au-delà est refusé avec son vrai nombre de brushes, et la solution est de simplifier le modèle, de le convertir en plusieurs parties, ou de le garder en prop. Quand une conversion fait passer la carte au-dessus de 8192 brushes, un avertissement le dit.

## Astuces

- Un prop fait par Propper avec collision activée redonne exactement ses brushes d'origine avec **Automatique** ou **Modèle de collision** : le modèle de collision de Propper est fait de ces brushes.
- **Construire et enregistrer en contenu** embarque le modèle exporté et ses matériaux (voir [Construire et publier le contenu](build-content-release.md)). Un dossier extérieur au jeu est monté dans l’éditeur ; installez ou montez également ce contenu en jeu pour tester.
- Via MCP, `run_action brushes_to_prop` et l'outil `prop_to_brushes` font la même chose, et les options de LOD sont les paramètres `lab.model_lod.enabled`, `lab.model_lod.levels` et `lab.model_lod.reduction` ; `preview_prop_lods` donne l’aperçu des niveaux des brushes sélectionnés (voir la [référence des outils MCP](../../MCP.md), en anglais).

## FAQ

**La conversion écrase-t-elle les VMT source ?** Non. Les matériaux déjà en `VertexLitGeneric` sont réutilisés à leurs chemins d’origine par défaut ; leurs fichiers ne sont ni écrasés ni dupliqués dans le dossier exporté. Gardez leur contenu de jeu/addon disponible lors de l’installation du prop. Les matériaux convertis/cuits utilisent des VMT et VTF séparés sous `$cdmaterials`. Décochez la réutilisation pour tout copier. Les octets des VTF Source existants sont conservés, avec les mipmaps, l’alpha et les images d’animation. Les shaders de brushes sont adaptés à l’éclairage des modèles ; les matériaux de mélange des displacements sont cuits.

**« studiomdl est introuvable dans le dossier bin du jeu. »** Propper compile avec le studiomdl de Garry's Mod sauf si un autre compilateur de modèles est choisi dans **Paramètres > Compilation** : vérifiez le dossier du jeu dans **Paramètres > Jeu**. L'[import de modèles](model-import.md), lui, n'en a pas besoin.

**Le prop a compilé mais les brushes sont toujours là.** La console montre la sortie de studiomdl ; « Le modèle a compilé mais les brushes n'ont pas pu être remplacés » donne la raison.

**Unpropper répond « Aucune partie du modèle n'est assez grande pour faire une brush ».** Le modèle est fait de parties fines ou minuscules ; essayez un autre choix de **Forme depuis**.

**Est-ce que ça marche dans les lancements automatisés (`--script`) ?** Non : studiomdl écrit dans le jeu, donc les lancements automatisés ne compilent pas de modèles.

## Pages liées

- [Faire un prop avec Propper](../guides/make-a-prop-with-propper.md)
- [Import de modèles](model-import.md)
- [Navigateur de modèles](model-browser.md)
- [Outil displacement](displacement-tool.md)
- [Opérations sur les brushes](brush-operations.md)
- [Référence des paramètres](../reference/settings.md)

---
[Retour à l'index de la documentation](../README.md)
