# Matrice de compatibilité — Formetric 0.2.0

Cette matrice décrit les fonctions réellement présentes dans le code de cette
phase. Le packaging n’étend pas les capacités du moteur géométrique.

| Format | Import | Export | Géométrie reconstruite | Mesures disponibles | Limites |
| --- | --- | --- | --- | --- | --- |
| STL ASCII | Oui | Non | Maillage triangulé | Boîte englobante et surface du maillage ; volume si le maillage est fermé, manifold et orienté de façon cohérente | STL ne stocke pas l’unité ; l’échelle est supposée selon le réglage utilisateur |
| STL binaire | Oui | Non | Maillage triangulé | Identiques au STL ASCII | Limites de taille et de triangles décrites dans le README |
| STEP / STP ISO 10303-21 | Structurel | Non | Non ; extraction des entités et des points cartésiens déclarés | Enveloppe approximative des points ; surface et volume indisponibles | Pas de B-rep, pas de tessellation de surfaces STEP |
| OBJ, PLY, 3MF, glTF/GLB, OFF, AMF | Non | Non | — | — | Pas de parseur implémenté |
| IGES/IGS, BREP, DXF | Non | Non | — | — | Non pris en charge dans cette version |
| DWG, FBX, SAT/SAB, 3DM, IFC, USD/USDZ, VRML, COLLADA, X3D, VTK | Non | Non | — | — | Non pris en charge dans cette version |

Les rapports existants sont Markdown et JSON ; l’application exporte également
une vue SVG. PDF et CSV ne sont pas inclus. Le support d’une extension dépend
du parseur associé dans `formetric-core`, jamais du seul nom du fichier.
