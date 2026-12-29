# Lotus Esprit Turbo Challenge : the tribute

**Version 0.6.1 · Windows x64 · Rust et IR68**

Cette réécriture reprend les circuits et le rendu de la version Amiga avec une présentation Arcade. La course utilise tout le cadre de 320 × 224 pixels en solo et deux vues de 320 × 112 à deux. La grille compte vingt voitures. F3 active Horizon + avec une distance de vue accrue et des groupes de décors supplémentaires.

Le programme Windows est jouable et muet. Le dépôt fournit aussi 18 routines exportées pour Motorola 68000. La ROM Neo Geo reste à construire et à valider sur matériel.

## Construire et jouer

Installer [Rust pour Windows](https://rustup.rs/) avec la cible x64 MSVC et les outils de compilation Visual C++. Ouvrir PowerShell à la racine des sources. Le premier lancement de Cargo télécharge les dépendances verrouillées.

Le dépôt public ne contient ni disquette, ni graphismes extraits, ni exécutable qui les embarque. Fournir une image ADF décompressée de 901 120 octets de l’édition Angels. Le script contrôle son empreinte avant de la lire. L’ADF reste intact.

~~~powershell
./build.ps1 -Adf 'D:\Amiga\Lotus.adf' -Test
& './dist/Lotus Esprit Turbo Challenge - the tribute.exe'
~~~

Cette commande produit des menus dessinés en Rust avec la signature manuscrite « the tribute ». Pour retrouver également le logo et les quatre écrans de la version Arcade, fournir le dossier data du paquet Arcade 0.6.1 contenant ui0.rgb à ui3.rgb. Le script vérifie les quatre fichiers et active la fonctionnalité Cargo arcade-ui.

~~~powershell
./build.ps1 -Adf 'D:\Amiga\Lotus.adf' -ArcadeData 'D:\Arcade\tribute\data' -Test
~~~

Les deux configurations utilisent les mêmes circuits, véhicules et instruments en course. Si la vérification échoue, contrôler l’édition de la disquette et la provenance des écrans dans les [notes techniques](docs/validation.md). Les données locales sont intégrées à la compilation. Après un changement de ressources, relancer le script.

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
