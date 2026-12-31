# Lotus 0.8.16 · Graphismes, transferts et cadence

Entre la 0.8.15 et la 0.8.16, la banque graphique passe de **32 420 608 à 11 777 152 octets** avant remplissage, alignement compris. Le fichier `.neo` passe de 35 917 824 à 19 140 608 octets. Les poses, les angles de caméra, les 33 circuits, les éclairages et les palettes sont conservés.

![Écran titre 0.8.16](../docs/neo/title-0816.png)

## Cockpit duo

[0.8.14 à gauche et 0.8.16 à droite](../docs/neo/duo-0814-0816.png) · Geolith, scénario `steering dense duo`, capture `edges-duo3-78.png`. Les sept captures de ce passage donnent les mêmes pixels dans les 80 premières lignes de chaque vue. Les différences concernent les 32 lignes du premier plan.

| Jour · circuit 1 | Nuit · circuit 25 |
| --- | --- |
| ![Combiné de jour](../docs/neo/cockpit-duo-0816.png) | ![Combiné de nuit](../docs/neo/night-duo-0816.png) |

[Circuit 8 · combiné seul à gauche, avec bandes à droite](../docs/neo/duo-comparatif-0816.png) · [Essai avec combiné seul](../docs/neo/duo-sans-bandes-0816.png)

Les deux combinés restent à 40 % sur les deux axes. Leur base descend de trois pixels et touche les lignes 111 et 223. Les côtés reprennent une coupe du tableau de bord solo sur 24 lignes à partir des lignes 88 et 200. Un filet ivoire sépare la partie gris bleuté du soubassement beige. Le volant reste réservé au solo.

Le [dessin](../src/panel.rs) fournit le même profil aux deux joueurs. Le [générateur](assets.rs) stocke une seule colonne de 16 × 32 pixels, soit deux tuiles et 256 octets. Le [rendu](cart.rs) répète cette colonne six fois de chaque côté des huit colonnes du combiné. Les 20 colonnes vidéo par vue retrouvent le budget de la 0.8.15. Le combiné seul en demandait huit. La banque du cockpit duo passe de 488 à 466 tuiles, soit 2 816 octets récupérés dans la première page par rapport à la 0.8.15. L’alignement de la seconde page absorbe cette différence dans le fichier final.

## Où passe la mémoire

Le [générateur de pages](pages.rs) consomme les graphismes après la passe de compression des véhicules. Chaque tuile Neo Geo mesure 16 × 16 pixels et occupe 128 octets. Un dictionnaire de tuiles entières permet de réutiliser même une portion de colonne commune à plusieurs virages. Les données restent directement lisibles par le matériel vidéo. Le 68000 parcourt une table de mots sans décompresser les pixels.

| Famille | Octets C avant | Octets C après | Table dans P |
| --- | ---: | ---: | ---: |
| 33 ciels, 9 dessins distincts | 1 182 720 | 322 560 | 66 |
| Route haute | 19 740 672 | 5 246 208 | 308 448 |
| Route basse | 6 580 224 | 2 670 720 | 102 816 |
| Faisceaux embarqués | 2 322 432 | 717 824 | 36 288 |
| Alignement entre pages | 0 | 228 096 | 0 |
| Autres graphismes | 2 594 560 | 2 591 744 | 0 |
| **Total** | **32 420 608** | **11 777 152** | **447 618** |

Les numéros de tuiles sont stockés sur 16 bits en ordre grand-boutiste. Les attributs SCB1 portent le numéro de page, la palette et les inversions. La page 0 contient notamment la route haute. La page 1 commence à la tuile 65 536 et regroupe la route basse et les faisceaux embarqués. Le cache conserve une clé logique pour chaque bande. Le ciel et les reliefs défilent indépendamment. Quand le défilement arrondi atteint 320 pixels, la dernière colonne masquée reprend les mêmes mots de relief que dans la version de référence.

