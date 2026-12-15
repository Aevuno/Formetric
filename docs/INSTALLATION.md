# Installer Formetric sous Windows 11 x64

## Disponibilité

La Phase 1 prépare un installateur et une archive portable. Les derniers
artefacts CI sont accessibles depuis l’exécution GitHub Actions de la branche.
Une Release préversion sera publiée après validation des artefacts ; cette
phase ne publie pas de version stable.

Les fichiers prévus pour une Release sont :

- `Formetric-Setup-x64.exe` : installateur Windows NSIS ;
- `Formetric-Portable-x64.zip` : exécutable sans procédure d’installation ;
- `SHA256SUMS.txt` : sommes SHA-256 des deux fichiers ci-dessus ;
- `CHANGELOG.md` : journal de la version.

## Installateur

L’installateur cargo-packager 0.11.8 utilise le mode NSIS `currentUser`, sans
élévation administrateur. Le chemin par défaut est
`%LOCALAPPDATA%\Formetric`, modifiable dans la page de choix du dossier.
L’assistant propose le français ou l’anglais, affiche la licence, crée un
raccourci Menu Démarrer, propose un raccourci Bureau sur la page finale et peut
lancer l’application après installation.

Les extensions `.stl`, `.step` et `.stp` sont associées à Formetric. Un
double-clic ouvre le fichier via l’argument transmis au programme. Windows peut
afficher un avertissement SmartScreen, car les exécutables ne sont pas signés
Authenticode dans cette phase. Vérifiez la provenance et les sommes publiées
avant d’exécuter un artefact.

## Mise à jour et désinstallation

Relancer un installateur de version compatible remplace l’exécutable précédent.
La configuration refuse les rétrogradations. L’historique et les réglages sont
stockés sous `%LOCALAPPDATA%\Formetric`. À la désinstallation, le choix de
supprimer ces données est décoché par défaut ; l’association de fichiers, les
raccourcis, le programme et le désinstalleur sont retirés.

## Version portable

Décompressez l’archive et lancez `Formetric.exe`. Elle contient l’exécutable,
`LICENSE`, `CHANGELOG.md` et `LISEZMOI-PORTABLE.txt`. Les données utilisateur
restent sous `%LOCALAPPDATA%\Formetric` et sont partagées avec l’installation
classique.

## Limites de la livraison

- La signature Authenticode n’est pas configurée.
- Il n’y a pas de mise à jour automatique intégrée.
- Un second lancement avec un autre fichier crée une autre instance.
- Le format STEP reste structurel ; il ne reconstruit pas les surfaces B-rep.
- L’interface nécessite un pilote graphique Windows compatible OpenGL.
