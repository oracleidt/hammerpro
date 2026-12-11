[Documentation](../README.md) > Compilateur > Ligne de commande | [English](../../en/compiler/command-line.md) | [Русский](../../ru/compiler/command-line.md) | [简体中文](../../zh/compiler/command-line.md)

# Ligne de commande du compilateur

Le compilateur fait partie de `hammerpro.exe`. `hammerpro --bspc` construit la géométrie, les portails, la recherche de fuites et la visibilité d'un VMF ; `hammerpro --rad` éclaire le BSP. Les deux reprennent les noms d'options de Valve (VBSP et VVIS pour `--bspc`, VRAD pour `--rad`), donc les scripts et les séquences de commandes de Hammer se transposent directement. Les autres arguments de `hammerpro.exe` sont dans la [référence de la ligne de commande](../reference/command-line.md).

## Utilisation

```
hammerpro --bspc [options] <map>
hammerpro --rad  [options] <map>
hammerpro --cubemaps [options] <map>
```

- `<map>` est le chemin de la map, avec ou sans extension. `--bspc` lit `<map>.vmf` ; `--rad` éclaire `<map>.bsp` sur place. La map vient en dernier (tout argument qui ne commence pas par `-` est la map).
- `hammerpro --cubemaps` construit seulement les cubemaps d'un `<map>.bsp` déjà éclairé (ce que lance **Construire les cubemaps à la compilation** après le `vrad.exe` de Valve) ; il prend les options `-final`, `-game`, `-gmod`, `-target`, `-insert_search_path` et les options de montage de `--rad`.
- La casse des options ne compte pas. Une option qui attend une valeur et n'en a pas, ou une valeur qui n'est pas un nombre, arrête tout avec `Error: ...` et le code de sortie 1.
- Chaque ligne de sortie est affichée sur la sortie standard et ajoutée à `<map>.log` à côté de la map (fins de ligne CRLF, comme les outils de Valve).
- Code de sortie 0 en cas de succès, 1 pour toute erreur (et pour une fuite avec `-leaktest`).

## Fichiers écrits

| Fichier | Par | Quand |
|---|---|---|
| `<map>.bsp` | `--bspc`, réécrit par `--rad` | toujours, sauf une fuite avec `-leaktest` |
| `<map>.prt` | `--bspc` | maps étanches seulement |
| `<map>.lin` | `--bspc` | chemin de fuite ; ou la ligne de vue avec `-trace` |
| `<map>.log` | les deux | ajouté à la suite |
| `materials/maps/<map>/...` dans le pakfile | `--bspc` | matériaux patchés et cubemaps provisoires (voir [Cubemaps](cubemaps.md)) |

## Options de `--bspc`

Géométrie et visibilité. Les valeurs par défaut sont celles de la ligne de commande seule ; l'éditeur ajoute les siennes (voir [Options de compilation](compile-options.md)).

