[Documentation](../README.md) > Dépannage > Mémoire insuffisante | [English](../../en/troubleshooting/out-of-memory.md) | [Русский](../../ru/troubleshooting/out-of-memory.md) | [简体中文](../../zh/troubleshooting/out-of-memory.md)

# Mémoire insuffisante

Deux sortes de mémoire peuvent manquer : la mémoire de la carte graphique (VRAM), qui contient la géométrie, les textures, les modèles et les lightmaps des maps affichées, et la mémoire de l'ordinateur (RAM), qui contient les maps elles-mêmes, l'historique d'annulation et les listes de contenu. Hammer Pro surveille les deux et libère ce qu'il peut avant que quelque chose ne casse.

## Mémoire graphique (VRAM)

### Ce que Hammer Pro fait tout seul

Hammer Pro mesure la mémoire graphique qu'il utilise (Windows la donne pour le programme ; sur les autres systèmes, elle est estimée d'après ce que Hammer Pro a créé) et la compare à un **budget**. Toutes les demi-secondes :

| Utilisation du budget | Ce qui se passe |
|---|---|
| Moins de 85 % | Rien. Les maps des autres onglets restent sur la carte graphique, le changement d'onglet est donc instantané, tant qu'elles tiennent dans les trois quarts du budget avec la map affichée. |
| Plus de 85 % | Les maps gardées dans les autres onglets sont retirées de la carte graphique (elles se rechargent quand vous affichez leur onglet), les textures et modèles qu'aucune map ouverte n'utilise sont libérés, et l'aperçu de l'éclairage calculé est libéré quand aucune vue ne l'affiche (il est recalculé quand vous l'affichez). Cela se fait sans avertissement. |
| Au-delà du budget, ou après une erreur de mémoire insuffisante | Les textures sont rechargées à la moitié de leur taille, une étape toutes les 2 secondes, jusqu'à 256 pixels, et les miniatures des navigateurs sont libérées. |
| Moins de la moitié du budget pendant 20 secondes | Les textures reviennent à leur pleine taille, une étape à la fois. |

Le budget est un objectif que Hammer Pro tient de lui-même : le dépasser n'affiche jamais d'avertissement. L'avertissement **La mémoire graphique est presque pleine** n'apparaît que lorsque la carte graphique elle-même est presque pleine (plus de 95 % de ce que Windows donne au programme), et **La carte graphique n'a plus de mémoire** seulement quand Hammer Pro utilise plus que ce que la carte donne ou que le pilote a refusé une allocation. Sur une carte de 2 Go, le mode Faible garde un budget sous 1 Go, donc l'édition normale n'affiche jamais ces avertissements.

Quand la carte graphique refuse une allocation, Hammer Pro garde l'ancien tampon au lieu de dessiner avec un tampon cassé, libère de la mémoire, puis recharge la map sur la carte : la vue ne reste jamais vide ou cassée, elle montre seulement moins de détails un instant.

Les cartes d'ombres de l'aperçu **Éclairé** (soleil, lumière du ciel, lumières et `shadow_control`, souvent 100 à 300 Mo) sont libérées 8 secondes après qu'aucune vue ne les utilise plus, par exemple après être revenu en **Texturé** ; elles sont refaites la prochaine fois que vous affichez **Éclairé**. Les vues de même taille partagent une seule cible de multiéchantillonnage et un seul tampon de profondeur au lieu d'un chacune, et la mémoire graphique est prise au pilote par blocs de 16 Mo au plus, pour que la mémoire libérée par un mode soit rendue au lieu de rester réservée. Quand vous fermez une map, ou en ouvrez une autre dans son onglet, les textures et modèles qu'aucune map ouverte n'utilise plus sont libérés 3 secondes après la fin du chargement de la map suivante : fermer une grosse map rend sa mémoire graphique.

Quitter la vue joueur libère le monde compilé, ses lightmaps et son ciel. Relancer un calcul de l'éclairage remplace le précédent au lieu de s'y ajouter, et le résultat est envoyé à la carte graphique par morceaux de 32 Mo.

