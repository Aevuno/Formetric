# Validation

## Vérifications automatiques

Lance les contrôles suivants depuis la racine du dépôt :

```powershell
cargo fmt --all -- --check
cargo check --workspace --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo build --release --locked -p formetric
cargo packager --release
cargo run --locked -p xtask -- portable
cargo run --locked -p xtask -- sums
```

La CI Windows exécute ces mêmes contrôles et publie les trois artefacts de
packaging comme un artefact GitHub Actions. Le script `installer_windows.bat`
ajoute la vérification qu’il existe exactement un installateur NSIS avant de
le renommer selon le contrat de livraison. Les tests sont répartis en :

- tests unitaires core : STL, arguments STEP, unités, soudure, décimation,
  géométrie de démonstration ;
- tests d’intégration : cube de 20 mm, STEP synthétique, orientations,
  historique, rapports, annulation et pipeline complet ;
- tests de l’application : projection, clipping, préparation du viewport et
  rendu SVG.

## Contrôle manuel recommandé

1. Lancer `lancer_windows.bat`.
2. Charger l’engrenage intégré et vérifier l’ouverture des pages Viewer,
   Analyse et Historique.
3. Importer `exemples/cube_20mm.stl`.
4. Confirmer 12 triangles, 8 sommets, 20 mm sur X/Y/Z, 8 000 mm³ et
   2 400 mm² pour le cube fermé de l’exemple.
5. Essayer rotation, zoom, panoramique, recadrage et changement de mode.
6. Exporter une vue SVG et les rapports Markdown/JSON vers un dossier temporaire.
7. Redémarrer l’application et vérifier que l’historique et les réglages sont
   relus depuis le dossier local Formetric.

Ne pas comparer le SVG à une sortie CAO photoréaliste : le rendu est un
algorithme de peintre 2D intégré à egui.

## Résultats de l’audit initial

La version d’origine échouait à compiler avec 13 erreurs API/types et environ
50 avertissements. La revue a aussi trouvé puis corrigé plusieurs problèmes
révélés par les tests : nombres STEP `.5`, instances complexes sans virgules,
maillage ouvert de la démo d’équerre, orientation incohérente mal détectée et
positions désalignées par `decimate()`.

Les résultats horodatés de la première validation complète sont consignés dans
[`AUDIT_0.1.1.md`](AUDIT_0.1.1.md). Ils sont historiques : relancer les
commandes ci-dessus après toute modification.
