# Formats de fichiers

## STL

### Détection

Formetric privilégie la structure binaire lorsque le compte de facettes du
header et la longueur du fichier concordent (`84 + 50 × nombre_de_triangles`).
Sinon, le fichier est traité comme ASCII lorsqu’il présente la grammaire STL
attendue (`solid`, `facet`, `outer loop`, trois `vertex`, `endloop`, `endfacet`).
Les noms d’extension acceptés sont `.stl`, sans distinction de casse.

### STL ASCII

Le lecteur traite les mots-clés sans tenir compte de la casse, lit trois
coordonnées pour chaque sommet et ignore la normale déclarée. Les normales sont
recalculées depuis les sommets. Une structure ou un nombre invalide retourne
une erreur descriptive.

### STL binaire

Le header de 80 octets est suivi d’un entier little-endian 32 bits et de
facettes de 50 octets : normale, trois sommets flottants little-endian et
attribut 16 bits. Les octets excédentaires sont signalés ; un fichier tronqué
est rejeté. Le compte est limité à deux millions de facettes.

### Nettoyage

Les triangles contenant une coordonnée non finie et ceux qui deviennent
dégénérés sont ignorés et comptés. Les sommets presque identiques sont soudés
selon `weld_rel` et l’échelle de la géométrie. La soudure peut modifier la
connectivité, notamment sur des pièces dont le jeu est inférieur à la tolérance.

## STEP / STP

### Portée

Le lecteur gère les fichiers STEP texte ISO 10303-21. Il sépare les instructions
en respectant les chaînes et commentaires, parse les références `#n`, listes,
réels, entiers, énumérations, chaînes et valeurs typées. Il accepte les appels
typiques des instances complexes dont les entités se suivent sans virgules.

### Données extraites

- Nom de fichier, date, auteurs, organisation et descriptions depuis l’en-tête.
- Schéma déclaré, avec étiquettes usuelles AP203, AP214 et AP242.
- Entités `PRODUCT`, comptes ciblés de solides/faces/arêtes/sommets et liens
  d’assemblage.
- `CARTESIAN_POINT` : tous les points comptent dans l’enveloppe ; au plus
  300 000 sont conservés pour l’affichage, sans limiter les bornes calculées.
- Certaines déclarations d’unité (`SI_UNIT`, `CONVERSION_BASED_UNIT`) et la
  tolérance `UNCERTAINTY_MEASURE_WITH_UNIT`.

Les entités non reconnues sont comptées lorsqu’elles sont analysées, mais ne
sont pas évaluées géométriquement. Le parseur n’exécute pas de surface de
révolution, spline, transformation, placement, assemblage ou B-rep. Le nuage
affiché et son enveloppe sont donc des informations structurelles, pas une
reconstruction de la pièce.

### Unités et sûreté des résultats

Les valeurs de coordonnées STEP sont interprétées selon l’unité reconnue et
restent étiquetées dans cette unité. Si l’unité est inconnue, l’application
affiche les unités du fichier et un avertissement. Les dimensions STEP sont
toujours notées comme approximation. Volume et surface sont indisponibles.

## Écriture STL

`write_binary_stl` sert aux modèles de démonstration et aux tests. Il recalcule
les normales et écrit des enregistrements binaires standards. Il ne constitue
pas un exporteur du modèle importé depuis l’interface.
