# Rapport d’audit — Formetric 0.1.1

Ce rapport consigne la revue et les contrôles réalisés lors de la préparation
de la version 0.1.1. Il complète le guide d’utilisation du [README](../README.md)
et les descriptions techniques de l’architecture, des calculs et des formats.

## Portée

Le travail a porté sur le workspace Rust, l’application native Windows, le
moteur de géométrie, l’import STL et STEP, l’historique, les exports, les scripts
de développement et la documentation. Le produit a été renommé de **3D
Analyzer** en **Formetric** dans les crates, le binaire, l’identifiant
d’application, le titre de fenêtre, les chemins de données locales et les
scripts.

## Problèmes corrigés

- Compatibilité avec les API d’eframe/egui 0.28.1 qui empêchait la compilation
  de l’application.
- Conservation de l’association entre sommets et index lors de la décimation
  d’affichage.
- Lecture des nombres STEP dont la partie entière est omise, comme `.5`, et
  analyse des arguments d’entités complexes.
- Fermeture et cohérence du maillage de démonstration en forme d’équerre.
- Repérage des orientations d’arêtes incohérentes et refus d’annoncer un volume
  exact lorsque la topologie ne le justifie pas.

Les détails des conventions et des limites sont dans
[`GEOMETRY.md`](GEOMETRY.md) et [`FORMATS.md`](FORMATS.md).

## Résultats automatisés

Contrôles exécutés avec succès sous Windows dans le workspace :

| Contrôle | Résultat |
| --- | --- |
| `cargo fmt --all -- --check` | Réussi |
| `cargo check --workspace` | Réussi |
| `cargo test --workspace` | 29 tests réussis, 0 échec |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | Réussi, avertissements traités comme erreurs |
| `cargo build --release -p formetric` | Réussi |

Les tests couvrent les conversions d’unités, les imports STL et STEP, les
maillages dégénérés ou ouverts, les orientations, les mesures du cube de
référence, la décimation, l’historique, l’annulation, les rapports et la
préparation des vues SVG. Le fichier [`VALIDATION.md`](VALIDATION.md) décrit les
commandes et le contrôle manuel conseillé.

## Référence de mesure

L’exemple `exemples/cube_20mm.stl` représente un cube fermé dont les côtés
mesurent 20 mm. Les résultats attendus sont 8 sommets après soudure, 12
triangles, une boîte englobante de 20 mm par axe, un volume de 8 000 mm³ et une
surface de 2 400 mm². Ces valeurs sont aussi couvertes par les tests
d’intégration.

## Limites fonctionnelles

- STEP : l’import extrait les coordonnées cartésiennes déclarées dans la
  structure ISO 10303-21. Il ne reconstruit pas les surfaces B-rep et ne permet
  donc pas d’en déduire la surface ou le volume de la pièce.
- STL : le format ne porte pas d’unité explicite ; l’utilisateur doit connaître
  l’échelle de son fichier. Les mesures sont présentées dans les unités de
  travail indiquées par l’application.
- Le rendu du viewport et le SVG sont des représentations 2D calculées à partir
  du maillage ; ils ne constituent pas un rendu photoréaliste.
- Les volumes ne sont qualifiés d’exacts que lorsque la fermeture et
  l’orientation du maillage satisfont les critères du moteur.

## État de livraison

La compilation de publication a produit `dist/Formetric.exe` pendant la
validation locale. Le dépôt inclut un workflow GitHub Actions Windows qui
rejoue formatage, vérification, tests, Clippy et compilation. Ces résultats
locaux ne préjugent pas de l’exécution du workflow distant.