La banque C de 16 Mio conserve **5 000 064 octets libres** en fin de page. La banque programme P1 utilise 823 366 octets sur 1 048 576, soit **225 210 octets libres**. Vérifier ces deux marges avant de créer de nouvelles tables. Le [contrôle de capacité MVS](../docs/neo/plan-mvs-0816.log) vérifie deux paires C de 4 Mio par puce, le réassemblage, l'ordre de P1 et la banque M1. La [CHA256](https://wiki.neogeodev.org/index.php/CHA256) et la [PROGBK1](https://wiki.neogeodev.org/index.php/PROGBK1) servent de référence pour le dimensionnement. Aucun essai de cartouche physique n’a été réalisé.

## Origine et nettoyage

La construction ne dépend plus de `data/graphics.bin`. La suppression de cette banque de 803 584 octets dans les sources ne supprime pas l’origine historique des données de circuit.

- [courses.bin](../data/courses.bin) conserve 11 378 octets de données issues des circuits Amiga. Les 34 décalages de 16 bits sont relatifs à la fin de l’index. Chaque enregistrement contient le thème, huit couleurs de chaussée ou d’accotement et des couples d’octets signés de courbure et de pente. Le [lecteur](../src/tracks.rs) les traite sur l’hôte.
- [scale.json](../data/scale.json) décrit 17 dimensions de référence et neuf gabarits Arcade. Les sprites restent des adaptations du [modèle 3D crédité](../docs/Sketchfab.md).
- [title.rgb](../data/title.rgb) conserve les 320 × 128 pixels échantillonnés par le titre Arcade. Le fichier de 1 935 360 octets est remplacé par 122 880 octets. Le lettrage reste une couche indépendante.

Les graphismes de `direct.bin` correspondent octet par octet au `video.bin` de la 0.8.15 avant la tuile 1 893 et à partir de la tuile 2 359 (anciennement 2 381). Seul le bloc du cockpit duo change. Pour isoler le travail sur les pages, un [script](direct_reference.py) reprend le dessin, son export et son affichage dans une copie à adressage direct de la 0.8.15. Le `video.bin` de ce témoin correspond intégralement à `direct.bin`. L’indication de version dans le texte FIX du menu a changé.

## Intégration IR68

Le [guide du dépôt public IR68](https://github.com/mindofillusion/ir68/blob/70090b8dbbb36fa4b53f53b06189f5cd77dd2313/neogeo/port/ir68_2d/tile_pages.md) présente les deux modules et leurs tests. Le [dictionnaire Rust](ir68/tile_pages.rs) est exposé par `ir68_2d::assets::tile_pages`. Les [routines 68000](codegen/tile_stream68.py) génèrent les transferts SCB1 par table ou par progression linéaire et les plages disjointes de la liste Y. La [passe locale](codegen/race68.py) reconnaît les fonctions par leur corps complet avant spécialisation. Une fonction inconnue conserve le code générique. Les temporisations des écritures suivent les [contraintes d’accès de la VRAM](https://wiki.neogeodev.org/index.php/VRAM#Access_timing).

Le script de construction sélectionne les modules identiques de l’atelier ou leurs copies épinglées. La variable facultative `IR68_HOST_PORT` désigne le sous-répertoire `port` complet des bibliothèques hôtes. Le compilateur et les bibliothèques de la cible continuent de venir de `IR68_KIT`. La version de l’atelier local et celle du dépôt IR68 ont produit la même ROM.

## Mesures de cadence

Geolith MVS, trafic actif, 33 circuits par série. La moyenne pondérée compte les présentations de pages vidéo et les rapporte au nombre total de rafraîchissements au rythme de 12 000 000 / 202 752 Hz. Les baisses ponctuelles sont incluses.

| Scénario | 0.8.15 | 0.8.16 | Présentations / rafraîchissements | Circuit le plus lent | Pic de colonnes |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Solo](../docs/neo/solo-0816.log) | 49,996 | 49,996 | 69 990 / 82 854 | 49,987 | 69 |
| [Duo, cinq vues](../docs/neo/duo-0816.log) | 49,946 | 50,005 | 69 971 / 82 818 | 49,905 | 93 |
| [Duo, deux cockpits](../docs/neo/fixed-0816.log) | 50,010 | 50,006 | 68 940 / 81 595 | 49,997 | 91 |

