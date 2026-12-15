# Audit d’implémentation — Formetric Phase 1

**Date de validation locale : 15 décembre 2026**
**Version workspace : 0.2.0**
**Plateforme validée : Windows x86_64-pc-windows-msvc**

Ce rapport décrit les fichiers présents, les commandes réellement exécutées et
les limites de la validation de la Phase 1. La proposition préparatoire a été
traitée comme un plan à vérifier : les API de packaging et les artefacts ont
été testés avec les versions installées sur Windows.

## Résumé des résultats

- `cargo-packager 0.11.8` a produit un véritable installateur NSIS Windows x64.
- Le build release embarque l’icône Windows et les métadonnées PE de Formetric.
- `xtask portable` a produit une archive ZIP dont l’exécutable a été vérifié
  comme un PE x64 ; le ZIP contient les quatre fichiers attendus.
- `xtask sums` a calculé SHA-256 pour l’installateur et le ZIP. Les sommes ont
  ensuite été recalculées indépendamment avec PowerShell.
- Les commandes de formatage, compilation, tests et Clippy ont réussi.
- La CI GitHub Windows x64 a terminé avec succès sur la branche de Phase 1 et
  a téléversé les trois artefacts attendus.
- Aucun tag de version ni aucune GitHub Release n’ont été publiés.

## Fichiers créés

| Fichier | Rôle |
| --- | --- |
| `xtask/Cargo.toml`, `xtask/src/main.rs` | Outils de validation SemVer, génération du ZIP portable, contrôle PE x64 et calcul SHA-256. |
| `crates/formetric/build.rs` | Génère l’ICO et, sur Windows, les ressources d’icône et de version PE. |
| `crates/formetric/src/logo.rs` | Source de dessin RGBA partagée par l’interface et le build de l’icône. |
| `assets/formetric.ico` | Icône ICO multi-tailles générée (16, 24, 32, 48, 64, 128 et 256 px). |
| `installer_windows.bat` | Construit l’exécutable, l’installateur, le portable et les sommes SHA-256. |
| `.github/workflows/release.yml` | Vérifie et emballe un tag avant la création d’une Release. |
| `docs/AUDIT_PHASE1.md` | Ce rapport vérifiable des changements et résultats. |
| `docs/COMPATIBILITE.md` | Matrice des formats, capacités et limites actuelles. |
| `docs/INSTALLATION.md` | Guide Windows de l’installateur, du portable et de la désinstallation. |
| `docs/PUBLICATION.md` | Tags SemVer, canaux et étapes de publication/validation. |

## Fichiers modifiés

- `Cargo.toml` ajoute `xtask` au workspace et place la version commune à
  `0.2.0` ; `Cargo.lock` enregistre les dépendances résolues.
- `crates/formetric/Cargo.toml` ajoute le build script, les dépendances d’icône
  et de ressources Windows, la configuration cargo-packager 0.11.8, les
  associations STL/STEP/STP et les options NSIS.
- `crates/formetric/src/main.rs` emploie le logo partagé et transmet au flux
  d’import un chemin passé en argument, utilisé par les associations Windows.
- `.github/workflows/ci.yml` valide chaque push et pull request, construit les
  artefacts Windows x64 et les publie dans GitHub Actions.
- `compiler_windows.bat` compile avec le lockfile et copie le binaire release.
- `README.md`, `CONTRIBUTING.md`, `CHANGELOG.md`, `docs/ARCHITECTURE.md` et
  `docs/VALIDATION.md` décrivent le packaging et ses limites.

## Dépendances ajoutées

| Utilisation | Dépendances directes | Versions verrouillées testées |
| --- | --- | --- |
| Build de l’icône et ressources Windows | `ico`, `winresource` | 0.3.0, 0.1.34 |
| Outils de livraison (`xtask`) | `semver`, `sha2`, `toml`, `zip` | 1.0.28, 0.10.9, 0.9.12, 2.6.1 |
| Installateur NSIS | `cargo-packager` installé localement | 0.11.8 |

`zip` est construit avec l’algorithme Deflate. Les dépendances de build et de
livraison restent séparées de `formetric-core`.

## Audit technique

- **API `cargo-packager 0.11.8` :** configuration lue depuis les métadonnées
  Cargo et construction NSIS exercée. L’option s’appelle `installer-mode`
  (alias `installMode`/`installer_mode`) ; `install-mode` est rejeté par cette
  version et a été corrigé.
- **Icône :** `ico 0.3.0` utilise `IconImage::from_rgba_data`, pas
  `from_rgba`. L’ICO produit contient sept images aux dimensions prévues. Le
  build Windows utilise le chemin UTF-8 exigé par `winresource 0.1.34`.
- **Ressources Windows :** les propriétés du binaire release sont
  `ProductName=Formetric`, `CompanyName=Aevuno`, `FileDescription=Formetric —
  analyse et inspection de modèles 3D`, `FileVersion=0.2.0.0` et
  `OriginalFilename=Formetric.exe`.
- **Chemins et NSIS :** l’installateur généré utilise le dossier par défaut
  `$LOCALAPPDATA\Formetric`, les langues française et anglaise, et les
  associations `.stl`, `.step`, `.stp`. Le script généré transmet `%1` au
  programme et fournit à la désinstallation le choix de supprimer les données
  de `%LOCALAPPDATA\Formetric`.
