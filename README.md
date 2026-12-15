# Formetric

**Inspecter. Mesurer. Comprendre.** Formetric est une application de bureau
Windows écrite en Rust pour ouvrir des modèles STL et STEP, explorer leur
géométrie et présenter leurs mesures avec une indication claire de fiabilité.

Le projet sépare le moteur géométrique de l’interface. Le moteur peut ainsi
être testé sans fenêtre graphique ; l’application fournit import, visualisation,
analyse, historique et exports.

> **Limite STEP :** Formetric lit la structure ISO 10303-21 et extrait les
> points cartésiens déclarés. Cette version ne reconstruit pas les surfaces
> B-rep ; elle ne prétend donc pas calculer volume ou surface STEP.

## Sommaire

- [Démarrer](#démarrer)
- [Fonctionnalités](#fonctionnalités)
- [Comment lire les mesures](#comment-lire-les-mesures)
- [Formats pris en charge](#formats-pris-en-charge)
- [Architecture](#architecture)
- [Compiler, tester et distribuer](#compiler-tester-et-distribuer)
- [Données et confidentialité](#données-et-confidentialité)
- [Limites connues](#limites-connues)
- [Documentation complémentaire](#documentation-complémentaire)
- [Licence](#licence)

## Démarrer

### Windows 11 — installateur et version portable

La Phase 1 produit deux paquets Windows x64 : `Formetric-Setup-x64.exe` et
`Formetric-Portable-x64.zip`. Les derniers artefacts sont téléchargeables dans
l’exécution CI de la branche de Phase 1 ; ils seront joints à une Release après
publication de la préversion. **Aucune Release stable n’est publiée par cette
phase.** Pour installer un paquet téléchargé,
consulte [INSTALLATION.md](docs/INSTALLATION.md), qui décrit aussi les limites
de la préversion et les sommes SHA-256.

### Depuis les sources

1. Installe Rust stable depuis [rustup.rs](https://rustup.rs).
2. Clone le dépôt et ouvre un terminal dans son dossier.
3. Lance `lancer_windows.bat`, ou exécute :

   ```powershell
   cargo run --release -p formetric
   ```

4. Sur l’accueil, clique sur **Essayer la démo**, ou importe
   `exemples/cube_20mm.stl`.

La première compilation télécharge et compile les dépendances Rust, ce qui peut
prendre quelques minutes. Un pilote graphique Windows compatible OpenGL est
nécessaire au backend eframe/glow.

### Construire les paquets

Sur Windows x64 avec Rust stable et NSIS disponible (cargo-packager installe son
outillage de packaging au besoin), lance `installer_windows.bat`. Il construit
l’application, l’installateur NSIS, le ZIP portable et les sommes de contrôle.
Les sorties vont dans `dist/` et ne sont pas suivies par Git.

Pour compiler uniquement l’exécutable : `compiler_windows.bat`, ou
`cargo build --release --locked -p formetric`. Le binaire est
`target/release/formetric.exe`; le script le copie dans `dist/Formetric.exe`.

## Fonctionnalités

### Import

- Ouvrir un fichier avec le dialogue Windows ou le déposer dans la zone de dépôt.
- Importer `.stl`, `.step` et `.stp`.
- Voir la progression, annuler un import, consulter les erreurs et avertissements.
- Charger les démonstrations d’engrenage et d’équerre générées par le moteur.
- Limites d’import : 512 Mio par fichier et 2 millions de triangles STL.

### Visualisation

- Rotation orbitale, zoom molette, panoramique au clic droit ou avec Maj-glisser.
- Recadrage sur le modèle, caméra réinitialisée et vues Iso, Face, Dessus, Droite.
- Rendus Solide, Arêtes, Filaire et Rayons X.
- Grille, axes, cotes, rotation automatique et réglages d’éclairage.
- Export SVG de la vue courante.

Pour garder une interaction fluide, l’affichage peut réduire le maillage selon
le budget sélectionné. Les analyses utilisent toujours le maillage complet.

### Analyse et exports

- Boîte englobante sur X, Y, Z ; dimensions nommées longueur, largeur, hauteur.
- Surface facettée, volume signé si le maillage est fermé et orienté de manière
  cohérente, nombre de composantes, triangles, sommets et arêtes problématiques.
- Résultat STEP avec unités, schéma, produits et comptages topologiques extraits.
- Export du rapport en Markdown ou JSON et copie du résumé.

### Historique et paramètres

- Historique local consultable, recherchable, triable et réouvrable.
- Suppression d’une entrée avec possibilité d’annuler ; effacement global avec
  confirmation.
- Unité supposée pour les STL, budget d’affichage, animations, rotation auto et
  options avancées de soudure des sommets.

## Comment lire les mesures

Chaque mesure porte l’un de ces statuts :

| Statut | Interprétation |
|---|---|
| **Exacte** | Calculée directement sur la géométrie disponible, selon le modèle de mesure indiqué. |
| **Approximation** | Déduite de données incomplètes ou de points de contrôle susceptibles de dépasser la surface réelle. |
| **Indisponible** | Les données ne permettent pas de publier une mesure fiable. |

### Mesures STL

- **Dimensions :** étendue de la boîte englobante selon X, Y et Z. Ce sont les
  dimensions de l’enveloppe alignée sur les axes du fichier, pas une boîte
  minimale orientée.
- **Surface :** somme des aires des triangles du maillage importé.
- **Volume :** somme des tétraèdres signés par rapport à une origine locale,
  publiée seulement si les arêtes indiquent un maillage fermé, sans arête
  non-manifold et avec une orientation cohérente.
- **Pièces :** composantes connexes du graphe des sommets et triangles.

La valeur déclarée comme exacte décrit la géométrie triangulée présente dans le
fichier. Pour un maillage grossier, elle peut différer de la pièce CAO lisse
dont il provient.

Le format STL ne stocke pas d’unité. L’application applique l’unité supposée
configurée (millimètre par défaut) ; elle l’affiche comme hypothèse.

### Mesures STEP

Le parseur lit l’en-tête, le schéma (notamment AP203/AP214/AP242), certaines
unités SI et pouces, les produits, plusieurs entités topologiques et les
`CARTESIAN_POINT`. L’enveloppe calculée depuis tous les points est affichée
comme approximation. Les points de contrôle d’une surface ou d’une courbe ne
sont pas nécessairement des points de la surface finale.

La reconstruction B-rep n’est pas incluse. En conséquence, Formetric n’affiche
pas de volume ni de surface calculés à partir d’un STEP.

## Formats pris en charge

| Format | Lecture | Géométrie exploitable | Mesures |
|---|---|---|---|
| STL ASCII | Facettes, coordonnées, en-tête | Maillage triangulé complet | Dimensions, surface, topologie ; volume si fermeture et orientation valides |
| STL binaire | Compte de triangles et enregistrements de 50 octets | Maillage triangulé complet | Identique au STL ASCII |
| STEP / STP | Structure ISO 10303-21, entités, unités et points | Nuage de points extrait, pas de B-rep | Enveloppe approximative ; surface et volume indisponibles |

Les normales stockées dans le STL sont recalculées depuis les sommets. Les
facettes non finies et dégénérées sont écartées avec avertissement. Les sommets
quasi identiques sont soudés selon une tolérance relative réglable.

## Architecture

```text
crates/
├── formetric-core/       moteur métier sans dépendance graphique
│   ├── formats/stl.rs    parseur STL ASCII/binaire et écrivain de démo
│   ├── formats/step.rs   tokenizer et extraction STEP V1
│   ├── mesh.rs           soudure, adjacence, composantes, décimation d’affichage
│   ├── analysis.rs       dimensions, surface, volume, statuts de fiabilité
│   ├── model.rs          pipeline commun de chargement et analyse
│   ├── history.rs        historique local JSON
│   ├── settings.rs       préférences locales JSON
│   ├── report.rs         rapports Markdown, JSON et résumé
│   └── demo.rs           modèles de démonstration
└── formetric/            exécutable eframe/egui
    ├── app.rs            état applicatif, navigation et import asynchrone
    ├── viewport/         caméra, projection, rendu logiciel et export SVG
    ├── views/            accueil, import, viewer, analyse, historique, réglages
    ├── widgets.rs        composants visuels réutilisables
    ├── theme.rs          palette sombre et styles
    └── icons.rs          icônes vectorielles dessinées avec egui
```

Le flux d’import passe par `formetric_core::model::load` : contrôle de taille,
lecture, parsing, construction de géométrie, analyse et progression. L’interface
lance ce travail en tâche asynchrone et reçoit les états via des canaux. Le
rendu 3D projette les triangles en perspective, coupe au plan proche, trie les
primitives en profondeur et les dessine dans le painter egui. Ce rendu logiciel
évite un moteur CAO embarqué mais peut produire des artefacts de tri sur des
géométries très imbriquées.

## Compiler, tester et distribuer

### Prérequis

- Rust stable et Cargo.
- Windows 11 x64 pour l’application de bureau et le dialogue natif testés.
- OpenGL fourni par le pilote graphique.

### Commandes de développement

```powershell
cargo fmt --all -- --check
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo build --release -p formetric
```

La suite comprend des tests unitaires du moteur et du viewport, plus des tests
d’intégration sur STL, STEP, analyses, historique, rapports et décimation. Le
workflow GitHub Actions exécute ces vérifications sur Windows à chaque push et
pull request.

### Arborescence du dépôt

- `exemples/cube_20mm.stl` : fichier de contrôle simple.
- `docs/` : architecture, géométrie, formats, validation, audit et contribution.
- `.github/workflows/ci.yml` : vérifications automatiques Windows.
- `lancer_windows.bat` : compilation Release puis lancement.
- `compiler_windows.bat` : compilation et copie dans `dist/`.

## Données et confidentialité

Les fichiers importés sont lus localement et ne sont pas envoyés par Formetric.
L’historique et les réglages sont écrits en JSON dans le dossier utilisateur :

- Windows : `%LOCALAPPDATA%\Formetric`
- macOS : `~/Library/Application Support/Formetric`
- Linux : `$XDG_DATA_HOME/Formetric`, ou `~/.local/share/Formetric`

L’historique stocke les chemins source, les informations de fichier et un résumé
des mesures ; il ne copie pas le modèle importé. Le déplacer ou le supprimer
peut rendre une entrée impossible à rouvrir.

## Limites connues

- Pas de reconstruction B-rep, maillage STEP, volume STEP ou surface STEP.
- Les unités STL sont supposées par l’utilisateur.
- L’enveloppe STEP par points de contrôle peut surestimer les dimensions.
- Le volume STL n’est publié que si la topologie est fermée et l’orientation
  cohérente ; les auto-intersections géométriques ne sont pas résolues.
- Le calcul des composantes repose sur la connectivité du maillage ; il ne
  fusionne pas des pièces simplement proches sans sommets partagés après soudure.
- Le tri par peintre du rendu peut mal ordonner des faces qui s’interpénètrent.
- La simplification est destinée à l’affichage uniquement.
- Windows est la plateforme de livraison ; le cœur ne dépend pas de l’interface
  et reste séparé pour faciliter d’autres frontends.

## Documentation complémentaire

- [Architecture et responsabilités des modules](docs/ARCHITECTURE.md)
- [Mesures, conventions numériques et maillages](docs/GEOMETRY.md)
- [Détails des parseurs STL et STEP](docs/FORMATS.md)
- [Tests et validation effectuée](docs/VALIDATION.md)
- [Audit d’implémentation Phase 1](docs/AUDIT_PHASE1.md)
- [Installer et utiliser les paquets](docs/INSTALLATION.md)
- [Matrice de compatibilité des formats](docs/COMPATIBILITE.md)
- [Processus de publication](docs/PUBLICATION.md)
- [Contribuer au projet](CONTRIBUTING.md)
- [Historique de la version](CHANGELOG.md)

## Licence

Formetric est distribué sous licence MIT. Voir [LICENSE](LICENSE).