Avant tout cela, **Charger le détail des textures selon la distance** (`render.texture_streaming`, activé par défaut) garde les textures utilisées seulement loin de toutes les vues à une taille réduite qui rend pareil à cette distance, pour que les grandes maps demandent moins de mémoire graphique dès le départ. Au-delà d'un budget de confort (un huitième du budget des textures, entre 192 et 512 Mo), les textures sont gardées à la résolution à laquelle elles sont vues à l'écran, ce qui rend pareil ; les textures peuvent utiliser 60 % du budget, et si elles en demandent plus, les plus lointaines sont réduites d'un niveau de plus avant que les étapes ci-dessus ne baissent toutes les textures. Voir [Performances de l'éditeur](performance.md#détail-des-textures-selon-la-distance).

<a id="mode-de-memoire-graphique-faible"></a>
### Mode de mémoire graphique Faible

**Paramètres > Rendu > Mémoire graphique** (`render.graphics_memory`) choisit quelle part de la carte graphique Hammer Pro prévoit d'utiliser, et avec quelle prudence :

| Mode | Ce qu'il fait |
|---|---|
| **Auto** (par défaut) | Choisi d'après la carte graphique : **Faible** sur une puce graphique intégrée (qui partage la mémoire du système) et sur les cartes de moins de 3 Go, **Élevée** à partir de 12 Go, **Normale** sinon. |
| **Faible** | Un budget de la moitié de ce que Windows donne au programme, 1 Go au plus (384 Mo au moins quand la carte les a). Les textures sont limitées à 1024 pixels dès le départ, pas seulement quand la mémoire est pleine, et une texture qui dépasserait le budget est chargée plus petite au lieu d'être ajoutée. Les ombres du soleil font au plus 1024 pixels, celles des lumières 256 pixels avec au plus 4 lumières ombrées, l'anticrénelage multiéchantillon est coupé, la carte d'occultation de la lumière du ciel aussi, l'eau ne reflète que le monde, et les reflets des cubemaps se partagent 40 Mo au lieu de 160 Mo. L'aperçu calculé garde ses lightmaps sous 12 % du budget (moins de couches de lightmaps, des lightmaps plus grossières sur les grandes maps) et les envoie avec leur géométrie par étapes de quelques mégaoctets. Les caches de vignettes gardent 600 textures et 150 modèles au lieu de 3000 et 750, et les envois vers la carte attendent les précédents tous les 4 Mo au lieu de 16 Mo. |
| **Normale** | Le budget habituel : 90 % de ce que Windows donne, au plus 2 Go sur une puce graphique intégrée. |
| **Élevée** | 95 % de ce que Windows donne, sans la limite de 2 Go des puces graphiques intégrées. |

La ligne sous les réglages indique le mode utilisé. Un **Budget de mémoire graphique** en Mo remplace le budget du mode mais garde ses autres limites. Le mode de performance peut encore baisser la qualité ; le plus strict des deux s'applique.

Pour les tests, la variable d'environnement `HAMMERPRO_VRAM_BUDGET_MB` impose un budget en Mo (sous 3 Go, **Auto** choisit aussi **Faible**, comme sur une petite carte) et `HAMMERPRO_SIMULATE_LOW_VRAM=1` (ou une taille en Mo) fait voir à **Auto** une petite puce graphique intégrée. `get_gpu_memory` (MCP) renvoie `graphics_memory`, `mode`, `hardware`, `lightmap_layers_max` et `textures_loaded_smaller`, `card_mb` et `card_pressure` (le niveau que suivent les avertissements), et `allocations` : chaque allocation de mémoire graphique de Hammer Pro regroupée par nom et par catégorie (textures, modèles, géométrie, cibles de rendu, ombres, lightmaps, interface, transferts et autres), avec les blocs de mémoire pris au pilote, ainsi que `textures_by_format` et `process_ram_mb`.

### Le budget

**Paramètres > Rendu > Mémoire graphique** :

| Paramètre | Ce qu'il fait |
|---|---|
| **Budget de mémoire graphique** | Quantité de mémoire graphique que Hammer Pro peut utiliser. **Automatique** (0, par défaut) utilise 90 % de ce que Windows donne au programme, ou 3 Go (1,5 Go sur une puce graphique intégrée) quand le pilote ne le dit pas ; sur une puce graphique intégrée, qui utilise la mémoire du système, jamais plus de 2 Go. Indiquez une valeur en Mo pour laisser de la place au jeu ou à un autre programme lancé en même temps. Dans le mode **Faible**, Automatique vaut la moitié de ce que Windows donne, 1 Go au plus (voir plus haut). |
| **Garder les autres onglets sur la carte graphique** | Activé (par défaut) : le changement d'onglet est instantané tant qu'il y a de la place. Désactivé : seule la map affichée reste sur la carte graphique, les autres se rechargent quand vous les affichez. |
| **Libérer la mémoire graphique maintenant** | Libère tout de suite les maps des autres onglets, les textures et modèles inutilisés, et les miniatures. |

La ligne sous ces paramètres montre la mémoire utilisée et sa source (« mesurée par le pilote » ou « estimée »).

Les mêmes paramètres sont enregistrés sous `vram_budget_mb` et `keep_background_maps_on_gpu` dans la table `[render]` de `settings.toml`. Par MCP : `set_setting` avec `render.graphics_memory` ou `render.vram_budget_mb`, `get_gpu_memory` pour les mesures, `free_gpu_memory` pour libérer de la mémoire tout de suite. Les scripts peuvent afficher les mesures avec la commande `vram`.

### Quand l'avertissement revient sans cesse

- Fermez les onglets que vous n'utilisez pas : chaque map ouverte coûte de la mémoire graphique tant qu'elle est sur la carte.
- Désactivez **Garder les autres onglets sur la carte graphique**.
- Fermez le jeu ou les autres programmes 3D quand vous éditez une très grande map.
- Baissez le budget si un autre programme a besoin de la carte graphique en même temps.
- Un énorme dossier de contenu monté ne coûte pas de mémoire graphique en lui-même : seuls les textures et modèles des maps ouvertes sont chargés.

## Mémoire de l'ordinateur (RAM)

Hammer Pro garde une petite réserve de mémoire. Quand l'ordinateur n'a plus de mémoire, la réserve est rendue pour que Hammer Pro puisse continuer, vos maps modifiées sont sauvegardées tout de suite dans le dossier des sauvegardes automatiques, et un message vous demande de fermer d'autres programmes ou des onglets. La réserve est reprise 30 secondes plus tard s'il y a de la place.

Si une allocation échoue quand même (une seule demande plus grande que toute la mémoire libre), Hammer Pro écrit un rapport de plantage (« memory allocation of N bytes failed ») et, quand l'échec a eu lieu dans une tâche de fond, sauvegarde les maps modifiées avant de se fermer. Voir [Plantages et journaux](crashes-and-logs.md).

## Pages liées

- [Périphérique graphique perdu](graphics-device-lost.md)
- [Plantages et journaux](crashes-and-logs.md)
- [Performances de l'éditeur](performance.md)
- [Référence des paramètres](../reference/settings.md)

---
[Retour à l'index de la documentation](../README.md)