- **ZIP et sommes :** `xtask portable` vérifie l’en-tête PE, l’offset d’en-tête
  et la machine `0x8664` avant de zipper. Le ZIP est ouvert et son contenu
  contrôlé. `xtask sums` refuse de produire une somme si l’un des deux artefacts
  requis est absent.
- **CI et publication :** CI a `contents: read`; le workflow Release a
  `contents: write` pour créer la Release seulement après les contrôles du même
  job. Les deux fichiers YAML ont été analysés par PyYAML. Le workflow CI a
  terminé avec succès sur GitHub (run `49533060696`) et a publié l’artefact
  `Formetric-windows-x64-cff4beb286e9a34fceee6e5c81c69f3bc3bc3b3e`.
- **SemVer :** `v0.2.0-beta.1` et `v0.2.0-beta.2` sont acceptés par `xtask` ;
  `v0.2.1` est refusé car il diverge de la version workspace. Les tests
  unitaires rejettent aussi les canaux inconnus, les préversions mal formées
  et les metadata de build.

## Commandes exécutées et résultats

| Commande ou contrôle | Résultat observé |
| --- | --- |
| `cargo fmt --all` | Réussi. |
| `cargo fmt --all -- --check` | Réussi après les corrections. |
| `cargo check --workspace` | Première exécution a détecté les erreurs d’API listées plus haut ; après correction, la compilation réussit. |
| `cargo check --workspace --locked` | Réussi. |
| `cargo test --workspace --locked` | Réussi : 5 tests `formetric`, 13 `formetric-core`, 13 intégration, 4 `xtask` ; aucun échec (35 au total). |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | Réussi sans diagnostic Clippy. |
| `cargo build --release -p formetric --locked` | Réussi sur `x86_64-pc-windows-msvc`. |
| `cargo packager --version` | `cargo-packager 0.11.8`. |
| `cargo packager --release` depuis `crates/formetric` | Réussi après correction du champ NSIS ; l’exécutable setup NSIS a été produit. |
| `cargo run --locked -p xtask -- portable` | Réussi ; archive portable générée. |
| `cargo run --locked -p xtask -- sums` | Réussi ; SHA-256 écrits pour les deux paquets. |
| Vérification PowerShell du ZIP, de PE x64, de l’ICO, des métadonnées et des sommes | Réussie. Le ZIP contient `Formetric.exe`, `LICENSE`, `CHANGELOG.md`, `LISEZMOI-PORTABLE.txt`. |
| Analyse PyYAML des workflows + `git diff --check` | Syntaxe YAML et whitespace vérifiés ; Git signale seulement une normalisation LF/CRLF à venir sur plusieurs fichiers. |
| `xtask check-tag v0.2.0-beta.1` / `v0.2.0-beta.2` | Réussis, canal `beta`. |
| `xtask check-tag v0.2.1` | Échec attendu avec message de discordance `0.2.0`. |
| CI GitHub `Windows x64 stable`, run `49533060696` | Réussi : formatage, check, tests, Clippy, build release, cargo-packager, installateur, ZIP, sommes SHA-256 et upload d’artefact. |

La première tentative de packaging sans accès réseau a échoué pendant le
téléchargement de NSIS (`DNS Failed`). Le lancement avec l’accès réseau autorisé
a réussi. Le premier lancement avait également mis au jour l’option
`install-mode` non reconnue ; celle-ci a été corrigée en `installer-mode`.

## Livrables locaux

Les trois fichiers existent dans `dist/` et ne sont pas suivis par Git :

| Fichier | Taille | SHA-256 constatée |
| --- | ---: | --- |
| `dist/Formetric-Setup-x64.exe` | 3 383 849 octets | `03f79d1dc7cced201fc21cb0ba2d5b3402314607a1be4ce5c4aaa4259fef9608` |
| `dist/Formetric-Portable-x64.zip` | 2 498 159 octets | `204a67226d018756ee5802c3d809a027f3aed7222c6d4836e22f8bf1820dab21` |
| `dist/SHA256SUMS.txt` | 183 octets | Empreintes des deux exécutables/archives listées ci-dessus. |

Le fichier `SHA256SUMS.txt` a été comparé aux résultats de
`Get-FileHash -Algorithm SHA256` pour chacun des deux livrables.

## Limites restantes et prochaines étapes

- Aucun test interactif de l’assistant d’installation, du lancement graphique,
  de l’association par double-clic, de la mise à niveau ou de la désinstallation
  n’a été exécuté dans une VM Windows propre.
- Les paquets ne sont pas signés Authenticode ; aucun secret ou certificat de
  signature n’est configuré.
- La CI GitHub a réussi et a conservé l’artefact pour 90 jours. Le workflow
  Release n’a pas été déclenché. Aucune préversion `0.2.0-beta.1` ni version
  stable n’a été publiée.
- Le build local et l’installateur sont Windows x64 ; le portable rejette les
  hôtes non x64 et les exécutables qui ne sont pas PE AMD64.
- STEP est toujours une extraction structurelle de points, sans reconstruction
  B-rep. Les autres formats non listés dans la matrice ne sont pas pris en
  charge.

Le résultat CI et ses trois artefacts sont consultables sur
[GitHub Actions — CI Phase 1](https://github.com/Aevuno/Formetric/actions/runs/49533060696).
Avant la première distribution, valider le parcours d’installation sur une VM,
puis pousser `v0.2.0-beta.1` pour créer une préversion. La stable exige les
critères de publication de [`PUBLICATION.md`](PUBLICATION.md).
