# Publier Formetric

## Versions et canaux

La version de base est tenue dans `[workspace.package]` à la racine du
`Cargo.toml`. Les tags doivent être de vrais tags SemVer précédés de `v`, avec
un suffixe limité aux canaux `alpha`, `beta` ou `rc` :

| Tag | Canal | Type de Release |
| --- | --- | --- |
| `v0.2.0-alpha.1` | alpha | préversion |
| `v0.2.0-beta.1` | beta | préversion |
| `v0.2.0-rc.1` | RC | préversion |
| `vX.Y.Z` | stable | version normale, Latest |

Le contrôle `cargo run --locked -p xtask -- check-tag <tag>` vérifie la
syntaxe SemVer, le canal autorisé et l’égalité de `major.minor.patch` avec la
version du workspace. La version Cargo reste `0.2.0` pendant les tags
`0.2.0-beta.N`.

## Publication automatisée

1. Mettre à jour `Cargo.toml`, `Cargo.lock` et le `CHANGELOG.md` si la version
   de base change.
2. Vérifier la branche et laisser la CI réussir : formatage, check, tests,
   Clippy, compilation, installateur, ZIP et sommes SHA-256.
3. Créer et pousser un tag préversion uniquement lorsque la version distribuée
   est prête :

   ```powershell
   git tag v0.2.0-beta.1
   git push origin v0.2.0-beta.1
   ```

4. Le workflow `Release` refait les validations et le packaging avant de créer
   la Release avec l’installateur, le portable, les sommes et le changelog.

L’étape de publication est la dernière étape du seul job Windows. Si une
validation ou une production d’artefact échoue, GitHub Actions ne lance pas
l’étape `gh release create`. Le token du workflow n’a que la permission
`contents: write` nécessaire à la Release ; la CI normale est en lecture seule.

**Aucun tag de version ni Release n’est créé par la Phase 1.** La première
distribution prévue est `v0.2.0-beta.1`, après validation des artefacts et de
l’installateur. Une stable viendra après les phases produit et les critères de
validation décrits ci-dessous.

## Signature Authenticode

Les paquets ne sont pas signés dans cette phase. Quand un certificat sera
disponible, ajouter une étape de signature avant publication, configurée par
secrets GitHub, puis documenter le fournisseur et le résultat. Ne jamais
présenter un binaire non signé comme signé.

## Validation requise avant une version stable

Sur une VM Windows 11 x64 propre, sans Rust ni outils de développement :

- [ ] vérifier les sommes SHA-256 téléchargées ;
- [ ] installer avec le seul fichier Setup ;
- [ ] démarrer depuis le Menu Démarrer et le raccourci Bureau ;
- [ ] ouvrir `cube_20mm.stl` par association de fichier ;
- [ ] vérifier 20 × 20 × 20 mm, 8 000 mm³ et 2 400 mm² ;
- [ ] installer une version supérieure et vérifier la conservation des données ;
- [ ] désinstaller avec la case de suppression de données laissée décochée ;
- [ ] confirmer que l’historique et les réglages locaux restent présents.

La validation de la géométrie STEP exige en plus un B-rep implémenté, une
matrice de formats mise à jour et des références CAO validées. Voir
[`COMPATIBILITE.md`](COMPATIBILITE.md).
