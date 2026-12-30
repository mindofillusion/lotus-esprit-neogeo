# Lotus Esprit Turbo Challenge : the tribute

**0.8.7 · Neo Geo et Windows x64 · Rust et IR68**

[ROM Neo Geo .neo](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.7/Lotus-the-tribute.neo) · [Vidéo de la ROM sous Geolith](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.7/Lotus-0.8.7-Neo-Geo.mp4) · [Windows x64](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.7/Lotus-the-tribute.exe) · [Archive avec sources](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.7/Lotus-the-tribute-0.8.7.zip) · [Empreintes SHA-256](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.7/SHA256SUMS.txt)

La première cartouche jouable du projet propose 33 circuits, 20 voitures, deux tours par course et cinq caméras. Le solo occupe les 320 × 224 pixels. À deux, chaque joueur dispose de 320 × 112 pixels et peut changer de vue indépendamment. Les deux versions sont muettes. La conduite reste en adhérence, sans drift ni frein à main.

## Sur Neo Geo

| Écran titre | Circuit 01 | Circuit 04 à deux |
| --- | --- | --- |
| ![Titre de la ROM](docs/neo/title.png) | ![Course en solo](docs/neo/race1.png) | ![Deux joueurs](docs/neo/duel4.png) |

Ces images proviennent de la ROM exécutée sous Geolith en mode MVS. Les captures de la [galerie Windows](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.7/Vues.html) montrent séparément le rendu logiciel.

| Commande | Au menu | En course |
| --- | --- | --- |
| Gauche / droite | Choisir le circuit | Braquer |
| A | Départ | Accélérer |
| B | Un ou deux joueurs | Freiner |
| C | Crédits | Changer la vue de son pilote |
| D | Aide | Pause ou reprise pour le premier joueur |

En pause, B ramène au menu. Après l’arrivée, A passe au circuit suivant et B revient au menu. La boîte de vitesses est automatique.

Les essais avec commandes programmées ont couvert les 33 courses en solo et le circuit 04 en duo jusqu’à l’arrivée. La cartouche reste à tester sur console et NeoSD physiques. [Compilation, commandes et vérifications](neo/README.md).

### Différences entre les versions

La cartouche utilise des tuiles préparées à partir des ressources de la version Rust. Le 68000 met à jour le trafic, les collisions, le braquage, le classement et les caméras. La route utilise des paliers de courbure, de pente et de position latérale. L’affichage limite le nombre de concurrents proches à cinq par vue, ou trois en vue embarquée. La vue Haute réduit la taille des voitures. Les instruments, les décors et l’organisation du menu sont adaptés à la console.

Windows conserve la projection ligne par ligne, le championnat avec cumul des points, la boîte manuelle en option, le parcours libre, Horizon + et la comparaison des rendus Amiga et Tribute.

## Voitures et caméras

Les vues Poursuite et Haute emploient la même élévation de 12° pour le pilote et les concurrents. Vingt livrées distinguent les voitures. Les poses tiennent compte de la direction de la voie et du braquage. La force latérale suit désormais le sens des courbes à l’écran. Les vues Capot, Cockpit et Arcade complètent le choix.

| Poursuite | Haute | Capot |
| --- | --- | --- |
| ![Poursuite](docs/neo/solo-chase.png) | ![Haute](docs/neo/solo-high.png) | ![Capot](docs/neo/solo-hood.png) |
| **Cockpit** | **Arcade** | **Nuit** |
| ![Cockpit](docs/neo/solo-cockpit.png) | ![Arcade](docs/neo/solo-retro.png) | ![Nuit](docs/neo/race25.png) |

Les sprites dérivent du modèle [Lotus Esprit Turbo 1983 de esprit3d.website](https://sketchfab.com/3d-models/lotus-esprit-turbo-1983-886bcf8ce52f46e3b36115e01319ec44), sous [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). [Conversion en pixel art, palettes, ombres et feux](docs/Sketchfab.md).

## Jouer sous Windows

Lancer **windows/Lotus-the-tribute.exe**. Le jeu contient ses ressources. F5 et F6 changent la caméra de chaque joueur. Télécharger [Vues.html](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.7/Vues.html) pour feuilleter les neuf braquages et les vues solo et duo hors ligne.

| Windows 0.8.0 | Windows 0.8.7 |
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

Pour examiner les détails à ton rythme, télécharge Avant-Apres.html et ouvre-le dans ton navigateur. Le volet coulissant superpose les deux rendus. Les 164 vues de contrôle ont été vérifiées pixel par pixel avec le moteur de la 0.6.1.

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
