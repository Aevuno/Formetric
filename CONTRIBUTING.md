# Contribuer à Formetric

Merci de contribuer. Pour un changement important, décris d’abord le problème
dans une issue. Pour une correction directe, ouvre une branche et une pull
request avec les étapes de reproduction, la correction et les limites restant
à traiter.

## Environnement

- Rust stable (toolchain déclarée dans `rust-toolchain.toml`).
- Windows 11 pour lancer et piloter l’application de bureau.
- Un pilote graphique OpenGL pour le viewport.

## Boucle de travail

```powershell
cargo fmt --all
cargo check --workspace --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
```

Pour tester le parcours graphique :

```powershell
cargo run --release --locked -p formetric
```

Ajoute un test automatisé pour toute modification du parseur, des mesures, de
la topologie, de la persistance ou du rendu quand un cas déterministe est
possible. Ne présente pas une valeur comme exacte si elle repose sur une
hypothèse non vérifiée ; utilise `Measure::approx` ou `Measure::unavailable`
avec une note visible.

## Conventions de code

- Garde le moteur indépendant de la GUI dans `formetric-core`.
- Utilise `model::load` comme point d’entrée pour les imports.
- Maintiens la décimation séparée des données utilisées par l’analyse.
- Garde les tests indépendants de chemins utilisateur fixes ; utilise les
  fichiers d’exemple et des répertoires temporaires.
- Mets à jour la documentation des formats et limites lorsque le périmètre
  change.
- Ne commite pas `target/`, `dist/`, les logs locaux, les modèles utilisateurs
  ni les fichiers `.zip` générés.

## Packaging Windows x64

`installer_windows.bat` construit les trois livrables dans `dist/` :

- `Formetric-Setup-x64.exe`, l’installateur NSIS construit par
  cargo-packager 0.11.8 ;
- `Formetric-Portable-x64.zip`, qui contient l’exécutable, la licence, le
  journal et un fichier d’instructions ;
- `SHA256SUMS.txt`, calculé à partir des deux artefacts obligatoires.

Le portable refuse un exécutable qui n’est pas un binaire PE x64. La CI
construit et publie ces trois fichiers comme artefacts à chaque push et pull
request. `xtask check-tag <tag>` vérifie que le tag SemVer est valide, que son
canal est pris en charge et que sa version de base correspond à celle du
workspace.

Les détails des parcours d’installation, de publication, des canaux et de la
validation en VM sont dans [`docs/INSTALLATION.md`](docs/INSTALLATION.md) et
[`docs/PUBLICATION.md`](docs/PUBLICATION.md). Le logo source se trouve dans
`crates/formetric/src/logo.rs` ; `crates/formetric/build.rs` génère
`assets/formetric.ico` et l’intègre à l’exécutable Windows avec les métadonnées
PE.

## Pull requests

Une pull request devrait expliquer :

1. le comportement précédent et le problème observable ;
2. les changements apportés et les choix géométriques ;
3. les tests exécutés et leur résultat ;
4. les limitations ou cas non couverts.