| Option | Valeur | Effet | Par défaut |
|---|---|---|---|
| `-game`, `-vproject` | dossier | Dossier du jeu : matériaux, modèles, `lights.rad`, `detail.vbsp`, instances. | `garrysmod` de Garry's Mod |
| `-gmod` | dossier | Installation de Garry's Mod dont le contenu est monté. | l'installation détectée |
| `-target` | id de jeu | Le jeu de la map : son format BSP et ses limites (voir [Jeux cibles](target-games.md)). | Garry's Mod, ou le jeu de `-game` |
| `-insert_search_path` | dossier | Un autre dossier de jeu monté comme `-game` (répétable). | aucun |
| `-threads` | nombre | Threads de travail (1 ou plus). | tous les cœurs |
| `-low` | | Priorité basse. | désactivé |
| `-v`, `-verbose` | | Affiche les options. | désactivé |
| `-leaktest` | | Arrêt sur fuite : écrit `<map>.lin`, pas de BSP, code de sortie 1. | désactivé : une map qui fuit a quand même son BSP |
| `-vis` | | Visibilité complète. | désactivé : pas de visibilité |
| `-fastvis` | | Visibilité rapide et grossière. | désactivé |
| `-fast` | | Le `-fast` de VVIS : avec `-vis`, la visibilité rapide. | désactivé |
| `-forceskyvis`, `-skyvis` | | Visibilité aussi dans la skybox 3D. | désactivé |
| `-onlyents` | | Met à jour seulement les entités du `<map>.bsp` existant. | désactivé |
| `-onlyprops` | | Met à jour seulement les props statiques et de détail du BSP existant. | désactivé |
| `-nodetail` | | Retire les brushes `func_detail`. | désactivé |
| `-nowater` | | Retire les brushes d'eau. | désactivé |
| `-fulldetail` | | Les brushes de détail découpent la visibilité comme les structurelles. | désactivé |
| `-micro` | volume | Seuil de l'avertissement microbrush. | 1 |
| `-blocksize` | unités | 0 (aucun bloc) ou de 128 à 32768 ; une autre valeur est ignorée avec une note. | 1024 |
| `-luxelscale` | facteur | Multiplie chaque échelle de lightmap. | 1 |
| `-minluxelscale` | échelle | Plus petite échelle de lightmap (au moins 1). | 1 |
| `-defaultluxelsize` | échelle | Échelle des faces dont l'échelle de lightmap vaut 0 (1 ou plus). | 16 |
| `-maxlightmapdim` | luxels | Plus grande lightmap d'une face, de 1 à 125 (les autres jeux la limitent à 32, avec un avertissement). | 32 |
| `-bumpall` | | Lightmaps bumpées sur toutes les surfaces éclairées. | désactivé |
| `-lightifmissing` | | Lightmaps pour les matériaux manquants ou non éclairés. | désactivé |
| `-nodrawtriggers` | | Les faces des triggers ne sont pas dessinées. | désactivé |
| `-AllowDynamicPropsAsStatic` | | Garde les props statiques dont le modèle a un `prop_data`. | désactivé |
| `-replacematerials` | | Applique `cfg/materialsub.cfg` du jeu. | désactivé |
| `-keepstalezip` | | Garde les fichiers empaquetés dans le BSP précédent. | désactivé |
| `-autolightmapscale` | | Échelle de lightmap plus grossière sur les faces jamais vues de près, voir [Options de compilation](compile-options.md#optimisation). | désactivé |
| `-cleanpak` | | Retire les fichiers inutilisés du pakfile et le compresse en LZMA. | désactivé |
| `-autocubemaps` | | Dimensionne les cubemaps de taille par défaut selon la zone qu'ils reflètent et retire ceux qui ne servent pas. | désactivé |
| `-rtautocubemaps` | | Hammer Pro, écrit par les cubemaps automatiques du ray tracing : quand la map n'a pas d'`env_cubemap`, en place là où les surfaces réfléchissantes en ont besoin (tailles de l'analyse des cubemaps) dans la map compilée seulement, puis active `-autocubemaps`. Avec ses propres cubemaps, seulement `-autocubemaps`. | désactivé |
| `-parallaxcubemaps` | | Hammer Pro : cubemaps à correction de parallaxe. Chaque `env_cubemap` reçoit la boîte de sa pièce (clé `hp_pcbox`, ou la brush de son `parallaxobb`), ses faces réfléchissantes `LightmappedGeneric` du monde reçoivent un overlay de reflet projeté sur la boîte, dessiné par le shader intégré à la map (voir [Cubemaps](cubemaps.md#cubemaps-à-correction-de-parallaxe-dans-garrys-mod)). | désactivé |
| `-embed` | dossier | Empaquette un dossier entier dans le BSP (compilations complètes seulement, refusé avec `-onlyents`/`-onlyprops`). | aucun |
| `-dxlevel` | niveau | Retire les entités exclues par leur `mindxlevel`/`maxdxlevel`. | aucun |
| `-radius_override` | unités | Rayon de visibilité. | `farz` du brouillard, sinon aucun |
| `-nosort` | | Visibilité sans trier les portails. | désactivé |
| `-viscache` | dossier | Garde la visibilité dans ce dossier et la reprend quand une compilation suivante a les mêmes portails et options de visibilité (l'éditeur passe son cache des étapes). | aucun |
| `-trace` | cluster cluster | Écrit la ligne de vue entre deux clusters dans `<map>.lin`. | aucun |
| `-nomerge`, `-nosubdiv`, `-notjunc`, `-noprune` | | Options de débogage, voir [Options de compilation](compile-options.md). | désactivé |
| `-novirtualmesh` | | Collision des displacements en soupes de triangles. | désactivé |
| `-mergestaticprops` | | Combine les props statiques identiques proches en modèles statiques inclus, voir [Optimisation](compile-options.md#optimisation). | désactivé |
| `-autohints` | | Ajoute les brushes hint mesurés qui baissent les totaux de visibilité. | désactivé |
| `-autofade` | | Distances de fondu selon la taille des props sans fondu, props de détail aussi. | désactivé |
| `-autooccluders` | | func_occluder sur les grands murs qui cachent beaucoup de props. | désactivé |
| `-modelcompiler` | fichier | Compilateur de modèles utilisé par `-mergestaticprops` (l'éditeur passe son réglage Compilateur de modèles). | studiomdl du jeu |
| `-modelcompilerargs` | texte | Arguments en plus de ce compilateur de modèles. | aucun |
| `-propdebug` | | Rapport des props dont le modèle pose problème. | désactivé |
| `-cullverts`, `-culltjunc`, `-cullbrushes` | | Optimisation : moins de sommets, moins de sommets de jonction en T, moins de brushes, même rendu, voir [Options de compilation](compile-options.md). | désactivé |
| `-noaddons` | | Pas d'addons en dossier. | addons montés |
| `-wsaddons` | | Aussi les objets du Workshop abonnés. | désactivé |
| `-nowsaddons` | | Ni addons en dossier ni objets du Workshop. | désactivé |
| `-serveraddons` | | Aussi le contenu téléchargé depuis les serveurs. | désactivé |
| `-mount_appid` | AppID[,AppID] | Monte aussi des jeux Steam installés par AppID (répétable, `-mount_appid 240,440`), trouvés par les bibliothèques Steam comme **Paramètres > Jeu > Jeux Steam par AppID**. | aucun |

Acceptées par compatibilité, sans effet : `-novconfig`, `-allowdebug`, `-steam`, `-verboseentities`, `-tmpout`, `-tmpin`.

Options de Valve connues que ce compilateur ne fait pas (un avertissement, la compilation continue) : `-glview`, `-nocsg`, `-noshare`, `-noweld`, `-noopt`, `-nomergewater`, `-snapaxial`, `-dumpcollide`, `-dumpstaticprop`, `-dumpstaticprops`, `-allowdetailcracks`, `-notjuncsdetail`, `-xbox`, `-fullminidumps`, `-block` (2 valeurs), `-blocks` (4 valeurs), et toutes les options `-mpi...`. Toute autre option inconnue donne `Warning: VBSP: Unknown option "..." (ignored)`.

Sans contenu de jeu (Garry's Mod introuvable et pas de `-game`), les matériaux sont devinés d'après leur nom et le journal le signale.

## Options de `--rad`

Éclairage. Sans option de plage, `--rad` ne calcule que le LDR.

| Option | Valeur | Effet | Par défaut |
|---|---|---|---|
| `-ldr` / `-hdr` / `-both` | | Plages dynamiques à calculer. | LDR |
| `-game` | dossier | Dossier du jeu : `lights.rad`, matériaux et modèles. | `garrysmod` de l'installation |
| `-gmod` | dossier | Installation de Garry's Mod. | l'installation détectée |
| `-target` | id de jeu | Le jeu de la map (ses limites et son contenu). | Garry's Mod |
| `-insert_search_path` | dossier | D'autres dossiers de jeu pour les modèles. | aucun |
| `-threads` | nombre | Threads de travail. | tous les cœurs |
| `-low` | | Priorité basse. | désactivé |
| `-fast` | | Qualité brouillon : peu de rayons, pas d'éclairage par sommet des props, pas de découpage des lumières de texture. | désactivé |
| `-final` | | Qualité finale (plus de rayons du ciel et indirects, rayons des props multipliés par 4). | désactivé |
| `-bounce` | nombre | Rebonds au maximum. | 100 |
| `-noextra` | | Pas de suréchantillonnage. | désactivé |
| `-extrasky` | facteur | Plus de rayons du ciel et indirects (lightmaps et props). | aucun |
| `-smooth` | degrés | Angle de lissage. | 45 |
| `-softsun` | degrés | Largeur du soleil pour des ombres plus douces. | 0 |
| `-luxeldensity` | facteur | Lightmaps plus grossières, seules les valeurs sous 1 comptent (les autres donnent un avertissement). | 1 |
| `-noskyboxrecurse` | | Ni ombre ni lumière à travers la skybox 3D. | désactivé |
| `-fastambient` | | Ambiance des props plus rapide. | désactivé |
| `-centersamples` | | Accepté (toujours fait). | |
| `-lights` | fichier | Fichier de lumières de texture en plus. | aucun |
| `-chop` / `-maxchop` / `-dispchop` | luxels | Tailles des morceaux de lumière de texture, au moins 1. `-dispchop` règle aussi la taille des patchs de rebond des displacements. | 4 / 4 / 8 |
| `-StaticPropLighting` | | Éclairage par sommet des props statiques. | désactivé |
| `-StaticPropPolys` | | Ombres des props avec leurs triangles affichés. | désactivé |
| `-textureshadows` | | Ombres des props à transparence (avec `-StaticPropPolys`). | désactivé |
| `-nossprops` | | Pas d'ombre d'un prop sur lui-même. | désactivé |
| `-staticpropsamplescale` | facteur | Plus ou moins de rayons pour les props (plus que 0). | 1 |
| `-StaticPropNormals` | | Débogage : les props montrent leurs normales. | désactivé |
| `-nostaticpropshadows` | | Hammer Pro : aucune ombre de prop statique. | désactivé |
| `-buildcubemaps` | | Hammer Pro : construit les cubemaps à la fin de l'éclairage : chaque `env_cubemap` et la cubemap par défaut rendues à partir de la map éclairée dans le pakfile, comme `buildcubemaps`. Marche avec l'éclairage classique et ray tracé. | Final, ray tracing Final et Optimal |
| `-nobuildcubemaps` | | Hammer Pro : ne construit pas les cubemaps (substituts jusqu'à `buildcubemaps`). | |
| `-nodispshadows` | | Hammer Pro : aucune ombre de displacement. | désactivé |
| `-nostylebounce` | | Hammer Pro : les lumières nommées (commutables) ne rebondissent pas, comme dans VRAD. | désactivé |
| `-raytracing` | qualité (facultatif) | Hammer Pro : calcule l'éclairage avec le path tracer (GPU, CPU à défaut) au lieu de la radiosité. Le mot facultatif est `draft`, `normal`, `final` ou `optimal`. Toute option `-rt` ci-dessous l'active aussi. Voir [Ray tracing](compile-options.md#ray-tracing). | désactivé |
| `-rtquality` | `draft`, `normal`, `final`, `optimal` | Niveau de qualité du ray tracing. | `normal` |
| `-rtdevice` | `auto`, `gpu`, `cpu` | Où tourne le path tracer. `auto` utilise le GPU s'il y en a un. | `auto` |
| `-rtseed` | nombre | Graine aléatoire : la même graine et les mêmes réglages donnent les mêmes lightmaps. | 0 |
| `-rtsamples` | 1 à 65536 | Nombre minimal d'échantillons par luxel. | 16, 64, 256 (draft, normal, final) |
| `-rtmaxsamples` | 1 à 65536 | Nombre maximal d'échantillons par luxel, là où le bruit reste fort. | 64, 256, 1024 |
| `-rtbounces` | 0 à 64 | Nombre maximal de rebonds de la lumière. | 3, 6, 12 |
| `-rtthreshold` | 0 à 1 | Échantillonnage adaptatif : niveau de bruit sous lequel un luxel s'arrête. | 0.08, 0.04, 0.02 |
| `-rtlightsize` | 0 à 64 | Échelle de la taille des lumières (ombres douces ; 0 : nettes). | 1 |
| `-rtsunangle` | 0 à 45 degrés | Taille angulaire du soleil. | la `light_environment` |
| `-rtluxels` | 1 à 4 | Détail des lightmaps du calcul en ray tracing (luxels par côté de face multipliés, dans la limite du moteur et un budget de 32 Mo par passe). | 1, 1, 2 |
| `-rtlook` | `classic`, `cinematic`, `auto` | Rendu de l'éclairage en ray tracing : décroissance réglée comme VRAD, ou flaques de lumière physiques, plafonniers, rebonds plus colorés et ombres de contact. | cinématique en Final et Optimal |
| `-rtskysamples` | 1 à 64 | Échantillons du ciel par rebond. | 1, 1, 2 |
| `-rtdenoise` | 0 à 4 | Force du débruiteur qui respecte les contours, 0 le désactive. | 1 |
| `-rtsupersample` | 1 à 8 | Points d'échantillonnage par côté de luxel. | 2, 3, 4 |
| `-rtnobump` | | Pas de lightmaps bumpées sur les surfaces avec normal map. | bumpées |
| `-rtpropsamples` | 1 à 4096 | Rayons par sommet pour l'éclairage par sommet des props statiques. | selon la qualité |
| `-rtchunk` | luxels | Luxels par lot GPU ; 0 est automatique. | automatique |
| `-rtlang` | `en`, `fr`, `ru` | Langue des messages du ray tracing dans le journal. L'éditeur passe sa propre langue. | `en` |
| `-rtgpushare` | `auto`, 0.1 à 1 | Part de la carte graphique que garde l'aperçu en ray tracing de l'éditeur ; une compilation l'ignore et utilise toute la carte graphique. | `auto` (0.6) |
| `-rtnoao` / `-rtao` | | Ray tracing : occlusion ambiante précalculée désactivée / activée (ombres de contact dans les coins, sous et à la base des props statiques, aussi dans l'éclairage par sommet des props). | activée |
| `-rtaostrength` | 0 à 1 | Force de l'occlusion ambiante. | 0.5 |
| `-rtaoradius` | 4 à 1024 unités | Rayon de l'occlusion ambiante. | 48 |
| `-rtnoshafts` / `-rtshafts` | | Rayons de lumière désactivés / activés : faisceaux additifs d'aspect volumétrique là où le soleil et les cônes de spots puissants passent par les fenêtres, portes et trous (sans collision ni ombre, ils s'estompent avec la distance et l'angle de vue). Désactivés par défaut depuis 2.3.0 : les couches des faisceaux pouvaient montrer des bandes droites à travers les ouvertures rondes. | Rayons de lumière désactivés / activés : faisceaux de lumière volumétrique précalculés à travers les ouvertures encadrées et sous les cônes de spots puissants, coupés par la géométrie (sans collision ni ombre).
| `-rtshaftintensity` | 0 à 8 | Luminosité des rayons. | 1 |
| `-rtshaftlength` | 0.1 à 8 | Multiplicateur de longueur des rayons. | 1 |
| `-rtshaftsoftness` | 0 à 4 | Douceur des bords des rayons. | 1 |
| `-rtshaftwhite` | | Rayons blancs au lieu de la couleur de leur lumière. | couleur de la lumière |
| `-rtshaftsource` | `sun`, `sun_and_spots` | Lumières qui font des rayons. | `sun_and_spots` |
| `-rtshaftdust` | | Poussières dans les rayons. | Poussière dans les faisceaux (une densité plus granuleuse).
| `-rtglow` | | Halos lumineux autour des lumières puissantes. | désactivé |
| `-rtglowintensity` | 0 à 8 | Luminosité des halos. | 1 |
| `-rtnocubemaps` | | Pas de placement automatique des cubemaps (fait seulement quand la map n'a pas d'`env_cubemap`). | placés |
| `-rtreflections` | | Comme `-buildcubemaps` (gardé pour les anciens scripts). | Final et Optimal |
| `-rtnoreflections` | | Comme `-nobuildcubemaps`. | |
| `-rtnotonemap` | | Pas d'`env_tonemap_controller` automatique (ajouté seulement quand la map n'en a pas). | ajouté |
| `-rtcolorcorrection` | | Correction colorimétrique automatique discrète. | désactivé |
| `-ao` / `-ambientocclusion` | | Occlusion ambiante précalculée, comme dans VRAD++ (`-ao 0`, `-noao` : désactivée). Voir [Occlusion ambiante](compile-options.md#ambient-occlusion). | désactivé |
| `-aoradius` | unités | Rayon de l'occlusion ambiante (divisé par l'échelle du `sky_camera` dans la skybox 3D). | 32 |
| `-aoscale` | 0 à 1 | Force de l'occlusion ambiante (`-aostrength` est lue pareil). | 0,5 |
| `-aofacesamples` | rayons | Rayons d'occlusion ambiante par luxel (`-aosamples` est lue pareil). | 32, 16 avec `-fast`, 64 avec `-final` |
| `-aopropsamples` | rayons | Rayons d'occlusion ambiante par sommet de prop statique (avec `-StaticPropLighting`). | 32, 16 avec `-fast`, 64 avec `-final` |
| `-aodebug` | | Les lightmaps ne montrent que le terme d'occlusion ambiante. Active `-ao`. | désactivé |
| `-noaddons`, `-wsaddons`, `-nowsaddons`, `-serveraddons`, `-mount_appid` | | Contenu monté pour les modèles, comme `--bspc`. | addons et objets du Workshop montés |
| `-radius_override` | unités | Accepté et ignoré (une option de VVIS souvent passée à tous les outils). | |

Toute autre option donne `Warning: option ... is not supported by this lighting compiler: ignored` ; les options connues de VRAD qui prennent une valeur (`-vproject`, `-sunsamplesarealight`, `-leafambientsamplereduction`, `-maxdispsamplesize`, `-disppatchradius`, `-mpi_workercount`, `-dumptrace`) sautent aussi leur valeur.

Les fichiers de lumières de texture sont lus dans cet ordre : `lights.rad` du jeu (le dossier du jeu, puis les dossiers de l'installation de Garry's Mod, ses dossiers `bin` en dernier), le fichier de `-lights`, le fichier désigné par la clé worldspawn `_lightsrad`, puis `<map>.rad` à côté de la map.

Pendant l'éclairage, `--rad` annonce ses étapes (`Lighting stages: direct lighting, bounce rays, bounced light, leaf ambient, static props, writing`), puis rend compte de chaque étape qui dure plus d'une seconde :

```
Lighting 41%: direct lighting 60% (stage 2 of 7), 27 s elapsed, about 17 s left
```

Le premier pourcentage est celui de tout l'éclairage, le second celui de l'étape. Une ligne arrive tous les 5 %, tous les 1 % quand une étape est lente (au plus une telle ligne toutes les 10 secondes) et au moins toutes les 30 secondes, et les pourcentages ne reculent jamais : une étape en ray tracing qui prend plus d'échantillons là où la lumière est bruitée répartit ses tours supplémentaires sur le reste de la barre. Une étape qui n'a pas avancé depuis une minute écrit `Warning: the lighting stage "..." has not advanced for ...` avec ce qui rend cette étape lente, et une étape qui dure plus de dix minutes écrit `Warning: the lighting stage "..." has run for ...`. L'éditeur lit ces lignes pour sa barre de progression. À la fin, `--rad` indique où est passé le temps, en secondes réelles (une phase qui n'a pas tourné affiche 0.00 s) :

```
Light phase times: setup 0.15 s, faces 0.63 s, static prop models 0.41 s, shadow tree 1.56 s, surface tree 0.19 s, blocker tree 0.04 s, direct light 13.50 s, displacement blend 1.24 s, displacement bounce blend 1.00 s, bounce rays 3.23 s, bounce passes 3.02 s, seams 0.31 s, leaf ambient 0.45 s, write 0.77 s
```

`direct light` comprend les lumières, le soleil et le ciel, `ambient occlusion` l'occlusion ambiante précalculée (avec `-ao`), `static prop models` la lecture des modèles des props (seuls les modèles des props qui projettent une ombre ou reçoivent l'éclairage par sommet sont lus), `seams` le raccord des luxels partagés par des faces voisines ; `light probes` et `detail props` apparaissent quand ils tournent. Les problèmes trouvés par la vérification finale qui étaient déjà dans le BSP avant l'éclairage (une map compilée par d'autres outils) sont des avertissements ; seuls les nouveaux empêchent l'écriture.

## Exemples

Un test rapide d'une map Garry's Mod :

```
hammerpro --bspc -fastvis -leaktest -game "D:\Steam\steamapps\common\GarrysMod\garrysmod" C:\maps\gm_test
hammerpro --rad -ldr -fast -bounce 1 C:\maps\gm_test
```

Une version finale :

```
hammerpro --bspc -vis -leaktest C:\maps\gm_test.vmf
hammerpro --rad -both -final -StaticPropLighting C:\maps\gm_test
```

La même map pour Team Fortress 2 :

```
hammerpro --bspc -target tf -vis C:\maps\ctf_test
hammerpro --rad -target tf -both C:\maps\ctf_test
```

Seules les entités ont changé :

```
hammerpro --bspc -onlyents C:\maps\gm_test
```

## FAQ

**Ma map n'a pas de visibilité après `hammerpro --bspc`.** La ligne de commande ne calcule la visibilité qu'avec `-vis` ou `-fastvis` (il n'y a pas d'étape VVIS séparée).

**Puis-je garder mon ancien fichier batch VBSP/VVIS/VRAD ?** Remplacez `vbsp.exe` par `hammerpro --bspc`, supprimez la ligne de `vvis.exe` et ajoutez `-vis` (ou `-fastvis`) à la ligne `--bspc`, remplacez `vrad.exe` par `hammerpro --rad`.

**Où est le journal de compilation ?** `<map>.log` à côté de la map, complété à chaque lancement.

## Pages liées
- [Options de compilation](compile-options.md)
- [Référence de la ligne de commande](../reference/command-line.md)
- [Jeux cibles](target-games.md)
- [Vue d'ensemble du compilateur](overview.md)

---
[Retour à l'index de la documentation](../README.md)
