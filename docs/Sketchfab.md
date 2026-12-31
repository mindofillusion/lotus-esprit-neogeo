# Lotus Esprit Turbo 1983

Les sprites du joueur et des concurrents dérivent du [modèle de esprit3d.website](https://sketchfab.com/3d-models/lotus-esprit-turbo-1983-886bcf8ce52f46e3b36115e01319ec44), sous [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Les captures et leurs adaptations graphiques conservent cette attribution. La voiture de 1983 a des persiennes et un becquet intégré, différents de la Turbo SE plus récente.

Le [visualiseur officiel](https://sketchfab.com/developers/viewer/functions) produit 200 PNG transparents de 864 × 336 pixels. La caméra décrit un arc de rayon 1380 autour de (0, 0, 50). Le champ vertical reste à 8,7° pour les élévations de 3°, 9° et 12°. Les 122 images d’origine couvrent −60° à +60°. La série side ajoute 60 images entre 62° et 90° de chaque côté, pour les deux élévations. Ces deux séries utilisent un pas de 2°. Les deux côtés sont rendus séparément.

## Les neuf poses Arcade par hauteur de caméra

La série classic comporte deux jeux de neuf rendus. La version 0.8.10 emploie une élévation de 3° en duo pour retrouver la hauteur des autres voitures. Le solo conserve ses rendus à 9°. Le cadrage a été choisi en comparant la position verticale des feux sur des essais à 8°, 9° et 10°. Le braquage est calibré sur le déplacement latéral du centre du bandeau arrière. L’angle de la caméra Amiga est estimé à partir de ces repères.

| Braquage | Angle de la pose | Dimensions en pixels |
| --- | ---: | ---: |
| Centre | 0° | 64 × 39 |
| ±1 | ±1,5° | 67 × 39 |
| ±2 | ±5° | 67 × 39 |
| ±3 | ±8,5° | 70 × 39 |
| ±4 | ±13° | 72 × 39 |

Les fichiers classic9p0.png à classic9p8.png et classic3p0.png à classic3p8.png sont réduits à leur taille finale à partir des rendus transparents. Le convertisseur lit les dimensions des images de référence. Les pixels de la nouvelle carrosserie proviennent du modèle. La banque data/arcade.idx contient les neuf poses solo puis les neuf poses duo. La ligne des pneus reste ancrée à la même hauteur en solo et en duo.

## Reproduction

Les rendus bruts sont fournis dans art/sketchfab. Pour les refaire, lancer `python3 art/serve.py`, ouvrir l’adresse locale affichée et garder la page visible jusqu’au message finished dans le terminal. Arrêter ensuite le serveur avec Ctrl+C. Cette étape utilise le réseau et WebGL. Le rendu peut varier légèrement selon le GPU.

## Conversion en pixel art

À la racine du jeu, installer pngjs 7.0.0 avec Node.js puis exécuter `node tools/rear.cjs art/sketchfab`. Le jeu livré contient déjà la banque. Le script contrôle le cadrage, les dimensions et les doublons, lit les dimensions des 17 niveaux et des neuf poses Arcade dans [data/scale.json](../data/scale.json), puis réduit directement chaque rendu source à chaque taille. Il classe les matériaux, découpe la silhouette et redessine le bandeau des feux et le lettrage aux tailles lisibles.

La banque data/rear.idx contient 5 103 sprites. Aux 3 094 sprites de référence s’ajoutent 2 009 tailles intermédiaires pour le trafic, de 6 à 54 pixels de haut par pas de 1 pixel, entre −40° et +40° par pas de 2°. Le fichier data/axles.rs donne les centres projetés des essieux en centièmes de pixel pour chaque angle de la caméra à 12°. Les deux fichiers sont produits par tools/rear.cjs. La table initiale donne les offsets sur 32 bits petit-boutistes, dans l’ordre élévation, angle, profondeur pour le premier groupe, puis angle et hauteur pour le second. Chaque image commence par six octets pour la largeur, la hauteur, puis les coordonnées des deux contacts arrière. Chaque pixel utilise ensuite un octet avec un indice de 0 à 15. Le zéro est transparent. Rust convertit les couleurs RVB sur 12 bits. Les indices 8 et 9 changent au freinage, les indices 10 à 15 dépendent de la livrée.

La vue Poursuite partage la banque à 12° avec le trafic. La ROM convertit les poses nécessaires en tuiles 4 bits sur 34 niveaux de taille et 21 orientations pour les vues à 3° et 12°. La vue Arcade conserve sa banque distincte. Les rendus source couvrent une plage plus large que les poses sélectionnées en course.

## Contrôles

La commande `cargo test --release --locked --offline` vérifie les dimensions des poses, les contacts des pneus, les palettes et les angles des phares. La [galerie Neo Geo](../README.md#voitures-et-caméras) montre les cinq caméras sous Geolith.

## Capot · 0.8.14

Le [rendu depuis le pare-brise](../art/bonnet.png) provient du même modèle de esprit3d.website, sous CC BY 4.0. Pour le reproduire dans le visualiseur, utiliser la position (−70, 0, 98) et la cible (−190, 0, 98). La prise initiale de 960 × 936 à 77,62° est étendue à 960 × 1 164 à 90,013° pour inclure la base du pare-brise sans déplacer la caméra ni étirer la carrosserie.

Le convertisseur [bonnet.cjs](../tools/bonnet.cjs) lit le rendu transparent à partir de la ligne 796 et le réduit à l’échelle 1/3. Les six ouvertures suivent le modèle. La palette, le petit écusson et les deux blocs relevés de nuit relèvent de l’adaptation en pixel art. Avec pngjs 7, lancer `node tools/bonnet.cjs` depuis la racine pour refaire `data/bonnet.idx`. La reconstruction habituelle utilise directement ce fichier.
