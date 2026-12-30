# Cartouche Lotus 0.8.10

[Retour au jeu](../README.md) · [Mesure du débit vidéo](meter.py) · [Test des courses](test.py)

## Caméra 5 en écran partagé

[Comparatif vidéo 0.8.9 et 0.8.10](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.10/Lotus-0.8.10-comparatif.mp4) · [Détail du virage](../docs/neo/camera5-comparatif.png) · [ROM testée](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.10/Lotus-the-tribute.neo)

Les neuf poses supplémentaires à 3° occupent 123 tuiles uniques de plus après découpage, soit 15 744 octets. La cartouche reste dans la région C de 32 Mio. Le pas de braquage est commun aux deux élévations. Le test aim vérifie le choix du bloc de neuf poses en lisant les adresses de tuiles de la page affichée.

Les enregistrements Geolith 0.8.9 et 0.8.10 couvrent chacun 900 rafraîchissements sur quatre séquences. Les deux séquences solo sont identiques pixel par pixel. Les seules différences en duo sont dans les rectangles de 72 × 39 pixels des pilotes. Le [contrôle](camera_compare.py) prend les deux dossiers de construction en arguments après les captures arcade et night dans chaque mode. Le passage illustré dans le README est la trame 352 du test night duo, avec une numérotation commençant à zéro.

