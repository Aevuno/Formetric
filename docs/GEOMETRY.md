# Géométrie, conventions et mesures

## Repère et dimensions

Les coordonnées du fichier sont conservées dans leur repère cartésien. Les
dimensions sont les différences entre les maxima et minima par axe :

```text
Lx = max(x) - min(x)
Ly = max(y) - min(y)
Lz = max(z) - min(z)
```

L’interface les nomme longueur (X), largeur (Y) et hauteur (Z). Cette boîte est
alignée avec les axes du fichier et peut être plus grande qu’une boîte orientée
au plus près du modèle. La mesure est exacte pour l’ensemble de sommets chargé,
pas nécessairement pour la surface CAO lisse d’origine.

## Représentation du maillage

`Mesh` stocke une liste de positions `[f32; 3]` et des triangles `[u32; 3]`.
Le parsing STL produit d’abord une soupe de triangles indépendante ; la
construction indexée soude les positions qui tombent dans la même cellule de
tolérance. Le défaut d’import est relatif au diamètre du modèle. Les positions
fusionnées partagent un index, ce qui permet de construire les arêtes et les
composantes.

Les triangles sont rejetés s’ils deviennent dégénérés après soudure ou si
l’aire calculée est pratiquement nulle. Les parsers STL ignorent également les
coordonnées NaN ou infinies et émettent un avertissement. La soudure est une
quantification de grille, pas un solveur de proximité géométrique ni une
réparation topologique complète.

## Surface

Pour chaque triangle `(a,b,c)`, l’aire vaut :

```text
A = 1/2 × ||(b-a) × (c-a)||
```

La surface affichée est la somme de toutes les facettes. Les doublons et
recouvrements présents dans le fichier peuvent donc contribuer plusieurs fois.
Le statut signifie « exacte pour ce maillage triangulé », pas « exacte pour
une surface CAO qui aurait été approximée lors de la tessellation ».

## Volume

Le volume orienté est calculé par le théorème de la divergence sous forme de
somme de tétraèdres :

```text
V = |Σ a · (b × c)| / 6
```

Les coordonnées sont d’abord translatées autour de l’origine locale de la
boîte englobante, afin de limiter les pertes de précision pour un modèle placé
loin de l’origine globale. L’accumulateur est en `f64` alors que les sommets STL
sont stockés en `f32`.

Formetric publie ce volume uniquement si chaque arête est partagée par deux
faces et si les orientations des faces sont cohérentes. Les maillages ouverts,
non-manifold ou incohérents reçoivent **Indisponible**. Le logiciel ne bouche
pas de trous, ne résout pas les auto-intersections et ne devine pas de volume
sur un maillage incomplet.

## Topologie

Pour chaque paire d’indices d’arête, le moteur compte les faces incidentes :

- une face : arête frontière / ouverture ;
- deux faces : arête manifold, avec contrôle du sens de parcours ;
- plus de deux faces : arête non-manifold.

Les composantes sont calculées par union-find sur les sommets reliés par les
triangles. Deux surfaces qui se touchent seulement par proximité ne sont pas
connectées, sauf si la tolérance de soudure les fusionne. Une auto-intersection
au milieu de faces n’est pas détectée par ce graphe d’arêtes.

## Décimation pour l’affichage

`decimate()` regroupe les sommets par cellules spatiales, remappe les triangles
vers les sommets groupés et supprime les triangles dégénérés créés par la
fusion. L’ordre de création des sommets et leurs indices sont conservés ; un
test vérifie que chaque index correspond au centroïde attendu de sa cellule.
La résolution est ajustée pour tenter de respecter le budget d’affichage.

La géométrie décimée n’est jamais donnée à l’analyse. Elle ne sert qu’à rendre
le viewport plus fluide. Si un modèle dépasse toujours le budget parce que la
résolution minimale ne réduit pas suffisamment sa géométrie, la meilleure
simplification obtenue peut rester au-dessus du budget.

## Unités

Les valeurs sont conservées dans les unités du fichier, puis formatées avec
l’unité sélectionnée ou extraite. Pour STL, le format ne déclare pas d’unité :
l’unité de réglage est donc une hypothèse. Pour STEP, les unités reconnues
incluent les mètres SI avec préfixes courants, les pouces et les unités
inconnues. L’unité inconnue est explicitement étiquetée `u`.

Les fonctions d’affichage proposent aussi des équivalences lisibles en unités
millimétriques lorsque la conversion est connue ; la valeur principale reste
exprimée dans l’unité du modèle.

## Statuts de fiabilité

- **Exacte :** calcul exact pour la géométrie effectivement stockée et selon
  l’hypothèse explicitée (unité, maillage triangulé).
- **Approximation :** enveloppe STEP dérivée de points de contrôle ou autre
  résultat explicitement incomplet.
- **Indisponible :** aucune valeur n’est publiée lorsque l’algorithme ne peut
  pas la justifier.

La fiabilité globale (`High`, `Medium`, `Low`) résume la qualité topologique.
Elle ne remplace pas le statut et la note propres à chaque mesure.
