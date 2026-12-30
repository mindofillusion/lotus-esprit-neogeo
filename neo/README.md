# Cartouche Lotus 0.8.7

[Retour au jeu](../README.md) · [Télécharger la ROM](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.7/Lotus-the-tribute.neo)

## Chaîne de compilation

Le moteur de la cartouche est écrit en Rust sans bibliothèque standard. [cart.rs](cart.rs) est le programme exécuté sur le 68000. [assets.rs](assets.rs) tourne sur la machine de construction. Il extrait des couleurs, prépare les tuiles et convertit les tracés depuis les banques de données. Le jeu n’exécute aucun code du programme Amiga. Le démarrage et le vecteur d’interruption sont fournis par l’atelier IR68.

La première étape requiert la chaîne Rust utilisée par le programme de référence. Lancer depuis la racine du dépôt sous PowerShell.

~~~powershell
$env:NEO_BUILD = Join-Path (Get-Location) 'target/neo'
cargo test --release --locked export_neo -- --ignored --nocapture
~~~

La seconde étape se fait sous Linux, depuis la même racine. Il faut une installation de l’atelier IR68 avec ses outils et ses dépendances. Les sources de l’atelier, le BIOS et l’émulateur ne sont pas inclus dans le paquet. Le profil utilisé dispose de rustc 1.85.1, des métadonnées core et compiler_builtins m68k, des modules ir68_race et ir68_traffic, de la chaîne ir68_codegen avec llvmlite, des binutils m68k, de VASM et du répertoire console. Ajuster IR68_KIT à l’installation locale. Le script attend cette arborescence et son fichier env.sh.

~~~bash
export IR68_KIT=/chemin/vers/atelier
bash neo/build.sh
~~~

Le résultat se trouve dans target/neo/Lotus-the-tribute.neo. [build.sh](build.sh) produit le code LLVM, l’assembleur et l’objet ELF. [link.py](link.py) invoque le profil 2D du compilateur IR68, contrôle les instructions, lie l’objet avec elf68, assemble le démarrage et construit le conteneur. Le rapport lotus.ccr.json permet de contrôler les transformations du code. Les anciennes routines isolées du dossier ir68 restent disponibles pour les bancs de mesure.

## Organisation

- Le fichier P de 1 Mio porte le programme et les paramètres des 33 circuits. S occupe 128 Kio avec les caractères de l’affichage FIX. M et V1 sont des régions muettes de 128 Kio et 1 Mio. V2 est vide. C occupe 64 Mio après remplissage. Le conteneur entier mesure 69 472 256 octets.
- Les tracés utilisent 256 échantillons par tour. Le compilateur de tuiles combine 7 courbures, 3 profils de pente, 17 positions latérales et 4 phases de marquage pour chacun des deux formats d’écran. Les voitures et le décor de bord de route sont des objets indépendants.
- Le programme alterne deux listes de sprites de 188 colonnes. Il prépare les colonnes masquées et change leur visibilité au retour vertical. La simulation vise 50 pas par seconde avec rattrapage limité. La fréquence d’affichage peut varier, en particulier en duo.
- Les concurrents utilisent ir68_race pour l’évitement et la route utilise ir68_traffic pour la position des accessoires. Le HUD affiche la vitesse, le rang, le tour et la vue. La ligne supplémentaire en solo affiche le rapport, le compte-tours et une jauge de carburant indicative liée à la progression.

## Contrôles sous Geolith

Ce banc nécessite la bibliothèque de mesure Geolith de l’atelier, avec les points d’entrée boot, step, board, workram, vram, set_region25 et errors25. Placer son propre BIOS MVS dans le dossier bios de l’atelier. Lancer après la compilation, depuis la racine du projet.

~~~bash
export GEO_CORE=/chemin/vers/core.so
python3 neo/test.py full > target/neo/solo.log
python3 neo/test.py duo > target/neo/duo.log
python3 neo/test.py capture
~~~

[Le test](test.py) pilote les manettes et lit la RAM sans modifier les positions des voitures. Il vérifie la grille, le choix du circuit, la pause, les cinq caméras, le freinage, le classement final et le passage au circuit suivant. En duo, les deux manettes sont indépendantes. [Journal solo](../docs/neo/solo.log) · [Journal du duel](../docs/neo/duo.log) · [Rapport du compilateur](../docs/neo/lotus.ccr.json).

La mesure du nombre de colonnes par ligne est échantillonnée toutes les six images. Le test ne valide ni une console réelle ni un firmware NeoSD. La capture vidéo affiche les vues du circuit 01 puis le duo sur le circuit 04. Les temps de menu entre les deux courses sont coupés.

Pour encoder le fichier brut de démonstration à 60 images par seconde, utiliser FFmpeg avec libx264.

~~~bash
ffmpeg -f rawvideo -video_size 320x224 -pixel_format bgra -framerate 60 -i target/neo/demo.bgra -vf 'scale=1280:896:flags=neighbor,format=yuv420p' -c:v libx264 -crf 15 -movflags +faststart Lotus-0.8.7-Neo-Geo.mp4
~~~

Les crédits des graphismes figurent dans [Sketchfab.md](../docs/Sketchfab.md) et sur la [page d’accueil](../README.md).
