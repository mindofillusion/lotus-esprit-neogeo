# Lotus 0.8.15 · Cockpit duo et capacité MVS

Le combiné de chaque pilote reprend la silhouette du solo à 40 % sur les deux axes. Les deux grands cadrans conservent leurs aiguilles indépendantes. Les trois petits cadrans, les voyants et les deux colonnes de boutons sont fixes. Le bandeau gris surmonte la garniture beige. Le volant reste animé en solo.

| Circuit 01 | Circuit 25 |
| --- | --- |
| ![Deux cockpits de jour](../docs/neo/duo-0815.png) | ![Deux cockpits de nuit](../docs/neo/duo-night-0815.png) |

## Cadence mesurée avec Geolith MVS

| Essai sur les 33 circuits | Rafraîchissements comptés | Images présentées | Moyenne pondérée | Circuit le plus lent | Pic de colonnes par ligne |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Deux vues Cockpit fixes](../docs/neo/duo-fixed-0815.log) | 81 625 | 68 970 | 50,010 i/s | 49,997 i/s | 91 |
| [Changements de caméra](../docs/neo/duo-mixed-0815.log) | 82 845 | 69 912 | 49,946 i/s | 49,718 i/s | 93 |

Les deux pilotes courent jusqu’à l’arrivée avec le trafic actif. Le premier scénario sélectionne la caméra 4 avec les deux manettes avant chaque mesure et contrôle les deux numéros de caméra à chaque rafraîchissement. Le second reprend les commandes de la 0.8.14. Son [journal précédent](../docs/neo/duo-steering.log) donne les mêmes résultats. Dans les blocs non chevauchants de 60 rafraîchissements, le minimum est de 50 changements de page en double Cockpit et de 42 avec changements de caméra.

Le compteur de pages vidéo donne le nombre d’images présentées. Pour chaque série, on multiplie le rapport entre le total des changements et le total des rafraîchissements par 12 000 000 / 202 752. Cette cadence mesure le temps émulé. Elle ne constitue pas un essai sur borne.

## Capacité d’une cartouche MVS

Le [contrôle de capacité](check_mvs.py) lit le conteneur final et vérifie les banques de la construction. Le modèle retenu associe une [PROGBK1](https://wiki.neogeodev.org/index.php/PROGBK1) à une [CHA256](https://wiki.neogeodev.org/index.php/CHA256). Leurs capacités couvrent les besoins du jeu.

| Banque | Données | Emplacement retenu |
| --- | ---: | --- |
| P1, programme et démarrage | 375 774 octets | 1 Mio |
| [S1, caractères](https://wiki.neogeodev.org/index.php/S_ROM) | 131 072 octets avec remplissage | 128 Kio |
| M1, programme Z80 | 1 572 octets | 128 Kio |
| V1 | 1 Mio de zéros | 1 Mio, V2 absente |
| C1 à C8, graphismes | 32 420 608 octets | 8 × 4 Mio |

Le générateur élimine huit jeux redondants de 114 positions d’aiguilles, à quatre tuiles de 128 octets par position. Le gain de 466 944 octets porte la marge graphique à **1 133 824 octets**. Les banques remplies occupent 35 913 728 octets, soit 274 Mbit au sens des capacités de ROM. L’en-tête du fichier .neo ajoute 4 096 octets hors puces.

Le [journal de contrôle](../docs/neo/plan-mvs-0815.log) indique l’empreinte du fichier. Le contrôle rétablit l’ordre des octets du [programme](https://wiki.neogeodev.org/index.php/P_ROM), vérifie ses en-têtes et compare les données avec les sorties du compilateur. Il sépare en mémoire les [plans graphiques](https://wiki.neogeodev.org/index.php/Sprite_graphics_format) des quatre paires C et vérifie leur recomposition octet par octet. Ce contrôle concerne le dimensionnement et la disposition logique. L’essai du démarrage, du son et de la vidéo sur une cartouche assemblée reste à effectuer. Le fichier .neo est destiné au chargement comme conteneur, pas à l’écriture directe sur une puce.

## Reproduire les contrôles

Depuis la racine du jeu, avec l’environnement IR68 et le banc Geolith indiqués dans le [guide](README.md).

~~~sh
cargo test --locked
bash neo/build.sh
python3 neo/check_mvs.py
python3 neo/test.py duo full dense duo-cockpit
python3 neo/test.py duo full dense
python3 neo/test.py steering dense duo
python3 neo/test.py steering dense
~~~