Pour reproduire la comparaison, compiler séparément [la 0.8.9](https://github.com/mindofillusion/lotus-esprit-neogeo/tree/3af20d59c234a5769ca689f75222e7f9e1123027) et [la 0.8.10](https://github.com/mindofillusion/lotus-esprit-neogeo/tree/v0.8.10), puis lancer les quatre commandes de capture `arcade` et `night` décrites plus bas dans chaque dossier. Depuis la 0.8.10, exécuter le contrôle suivant.

~~~bash
python3 neo/camera_compare.py /chemin/vers/lotus-089 /chemin/vers/lotus-0810
~~~

Le compteur `outside` doit rester à zéro pour chaque séquence. Le compteur `changed` indique 0 pour les deux séquences solo, 900 pour le duo de jour et 466 pour le duo de nuit.

## Résultats sous Geolith MVS

| Parcours automatisé | Retours verticaux mesurés | Changements de page | Images/s | Pic de colonnes par ligne |
| --- | ---: | ---: | ---: | ---: |
| [33 circuits en solo](../docs/neo/solo.log) | 57 893 | 48 898 | 49,99 | 52 |
| [33 circuits en duo](../docs/neo/all2.log) | 61 575 | 51 986 | 49,97 | 73 |

Le débit correspond aux changements de page SCB3 pendant les boucles de course, pondérés par leur durée. Il exclut les écrans de menu, la pause et la séquence de vérification des commandes. Le banc compte les pages présentées, y compris si le contenu est identique à l’arrêt. La cadence MVS émulée est de 12 000 000 / 202 752 Hz. L’horloge Pal de la bibliothèque ir68_3d déclenche 50 pas par seconde. Le moteur évite de redessiner quand aucun pas ni changement de caméra n’est dû.

Les essais courts du circuit 01 couvrent la grille et les cinq caméras. Sur 1 800 rafraîchissements, le solo atteint 1 521 présentations, le duo 1 517 et le duo avec accélération immédiate 1 520. Le banc relit les adresses de tuiles et les coordonnées horizontales des deux plans à chaque changement de page. Il contrôle le rapport de trois à un avec une tolérance d’un pixel du relief et vérifie que les vues des deux joueurs divergent en course.

[Essai solo](../docs/neo/fps1.txt) · [Essai duo](../docs/neo/fps2.txt) · [Départ accéléré à deux](../docs/neo/fps3.txt) · [Rapport des sprites](../docs/neo/cart.sprites.stats)

## Phares et reliefs

Le circuit 25 est le circuit nocturne. Le 68000 sélectionne à chaque image une empreinte calculée à la construction pour la pose du joueur. Les vues de poursuite utilisent un pas de 2°. En vue Arcade, les angles suivent les neuf rendus Sketchfab. L’empreinte s’élargit avec la distance et les pixels transparents laissent voir la chaussée. Il s’agit d’un effet en pixel art sans éclairage dynamique des objets.

Le faisceau du pilote occupe huit colonnes. En vue Capot et Cockpit il en occupe quatre pour conserver sept colonnes libres devant le tableau de bord. Le jeu réutilise la même fonction d’orientation pour chaque concurrent et sa zone de lumière. L’affichage donne priorité aux voitures. Il montre au plus deux éclairages proches en solo et un par vue en duo. Les feux des concurrents sont omis en vue embarquée, en duo quand les cinq places de trafic sont occupées ou lorsque les colonnes manquent.

| Circuit 25 · Deux séquences de 900 rafraîchissements | [Témoin sans phares](../docs/neo/unlit.log) | [Avec phares](../docs/neo/night.log) |
| --- | ---: | ---: |
| Solo | 760 images · 49,98 images/s | 760 images · 49,98 images/s |
| Duo avec braquages opposés | 760 images · 49,98 images/s | 754 images · 49,58 images/s |

Le témoin provient de la 0.8.9, où les quatre conditions de course nocturne dans cart.rs sont remplacées par faux. Il reçoit la même séquence de commandes. Le test aim décode séparément les adresses de tuiles des voitures Arcade et des faisceaux dans la page affichée. Les neuf poses ont été observées pour chaque joueur. Le [contrôle de jour](compare.py) compare les entrées, la télémétrie et les pixels hors des zones du panorama et des deux voitures sur [900 images par mode](../docs/neo/arcade.log). Il requiert deux dossiers de construction contenant les sorties arcade du même pilote de test.

Les [reliefs](../src/ridges.rs) sont des panoramas périodiques de 960 × 32 pixels. Les crêtes lointaines, les versants, les plateaux, les neiges et les premiers plans sont générés par circuit. Chaque rangée de tuiles utilise quinze couleurs opaques et une entrée transparente. Un test Rust vérifie que les trente couleurs sont distinctes et utilisées après conversion sur cinq bits par canal. Le mode de comparaison Amiga reste accessible sous Windows.

## Chaîne de compilation

Le moteur de la cartouche est écrit en Rust sans bibliothèque standard. [cart.rs](cart.rs) est le programme exécuté sur le 68000. [assets.rs](assets.rs) tourne sur la machine de construction. Il extrait des couleurs, prépare les tuiles et convertit les tracés depuis les banques de données. Le jeu n’exécute aucun code du programme Amiga. Le démarrage et le vecteur d’interruption sont fournis par l’atelier IR68.

La première étape requiert la chaîne Rust utilisée par le programme de référence. Lancer depuis la racine du dépôt sous PowerShell.

~~~powershell
$env:NEO_BUILD = Join-Path (Get-Location) 'target/neo'
cargo test --release --locked export_neo -- --ignored --nocapture
~~~

La seconde étape se fait sous Linux, depuis la même racine. Il faut une installation de l’atelier IR68 avec ses outils et ses dépendances. Les sources de l’atelier, le BIOS et l’émulateur ne sont pas inclus dans le paquet. Le profil utilisé dispose de rustc 1.85.1, des métadonnées core et compiler_builtins m68k, des modules ir68_2d 0.28, ir68_3d, ir68_portal, ir68_fps, pad68, audio68, ir68_race et ir68_traffic, de la chaîne ir68_codegen avec llvmlite, des binutils m68k, de VASM et du répertoire console. Ajuster IR68_KIT à l’installation locale. Le script attend cette arborescence et son fichier env.sh.

~~~bash
export IR68_KIT=/chemin/vers/atelier
bash neo/build.sh
~~~

Le résultat se trouve dans target/neo/Lotus-the-tribute.neo. [build.sh](build.sh) produit le code LLVM, l’assembleur et l’objet ELF. [link.py](link.py) invoque le profil 2D du compilateur IR68, contrôle les instructions, lie l’objet avec elf68, assemble le démarrage et construit le conteneur. Le rapport lotus.ccr.json permet de contrôler les transformations du code. Les anciennes routines isolées du dossier ir68 restent disponibles pour les bancs de mesure.

## Organisation

- La cartouche contient 1 Mio de programme P, 128 Kio de caractères S, 128 Kio pour M et 1 Mio pour V1. V2 est vide. M et V1 restent muets. Les graphismes occupent 30 132 480 octets avant remplissage à 32 Mio. Le fichier .neo mesure 35 917 824 octets avec l’en-tête.
- [bank.rs](bank.rs) déclare les poses au moyen de SpriteBank, comme dans Venturi. [pack.py](pack.py) appelle la passe sprites68 du compilateur et adapte ses descripteurs pour le 68000. Les 1 446 poses comprennent 1 428 vues du trafic et de la poursuite, ainsi que 18 vues Arcade. Le découpage conserve 5 456 colonnes sur 10 122. La déduplication ramène les 30 366 tuiles initiales à 10 469. Les vingt livrées et leurs variantes de freinage partagent les motifs et utilisent 1 280 octets de palettes.
- Les circuits conservent 256 échantillons physiques et utilisent 1 024 positions de caméra par tour. La projection de route en Rust combine 23 courbures par symétrie, 17 positions latérales avec défilement au pixel et 8 phases de marquage obtenues avec 4 motifs et 2 palettes. L’horizon nominal passe de la ligne 96 sur 224 en solo à la ligne 68 sur 112 en duo.
- Le ciel dessiné par le moteur graphique et les silhouettes de montagnes sont deux plans distincts. La fonction de parallaxe de la bibliothèque ir68_portal, exposée dans ir68_2d, calcule à la construction le décalage sur 320 pixels pour un panorama de 960 pixels. La fermeture du tour est répartie sur les 1 024 échantillons.
- Les deux pages de 188 colonnes réservent chacune 94 colonnes par vue en duo. Les chaînes de colonnes du ciel et du relief restent en place entre les images. Les numéros de tuiles sont réécrits quand leur sélection change. Les motifs de route sont générés en Rust. Les tracés conservent leurs données de référence. Toutes les vues arrière de la cartouche dérivent des rendus du modèle 3D.
- Les concurrents utilisent ir68_race pour l’évitement et la route utilise ir68_traffic pour la position des accessoires. Le HUD affiche la vitesse, le rang, le tour et la vue. La ligne supplémentaire en solo affiche le rapport, le compte-tours et une jauge de carburant indicative liée à la progression.

## Contrôles sous Geolith

Ce banc nécessite la bibliothèque de mesure Geolith de l’atelier, avec les points d’entrée boot, step, board, workram, vram, set_region25 et errors25. Placer son propre BIOS MVS dans le dossier bios de l’atelier. Lancer après la compilation, depuis la racine du projet.

~~~bash
export GEO_CORE=/chemin/vers/core.so
python3 neo/test.py full > target/neo/solo.log
python3 neo/test.py duo > target/neo/duo.log
python3 neo/test.py duo full dense > target/neo/all2.log
python3 neo/meter.py
python3 neo/meter.py duo
python3 neo/meter.py duo launch
python3 neo/test.py arcade
python3 neo/test.py arcade duo dense
python3 neo/test.py night dense aim
python3 neo/test.py night duo dense aim
python3 neo/test.py capture
~~~

[Le test](test.py) pilote les manettes et lit la RAM sans modifier les positions des voitures. Il vérifie la grille, le choix du circuit, la pause, les cinq caméras, le freinage, le classement final et le passage au circuit suivant. En duo, les deux manettes sont indépendantes. [Journal solo](../docs/neo/solo.log) · [Journal du duel](../docs/neo/duo.log) · [Rapport du compilateur](../docs/neo/lotus.ccr.json).

La mesure des colonnes par ligne prend en compte le chaînage des sprites. Elle porte sur chaque rafraîchissement du test duo complet avec dense et sur un rafraîchissement sur six en solo. Le test ne valide ni une console réelle ni un firmware NeoSD. La commande optionnelle `capture` produit une démonstration distincte du comparatif de la publication. Elle affiche les vues du circuit 01 puis le duo sur le circuit 04. Les temps de menu entre les deux courses sont coupés.

Pour encoder le fichier brut de démonstration à la cadence du MVS, utiliser FFmpeg avec libx264.

~~~bash
ffmpeg -f rawvideo -video_size 320x224 -pixel_format bgra -framerate 15625/264 -i target/neo/demo.bgra -vf 'scale=1280:896:flags=neighbor,format=yuv420p' -c:v libx264 -crf 15 -movflags +faststart Lotus-0.8.10-Neo-Geo.mp4
~~~

Les crédits des graphismes figurent dans [Sketchfab.md](../docs/Sketchfab.md) et sur la [page d’accueil](../README.md).
