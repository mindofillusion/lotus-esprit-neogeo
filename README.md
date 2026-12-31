# Lotus Esprit Turbo Challenge : the tribute

**Neo Geo · 0.8.14 en essai local · Rust et IR68**

Les cinq rapports et la courbe de couple de la Turbo SE déterminent désormais l’accélération des vingt voitures. Les vues Capot et Cockpit utilisent en solo la perspective du joueur 1 en duo. Le [module de projection de lumière IR68](neo/ir68/README.md) calcule la forme des faisceaux nocturnes.

| Capot · Circuit 01 | Phares relevés · Circuit 25 | Cockpit · Circuit 25 |
| --- | --- | --- |
| ![Capot de jour](docs/neo/bonnet-0814.png) | ![Projection des phares](docs/neo/lamps-0814.png) | ![Combiné et volant](docs/neo/cockpit-0814.png) |

Le moteur des deux pilotes est synthétisé par le YM2610. La modulation du quatre-cylindres, la montée du turbo et le souffle au lever de pied suivent le régime et la charge. Le réglage tient compte de la courbe de couple et des cinq rapports de la Turbo SE. [Fonctionnement et contrôles](neo/README.md)

### Dernière version publique · 0.8.12

[**Télécharger la ROM .neo**](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.12/Lotus-the-tribute.neo) · [ROM et sources](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.12/Lotus-the-tribute-0.8.12-NeoGeo.zip) · [Empreintes SHA-256](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.12/SHA256SUMS.txt) · [Démonstration vidéo](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.12/Lotus-0.8.12-Neo-Geo.mp4) · [Guide technique](neo/README.md)

33 circuits, 20 voitures et deux tours par course. Le solo occupe tout l’écran en 320 × 224 pixels. En duo, chaque pilote dispose de 320 × 112 pixels et choisit sa caméra indépendamment. La 0.8.12 est muette.

| Écran titre | Circuit 01 | Circuit 04 à deux |
| --- | --- | --- |
| ![Titre de la ROM](docs/neo/title.png) | ![Course en solo](docs/neo/race1.png) | ![Deux joueurs](docs/neo/duel4.png) |

## Collisions et performances · 0.8.12

Les vingt voitures ont maintenant une empreinte trapézoïdale au sol. La longueur, la largeur du nez et le braquage interviennent à chaque pas de course. Lors du rapprochement de la verte et de la mauve, les deux voitures restent distinctes sans changement de stratégie des adversaires.

![Même départ contrôlé sur le circuit 25, avant et après correction](docs/neo/contacts.png)

[Simulateur de contact à télécharger et ouvrir localement](docs/neo/contacts.html) · [Protocole de comparaison](neo/README.md)

Deux optimisations du générateur de code IR68 accélèrent les contacts et le dessin des concurrents. Sous Geolith MVS, la moyenne des 33 circuits atteint **49,998 images/s en solo** et **49,999 en duo**. Les 139 226 rafraîchissements comparés à commandes identiques avec la 0.8.11 donnent les mêmes états de course, palettes et données vidéo. Les mesures sur console physique restent à faire.

![Débit moyen par circuit sous Geolith MVS](docs/neo/debit-0812.svg)

## Commandes

| Commande | Au menu | En course |
| --- | --- | --- |
| Gauche / droite | Choisir le circuit | Braquer |
| A | Départ | Accélérer |
| B | Un ou deux joueurs | Freiner |
| C | Crédits | Changer la vue de son pilote |
| D | Aide | Pause ou reprise pour le premier joueur |

En pause, B ramène au menu. Après l’arrivée, A passe au circuit suivant et B revient au menu. La boîte de vitesses est automatique.

## Voitures et caméras

Les vues Poursuite et Haute de la cartouche utilisent les poses du modèle rendu à 12° en solo et à 3° en duo. Les concurrents emploient la même inclinaison que le pilote de chaque vue. Vingt livrées distinguent les voitures. Les poses tiennent compte de la direction de la voie et du braquage. La force latérale suit désormais le sens des courbes à l’écran. Les vues Capot, Cockpit et Arcade complètent le choix.

| Poursuite | Haute | Capot |
| --- | --- | --- |
| ![Poursuite](docs/neo/solo-chase.png) | ![Haute](docs/neo/solo-high.png) | ![Capot](docs/neo/solo-hood.png) |
| **Cockpit** | **Arcade** | **Nuit** |
| ![Cockpit](docs/neo/solo-cockpit.png) | ![Arcade](docs/neo/solo-retro.png) | ![Nuit](docs/neo/race25.png) |

Les sprites dérivent du modèle [Lotus Esprit Turbo 1983 de esprit3d.website](https://sketchfab.com/3d-models/lotus-esprit-turbo-1983-886bcf8ce52f46e3b36115e01319ec44), sous [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). [Conversion en pixel art, palettes, ombres et feux](docs/Sketchfab.md).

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

## Construire la ROM

Sur Linux avec l’atelier IR68 et Pasmo installés, lancer depuis la racine du dépôt.

~~~bash
export IR68_KIT=/chemin/vers/atelier
bash neo/build.sh
~~~

Le script prépare les tuiles et les circuits avec Rust, compile le programme pour le MC68000 et produit `target/neo/Lotus-the-tribute.neo`. Les banques graphiques sont incluses. [Prérequis, tests et structure de la cartouche](neo/README.md#chaîne-de-compilation) · [Générateur de code local](neo/codegen/race68.py)

## Crédits

Projet indépendant dirigé par [mindofillusion](https://github.com/mindofillusion), développé avec Codex, l’agent de programmation d’OpenAI.

Jeu original de Shaun Southern et Andrew Morris, édité par Gremlin en 1990. Les ressources d’origine restent celles de leurs auteurs respectifs.
