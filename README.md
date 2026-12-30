# Lotus Esprit Turbo Challenge : the tribute

**Version 0.6.1 · Windows x64 · Rust et IR68**

Cette réécriture reprend les circuits et le rendu de la version Amiga avec une présentation Arcade. La course utilise tout le cadre de 320 × 224 pixels en solo et deux vues de 320 × 112 à deux. La grille compte vingt voitures. F3 active Horizon + avec une distance de vue accrue et des groupes de décors supplémentaires.

Le programme Windows est jouable et muet. Le dépôt fournit aussi 18 routines exportées pour Motorola 68000. La ROM Neo Geo reste à construire et à valider sur matériel.

## Jouer sous Windows

[Télécharger le jeu pour Windows x64](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.6.1/Lotus-the-tribute.exe) · [Paquet complet avec sources et comparateur](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.6.1/Lotus-the-tribute-0.6.1.zip)

Lancer **Lotus-the-tribute.exe**. Les données de course et les quatre écrans Arcade sont intégrés. Aucune disquette ni installation de Rust n’est nécessaire pour jouer.

![Accueil Arcade avec la signature the tribute](Accueil.png) ![Course en solo](Course.png)

## Évolution des graphismes

**Les graphismes d’origine de la version Amiga seront progressivement remplacés par des versions améliorées dans un futur proche.** La version 0.6.1 utilise encore les dessins d’origine pour les voitures, les instruments et les décors. Le mode **Horizon +** (F3) étend déjà la distance de vue et enrichit les bords de piste en réutilisant ces éléments.

| Vue de référence | Horizon + au même endroit |
| --- | --- |
| ![Virage en vue de référence](Virage.png) | ![Décors supplémentaires dans le même virage](Horizon.png) |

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
| Vue de référence ou Horizon + | F3 |

## Code et validation

- [Menus](src/lib.rs), [simulation et classement](src/race.rs), [projection de la route](src/projection.rs), [rendu](src/video.rs) et [fenêtre Windows](src/main.rs).
- [Extraction locale](extract.rs), [bibliothèque video68](vendor/video68/README.md) et [exports IR68](ir68/README.md).
- [Mesures, protocole, limites et crédits](docs/validation.md), [résultats par image](mesures/images.csv) et [relief des circuits](Relief.csv).

Sur le circuit 02, 200 des 314 vues natives sont entièrement identiques aux captures de référence. Le banc rejoue les coordonnées Amiga et les données des instruments. Il ne valide ni le comportement autonome des adversaires ni les modes étendus.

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
