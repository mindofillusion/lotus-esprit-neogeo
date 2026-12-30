# Lotus Esprit Turbo Challenge : the tribute

**Version 0.7.0 · Windows x64 · Rust et IR68**

Cette réécriture reprend les circuits et le rendu de la version Amiga avec une présentation Arcade. La course utilise tout le cadre de 320 × 224 pixels en solo et deux vues de 320 × 112 à deux. La grille compte vingt voitures. F3 active Horizon + avec une distance de vue accrue et des groupes de décors supplémentaires.

Le programme Windows est jouable et muet. Le dépôt fournit aussi 18 routines exportées pour Motorola 68000. La ROM Neo Geo reste à construire et à valider sur matériel.

## Jouer sous Windows

[Jeu Windows](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.7.0/Lotus-the-tribute.exe) · [Archive complète avec sources](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.7.0/Lotus-the-tribute-0.7.0.zip) · [Télécharger le comparatif interactif](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.7.0/Avant-Apres.html)

Lancer **windows/Lotus-the-tribute.exe**. Les données de course et les quatre écrans Arcade sont intégrés. Aucune disquette ni installation de Rust n’est nécessaire pour jouer.

![Départ du circuit 01](Course.png) ![Course en duo](Duo.png)

## Évolution des graphismes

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

## Commandes

Appuyer deux fois sur Entrée pour lancer une course. Pour jouer à deux, choisir Settings, modifier Players, revenir avec Échap puis choisir Play Game.

| Action | Commande |
| --- | --- |
| Navigation, validation, retour | Flèches, Entrée, Échap |
| Pilote 1, rapports manuels | Flèches, C et V |
| Pilote 2, rapports manuels | ZQSD, R et T |
| Pause, abandon | P, Échap |
| Parcours libre depuis l’accueil | F2, haut et bas pour le circuit, gauche et droite pour avancer ou reculer |
| Portée normale ou Horizon + | F3 |
| Rendu Amiga ou Tribute | F4 |

## Code et validation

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
