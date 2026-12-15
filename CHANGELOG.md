# Journal des changements

Les versions suivent une progression sémantique tant que l’API moteur évolue.

## 0.2.0 — Formetric (Phase 1, préversion planifiée)

- Ajout du packaging Windows x64 : installateur NSIS via cargo-packager 0.11.8
  et archive portable autonome.
- Ajout de `xtask` pour construire l’archive, vérifier le canal SemVer d’un tag,
  vérifier l’architecture PE x64 et produire les sommes SHA-256 des deux
  artefacts attendus.
- Ajout d’une icône Windows multi-tailles générée depuis le logo partagé par
  l’application et le script de build ; ajout des métadonnées de version et
  d’éditeur dans les ressources PE.
- Ajout de l’ouverture d’un fichier passé en argument, utilisée par les
  associations de fichiers `.stl`, `.step` et `.stp` de l’installateur.
- Extension de la CI aux contrôles de packaging sur chaque push et pull request.
- Ajout du workflow de Release, déclenché par un tag SemVer correspondant au
  workspace. Il ne publie qu’après réussite des tests et du packaging.
- Documentation de l’installation, de la publication, de la compatibilité des
  formats et des limites de cette étape.

Cette phase industrialise la livraison sans modifier le moteur géométrique.
L’import STEP reste structurel et n’effectue pas de reconstruction B-rep.
Les exécutables ne sont pas signés Authenticode. Aucune version stable n’est
publiée par ce changement ; la première distribution prévue est
`v0.2.0-beta.1`, après validation du workflow et des artefacts.

## 0.1.1 — Formetric

- Renommage de 3D Analyzer vers Formetric : crates, binaire, stockage local,
  titre de fenêtre, scripts et rapports.
- Correction de compatibilité eframe/egui 0.28.1 et démarrage natif.
- Réparation de l’indexation de `decimate()` et adaptation du budget d’affichage.
- Amélioration du parseur STEP pour les réels commençant par un point et les
  instances complexes ISO.
- Détection correcte des arêtes à orientation incohérente ; le volume est
  indisponible quand la topologie ne le justifie pas.
- Correction du maillage de démonstration d’équerre.
- Documentation de l’architecture, des calculs, des formats et de la validation.
- Ajout du workflow GitHub Actions Windows.

## 0.1.0

- Version initiale du moteur Rust et de l’application egui/eframe.
- Import STL ASCII/binaire et extraction structurelle STEP V1.
- Viewport logiciel, analyses, historique, réglages et rapports.
