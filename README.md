# Lotus Esprit Turbo Challenge : the tribute

**Neo Geo et Windows x64 · 0.8.10 · Rust et IR68**

[**ROM Neo Geo**](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.10/Lotus-the-tribute.neo) · [**Windows x64**](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.10/Lotus-the-tribute.exe) · [**Archive complète avec sources**](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.10/Lotus-the-tribute-0.8.10.zip)

[Notes de version](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/tag/v0.8.10) · [Sources 0.8.10](https://github.com/mindofillusion/lotus-esprit-neogeo/tree/v0.8.10) · [Empreintes SHA-256](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.10/SHA256SUMS.txt) · [Compilation et mesures](neo/README.md)

## Caméra Arcade en duo · 0.8.10

La **caméra 5 en duo** utilise désormais une élévation de 3° pour les deux pilotes et leurs adversaires. Les neuf poses de la Lotus ont été rendues à nouveau à partir du modèle 3D. Le solo conserve son angle de 9°. Les dimensions, la ligne de contact des pneus et l’orientation des phares sont inchangées.

![Circuit 25 de nuit, même virage à 99 km/h. À gauche la 0.8.9 à 9°, à droite la 0.8.10 à 3°.](docs/neo/camera5-comparatif.png)

[Voir le comparatif vidéo](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.10/Lotus-0.8.10-comparatif.mp4) · [Image complète en 0.8.9](docs/neo/camera5-089.png) · [Image complète en 0.8.10](docs/neo/camera5-0810.png)

La vidéo s’ouvre sur le circuit 25, avec le premier pilote à 99 km/h et le second à 102 km/h. Le ralenti montre le braquage, puis les deux écrans défilent à vitesse normale de nuit et de jour. Sur les 3 600 images comparées sous Geolith, les deux séquences solo sont identiques. En duo, les écarts se limitent aux voitures des pilotes.

## Phares, reliefs et parallaxe · 0.8.8 et 0.8.9

[Comparer les panoramas et les phares en vidéo](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.10/Lotus-0.8.9-comparatif.mp4)

La version 0.8.9 a introduit les **phares directionnels** sur le circuit 25. La projection des faisceaux suit le braquage de chaque voiture. La vue Arcade reçoit [neuf nouvelles poses](docs/Sketchfab.md) tirées du modèle 3D, à l’échelle de la voiture Amiga. Les 33 panoramas sont générés en Rust. Chaque relief emploie 30 couleurs et défile trois fois plus vite que le ciel.

| Vue Arcade | Avant | Après |
| --- | --- | --- |
| Circuit 01 | ![Ancienne voiture](docs/neo/old-solo.png) | ![Nouveau braquage](docs/neo/arcade-solo-384.png) |
| Circuit 04 | ![Ancien duo](docs/neo/old-duo.png) | ![Deux livrées](docs/neo/arcade-duo-grid.png) |
| Circuit 25 | ![Témoin sans phares](docs/neo/unlit.png) | ![Phares orientés](docs/neo/night-solo-384.png) |

| Circuit 25 · À gauche | Dans l’axe | À droite |
| --- | --- | --- |
| ![Gauche](docs/neo/night-solo-403.png) | ![Centre](docs/neo/night-solo-116.png) | ![Droite](docs/neo/night-solo-384.png) |

La caméra de poursuite reste haute en solo et se rapproche du sol à deux. Le jeu conserve les vingt couleurs de carrosserie dans une région graphique de 32 Mio.

Le jeu propose 33 circuits, 20 voitures, deux tours par course et cinq caméras. Le solo occupe les 320 × 224 pixels. À deux, chaque joueur dispose de 320 × 112 pixels et peut changer de vue indépendamment. Les deux versions sont muettes. La conduite reste en adhérence, sans drift ni frein à main.

## Sur Neo Geo

| Écran titre | Circuit 01 | Circuit 04 à deux |
| --- | --- | --- |
| ![Titre de la ROM](docs/neo/title.png) | ![Course en solo](docs/neo/race1.png) | ![Deux joueurs](docs/neo/duel4.png) |

Ces images proviennent de la ROM exécutée sous Geolith en mode MVS. Les captures de la [galerie Windows](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.10/Vues.html) montrent séparément le rendu logiciel.

| Commande | Au menu | En course |
| --- | --- | --- |
| Gauche / droite | Choisir le circuit | Braquer |
| A | Départ | Accélérer |
| B | Un ou deux joueurs | Freiner |
| C | Crédits | Changer la vue de son pilote |
| D | Aide | Pause ou reprise pour le premier joueur |

En pause, B ramène au menu. Après l’arrivée, A passe au circuit suivant et B revient au menu. La boîte de vitesses est automatique.

Les essais avec commandes programmées ont couvert les 33 courses en solo et en duo jusqu’à l’arrivée. Sous Geolith MVS, la ROM affiche en moyenne **49,99 images/s en solo** et **49,97 images/s en duo**. La cartouche reste à tester sur console et NeoSD physiques. [Compilation, commandes et vérifications](neo/README.md).

### Différences entre les versions

La cartouche utilise des tuiles préparées à partir des ressources de la version Rust. Le 68000 met à jour le trafic, les collisions, le braquage, le classement et les caméras. La route combine courbure, hauteur de l’horizon et défilement horizontal. Le moteur classe jusqu’à dix adversaires proches en solo, cinq en duo et trois en duo avec le tableau de bord. Le nombre affiché dépend des colonnes disponibles et de la largeur des voitures. La vue Haute réduit la taille des voitures. Les instruments, les décors et l’organisation du menu sont adaptés à la console.

Windows conserve la projection ligne par ligne, le championnat avec cumul des points, la boîte manuelle en option, le parcours libre, Horizon + et la comparaison des rendus Amiga et Tribute.

## Voitures et caméras

Les vues Poursuite et Haute de la cartouche utilisent les poses du modèle rendu à 12° en solo et à 3° en duo. Les concurrents emploient la même inclinaison que le pilote de chaque vue. Vingt livrées distinguent les voitures. Les poses tiennent compte de la direction de la voie et du braquage. La force latérale suit désormais le sens des courbes à l’écran. Les vues Capot, Cockpit et Arcade complètent le choix.

| Poursuite | Haute | Capot |
| --- | --- | --- |
| ![Poursuite](docs/neo/solo-chase.png) | ![Haute](docs/neo/solo-high.png) | ![Capot](docs/neo/solo-hood.png) |
| **Cockpit** | **Arcade** | **Nuit** |
| ![Cockpit](docs/neo/solo-cockpit.png) | ![Arcade](docs/neo/solo-retro.png) | ![Nuit](docs/neo/race25.png) |

Les sprites dérivent du modèle [Lotus Esprit Turbo 1983 de esprit3d.website](https://sketchfab.com/3d-models/lotus-esprit-turbo-1983-886bcf8ce52f46e3b36115e01319ec44), sous [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). [Conversion en pixel art, palettes, ombres et feux](docs/Sketchfab.md).

## Jouer sous Windows

Lancer **windows/Lotus-the-tribute.exe**. Le jeu contient ses ressources. F5 et F6 changent la caméra de chaque joueur. Télécharger [Vues.html](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.10/Vues.html) pour comparer la vue Arcade en duo entre les versions 0.8.9 et 0.8.10, puis explorer les neuf braquages et les cinq caméras hors ligne.

| Windows 0.8.0 | Windows 0.8.10 |
| --- | --- |
| ![Trafic avant](docs/080-pack0.png) | ![Trafic après](pack0.png) |
| ![Duo avant](docs/080-twins.png) | ![Duo après](twins.png) |

![Vingt livrées](colors.png)

## Historique des graphismes Windows en 0.7.0

La version 0.7.0 active le rendu Tribute au lancement. Les silhouettes et les masques de la disquette servent de base aux nouvelles carrosseries. Les reflets du vitrage, les feux segmentés, les livrées et les détails de la face arrière sont calculés dans [art.rs](src/art.rs). La palette reste limitée à quatre bits par composante pour les dessins en course. Les instruments conservent leur aspect Amiga.

Les panoramas combinent les reliefs d’origine avec des silhouettes lointaines supplémentaires, des nuages, un soleil ou des étoiles. Les nouvelles miniatures dessinées sur une grille de 24 colonnes représentent des palmiers, des sapins, des cactus et des rochers. Elles suivent la perspective des panneaux et le même masquage par les crêtes.

**F4** alterne entre les deux styles. **F3** modifie indépendamment la distance de vue. Pour comparer à l’arrêt, appuyer sur P en course ou utiliser le parcours libre F2. Le comparateur Avant-Apres.html contient 74 positions et 10 vues de course. Les 74 positions sont également disponibles avec Horizon +. Les paires montrent à gauche la 0.6.1 et à droite la 0.7.0.

## Avant et après

**À gauche, la 0.6.1. À droite, la 0.7.0.** Chaque paire conserve la même caméra, les mêmes positions de voitures et le même braquage.

### Circuit 01 · Départ en peloton

![Nouvelles livrées et sapins en bord de piste](Duel-racefalse180.png)

### Circuit 02 · Virage du désert

![Nouveaux reflets sur la voiture et végétation du désert](Duel-1-480.png)

### Circuit 04 · Dépassement au couchant

![Palmiers, nuages et carrosseries au couchant](Duel-3-360.png)

### Circuit 25 · Course de nuit

![Feux arrière, ciel étoilé et relief nocturne](Duel-24-480.png)

Pour examiner les détails à ton rythme, télécharge [Avant-Apres.html](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.10/Avant-Apres.html) et ouvre-le dans ton navigateur. Le volet coulissant superpose les deux rendus. Les 164 vues de contrôle ont été vérifiées pixel par pixel avec le moteur de la 0.6.1.

## Compiler sous Windows

Installer [Rust pour Windows](https://rustup.rs/) avec la cible x64 MSVC et les outils de compilation Visual C++. Dans PowerShell, depuis la racine du dépôt, exécuter les commandes suivantes.

~~~powershell
./build.ps1 -Test
& './dist/Lotus Esprit Turbo Challenge - the tribute.exe'
~~~

Le premier lancement de Cargo télécharge les dépendances verrouillées. Pour compiler directement, utiliser `cargo build --release --locked`. Les menus Arcade sont activés par défaut. L’option Cargo `--no-default-features` permet de tester les menus dessinés en Rust. L’argument facultatif `-Adf` du script sert à réextraire la banque depuis une disquette compatible. Voir les [notes techniques](docs/validation.md).

## Commandes Windows

Appuyer deux fois sur Entrée pour lancer une course. Pour jouer à deux, choisir Settings, modifier Players, revenir avec Échap puis choisir Play Game.

| Action | Commande |
| --- | --- |
| Navigation, validation, retour | Flèches, Entrée, Échap |
| Pilote 1, rapports manuels | Flèches, C et V |
| Pilote 2, rapports manuels | ZQSD, R et T |
| Pause, abandon | P, Échap |
| Parcours libre depuis l’accueil | F2, haut et bas pour le circuit, gauche et droite pour avancer ou reculer |
| Portée normale ou Horizon + | F3 |
| Rendu Amiga ou Tribute en vue Arcade | F4 |
| Vues du joueur 1 et du joueur 2 | F5 et F6 |

## Code et validation Windows

- [Menus](src/lib.rs), [simulation et classement](src/race.rs), [projection de la route](src/projection.rs), [rendu](src/video.rs) et [fenêtre Windows](src/main.rs).
- [Extraction locale](extract.rs), [bibliothèque video68](vendor/video68/README.md) et [exports IR68](ir68/README.md).
- [Mesures, protocole, limites et crédits](docs/validation.md), [résultats par image](mesures/images.csv) et [relief des circuits](Relief.csv).

En mode Amiga, sur le circuit 02, 200 des 314 vues natives sont entièrement identiques aux captures de référence. Le banc rejoue les coordonnées Amiga et les données des instruments. Il ne valide ni le comportement autonome des adversaires ni les modes étendus.

Avec Python 3.9 ou plus récent, la première commande vérifie les tableaux publiés sans ressources du jeu. Après la construction, les suivantes comparent les empreintes des rendus locaux avec celles de la version 0.6.1.

~~~powershell
py -X utf8 tools/verify_render.py
$env:FRAMES = (Resolve-Path dist).Path
cargo test --release --locked same_passages
py -X utf8 tools/verify_render.py --frames dist
~~~

## Crédits et historique

Jeu original de Shaun Southern et Andrew Morris, édité par Gremlin en 1990. Adaptation Arcade réalisée par Pierre C. avec Codex. Les ressources d’origine restent celles de leurs auteurs respectifs.

Cette version remplace l’étude Lotus / Venturi à la racine du dépôt. Les anciens outils NeoSD et atlas ainsi que leurs notes restent accessibles dans [la dernière révision de l’étude](https://github.com/mindofillusion/lotus-esprit-neogeo/tree/e73b41d0701c89827cb49e0104d1a2e4199d39ac).
