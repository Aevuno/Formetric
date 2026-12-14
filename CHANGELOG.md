# Journal des changements

Les versions suivent une progression sémantique tant que l’API moteur évolue.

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
