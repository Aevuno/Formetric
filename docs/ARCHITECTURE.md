# Architecture de Formetric

## Principes

1. **Séparer le moteur de l’interface.** `formetric-core` contient les règles
   géométriques et le traitement des formats ; il ne dépend pas d’egui.
2. **Faire passer tous les imports par un pipeline.** La fonction
   `model::load` contrôle le fichier, parse son format et retourne les mêmes
   structures de modèle et d’analyse à l’application.
3. **Montrer l’incertitude.** Une `Measure` porte une valeur optionnelle, un
   `Status` (`Exact`, `Approx`, `Unavailable`) et une explication.
4. **Garder les analyses complètes.** La décimation ne sert qu’au dessin ;
   dimensions et mesures utilisent la géométrie complète importée.
5. **Persister localement.** L’historique et les réglages sont des fichiers JSON
   dans le répertoire utilisateur Formetric.

## Workspace Cargo

Le workspace racine contient trois crates :

| Crate | Cible | Responsabilités |
|---|---|---|
| `formetric-core` | bibliothèque Rust | formats, maillage, analyses, erreurs, unités, historique, paramètres, rapports et démos |
| `formetric` | application binaire | cycle eframe, pages, thème, widgets, import asynchrone, viewport et interactions |
| `xtask` | outil de livraison | validation des tags SemVer, création du ZIP portable x64 et calcul des sommes SHA-256 |

Les versions communes sont définies par `[workspace.package]` et les
dépendances partagées par `[workspace.dependencies]`. La version d’eframe est
épinglée explicitement à `0.28.1` dans la crate graphique afin que les appels
egui suivent une API vérifiée.

La compilation de `formetric` appelle `crates/formetric/build.rs`. Le script
réutilise le dessin vectoriel rasterisé de `src/logo.rs` pour générer
`assets/formetric.ico` en sept tailles. Sous Windows, `winresource` ajoute
l’icône et les métadonnées de version à l’exécutable PE. Le même logo RGBA est
utilisé pour l’icône de la fenêtre eframe ; il n’y a donc pas deux sources de
marque à synchroniser.

Le packaging NSIS est déclaré dans `[package.metadata.packager]` de la crate
`formetric`. `cargo-packager` 0.11.8 produit l’installateur sous
`dist/installer/`. `xtask portable` exige un exécutable PE x64 réel avant de
créer `dist/Formetric-Portable-x64.zip`. `xtask sums` échoue si l’installateur
ou l’archive manque et calcule les deux empreintes SHA-256.

## Pipeline d’import

```text
chemin choisi
   │
   ├─ extension → Format (STL ou STEP)
   ├─ metadata → limite de 512 Mio
   ├─ lecture complète du fichier
   ├─ parseur STL ou STEP avec callbacks de progression / annulation
   ├─ Geometry::Mesh ou Geometry::Step
   ├─ analyse et avertissements
   └─ LoadedModel transmis à l’application
```

`model::load(path, assumed_unit, weld_rel, progress)` retourne une erreur
typée si l’extension n’est pas prise en charge, le fichier dépasse la limite,
le format est invalide, les données ne sont pas exploitables ou le callback
annule l’opération. L’application réalise le chargement dans un worker et
transmet les mises à jour de progression via `std::sync::mpsc`. Les actions de
navigation restent dans le thread egui.

Les erreurs disque reposent sur `std::io::Error`, et les erreurs métier sur le
type `formetric_core::Error`. Les erreurs d’import sont conservées dans l’état
de la page Import afin d’afficher un message et une suggestion de résolution.

## Types centraux

- `Format` : `Stl` ou `Step`, choisi par extension.
- `Geometry` : maillage STL indexé ou données STEP extraites.
- `LoadedModel` : métadonnées fichier, géométrie, analyse, type ASCII/binaire
  STL et avertissements.
- `Analysis` : dimensions, surface, volume, pièces, topologie, unité,
  fiabilité, avertissements et boîte englobante.
- `Measure` : `Option<f64>` + statut + note. `None` est utilisé lorsque
  publier une valeur serait trompeur.
- `Settings` et `History` : état local sérialisé en JSON.

## Moteur (`formetric-core`)

- `formats/stl.rs` : détection ASCII/binaire, parsing des triangles, filtre
  des coordonnées non finies, avertissements, writer binaire pour démos.
- `formats/step.rs` : scanner d’instructions ISO, parser récursif d’arguments,
  décodage de chaînes, comptage ciblé et extraction de points/unités.
- `mesh.rs` : `Mesh`, soudure depuis une soupe de triangles, arêtes adjacentes,
  arêtes frontières/non-manifold, orientation, composantes et décimation.
- `analysis.rs` : calcul de la boîte englobante, aire des facettes et volume
  signé ; statuts et notes de fiabilité.
- `units.rs` : formatage français et conversions entre mm, cm, m et pouces.
- `history.rs` : lecture, enregistrement, suppression, restauration et
  sauvegarde atomique des entrées.
- `settings.rs` : valeur par défaut, chargement tolérant aux JSON invalides,
  sauvegarde atomique des préférences.
- `report.rs` : rapport Markdown, sérialisation JSON et résumé copiable.
- `demo.rs` : génération procédurale d’un engrenage et d’une équerre.

## Application (`formetric`)

`main.rs` configure la fenêtre native et lance eframe. `AnalyzerApp` conserve
la page, le modèle, les paramètres, l’historique, les états d’import, les toasts
et les confirmations. Les pages sont séparées sous `views/` : accueil, import,
visualisation, analyse, historique et réglages.

Le viewport maintient une caméra courante et une caméra cible. Les mouvements
sont interpolés pour éviter les sauts. Le renderer construit des primitives
egui à partir des triangles et arêtes projetés en perspective, les coupe au
plan proche et les trie par profondeur avant de les dessiner. Le SVG est généré
à partir des mêmes données et options d’affichage.

## Persistance

`history::data_dir()` choisit `%LOCALAPPDATA%\Formetric` sous Windows,
`~/Library/Application Support/Formetric` sous macOS ou le répertoire XDG sous
Linux. Les écritures passent d’abord par un fichier temporaire, puis le
remplacent par renommage. L’historique garde au plus 100 entrées.

Les entrées référencent le chemin original du modèle ; elles ne stockent pas
une copie du fichier. Les réglages incluent l’unité supposée STL, la rotation
auto, les animations, le budget d’affichage, la tolérance de soudure, la grille,
les axes et les cotes.

## Dépendances d’exécution

- `eframe`/`egui` fournit la fenêtre et les widgets.
- `rfd` fournit le dialogue de sélection de fichier.
- `serde`/`serde_json` gèrent les formats de persistance et l’export JSON.
- `chrono` fournit les horodatages ; `dirs` est utilisé par l’application.
- Le backend natif utilise winit/glutin/glow via Rust et le pilote graphique.

Le crate métier n’a aucune dépendance GUI. Le pipeline d’import écrit des
fichiers d’entrée seulement à l’emplacement source choisi ; l’historique et
les réglages restent locaux.

## Extension future STEP

La structure `Geometry` isole `Mesh` et `Step`. Une future intégration d’un
noyau B-rep pourra produire un maillage à partir de `StepData`, puis réutiliser
les mêmes analyses et vues. Tant que ce noyau n’est pas intégré et validé,
surface et volume STEP restent indisponibles.