Le minimum par bloc non chevauchant de 60 rafraîchissements est de 50 présentations en solo et en double Cockpit. Il passe de 42 à 47 en duo avec changements de caméra. Le jeu vise 50 images/s en moyenne. La cadence instantanée varie.

## Comparaisons

1. La construction relit chaque référence du dictionnaire et vérifie tous les octets du bloc correspondant. Les couleurs, les profils et les colonnes des voitures sont également contrôlés dans la comparaison de versions.
2. Le [banc Musashi](../docs/neo/tiles-0816.csv) rejoue les mêmes commandes sur le témoin à adressage direct et sur la ROM optimisée. À chaque pas, il compare l’état des voitures, les palettes, les attributs, les plans réels des tuiles SCB1 et les autres mots de VRAM. Les numéros physiques sont résolus avant comparaison. Aucun écart sur 166 707 rafraîchissements. Les pics mesurés sont de 162 962 cycles en solo et 187 844 en duo. Les cycles cumulés diminuent de 5,29 % et 2,87 % respectivement.
3. Le [second passage](../docs/neo/ir68-0816.csv) compare la version générique et la version optimisée de la 0.8.16, cette fois avec les mêmes numéros de tuiles. Aucune différence de VRAM, de palette ou de conduite.
4. Sous Geolith, les empreintes des 82 854 images de course solo sont identiques. Les courses automatiques en duo n’ont pas toutes la même durée. Le pilote de test lit la RAM à chaque rafraîchissement, parfois en cours de mise à jour. La synchronisation du compteur de vitesse de J2 peut aussi différer pendant le balayage. La preuve à commandes identiques est celle du banc Musashi.
5. Hors des 32 lignes du premier plan de chaque vue Cockpit duo, les séquences de bordures et de contacts de Geolith donnent 1 462 images identiques sur 1 464 face à la 0.8.15. Sur les 366 images en double Cockpit, les deux plages latérales de 96 × 24 pixels de chaque joueur reproduisent le même profil sur toute leur largeur. Les 88 pixels différents hors premier plan se situent dans deux images de départ en Poursuite duo, aux lignes 40 et 41, pendant l’effacement du décompte. Les trajectoires, vitesses, angles et contacts concordent.

## Reproduction

Utiliser des dossiers distincts pour la [version de référence](validation-0815.md), la version générique et la version optimisée. Le témoin utilise les sources de la 0.8.15 ([révision `27aed46`](https://github.com/mindofillusion/lotus-esprit-neogeo/tree/27aed46674a1dc33e79030942a5ebaab48397792)). Les trois dossiers de comparaison sont créés par les commandes ci-dessous. Installer les prérequis du [guide technique](README.md) et lancer depuis le dossier de la candidate.

~~~sh
# Depuis un clone Git du jeu avec son historique
git worktree add --detach ../lotus-0815 27aed46674a1dc33e79030942a5ebaab48397792
git worktree add --detach ../lotus-generique v0.8.16
(cd ../lotus-generique && IR68_GENERIC=1 bash neo/build.sh)
cargo test --locked
bash neo/build.sh
python3 neo/check_mvs.py
python3 neo/direct_reference.py ../lotus-0815 ../lotus-direct
(cd ../lotus-direct && bash neo/build.sh)
cmp ../lotus-direct/target/neo/video.bin target/neo/direct.bin
python3 neo/replay.py ../lotus-direct . --tile-pages --jobs 8
python3 neo/replay.py ../lotus-generique . --jobs 8
python3 neo/test.py full dense hashes
python3 neo/test.py duo full dense hashes
python3 neo/test.py duo full dense duo-cockpit hashes
python3 neo/test.py steering dense video
python3 neo/test.py steering dense video duo
~~~

Conserver le fichier `target/neo/race.sha256` entre les séries. Chaque ligne donne le circuit, le rafraîchissement dans la course, le compteur de simulation et l’empreinte de l’image BGRA. Pour comparer à une ancienne ROM avec le même script, fournir dans un dossier de mesure séparé sa ROM et son `state.txt` sous `target/neo`.

SHA-256 de la ROM 0.8.16 · `f6ebd792481d6c487c6fa54ab242ace532c4e3634b91c1d2815b0101000af592`
