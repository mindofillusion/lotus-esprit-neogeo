# Lotus Esprit Turbo Challenge : the tribute

**Neo Geo · Rust et IR68**

## Version locale 0.8.16

IR68 partage les tuiles de route, les éclairages embarqués et les ciels. La banque C occupe 11,23 Mio utiles sur 16 Mio. En émulation, les moyennes sur les 33 circuits atteignent 49,996 images/s en solo et 50,005 en duo avec changements de caméra.

Les deux combinés touchent le bas de chaque vue. Une même bande gris bleuté et beige prolonge le tableau de bord des deux côtés.

![Cockpit en duo](docs/neo/cockpit-duo-0816.png)

[Mesures, contrôle du rendu et guide de reproduction](neo/validation-0816.md) · [Cockpit duo de la 0.8.15](neo/validation-0815.md)

## Version publique 0.8.14

[**Télécharger la ROM .neo**](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.14/Lotus-the-tribute.neo) · [ROM et sources](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.14/Lotus-the-tribute-0.8.14-NeoGeo.zip) · [Sources seules](https://github.com/mindofillusion/lotus-esprit-neogeo/archive/refs/tags/v0.8.14.zip) · [SHA-256](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.14/SHA256SUMS.txt) · [Guide technique](neo/README.md)

33 circuits, 20 voitures et deux tours par course. Le solo occupe tout l’écran en 320 × 224 pixels. En duo, chaque pilote dispose de 320 × 112 pixels et choisit sa caméra avec **C**.

| Écran titre | Circuit 01 | Circuit 04 à deux |
| --- | --- | --- |
| ![Titre 0.8.14](docs/neo/title.png) | ![Course en solo](docs/neo/race1.png) | ![Deux joueurs](docs/neo/duel4.png) |

## Capot et Cockpit · de la 0.8.12 à la 0.8.14

Les deux vues embarquées reprennent en solo la hauteur de caméra du premier joueur en duo. Les captures du circuit 01 permettent de comparer le cadrage et les instruments. La vitesse et la position des adversaires varient entre les versions.

| Vue | 0.8.12 | 0.8.14 |
| --- | --- | --- |
| Capot | ![Ancien capot](docs/neo/hood-0812.png) | ![Capot plongeant avec grilles](docs/neo/solo-hood.png) |
| Cockpit | ![Ancien combiné](docs/neo/cockpit-0812.png) | ![Combiné à aiguilles et volant mobile](docs/neo/solo-cockpit.png) |

Le volant de chaque pilote suit le braquage sur neuf positions, de −24° à +24°. Le compte-tours et le compteur de vitesse ont chacun leur aiguille. En duo, le repère jaune reste visible sur le haut de la jante.

![Braquage à gauche, en ligne droite et à droite](docs/neo/steering.png)

## Bordures et contacts dans les deux vues

Chaque paire montre le même instant en Poursuite à gauche et en Cockpit à droite. La limite extérieure de la bordure tient compte de la demi-largeur de la voiture. Les contacts conservent les mêmes trapèzes orientés dans toutes les vues.

| Passage | Poursuite et Cockpit · 0.8.14 |
| --- | --- |
| Bord gauche | ![Franchissement de la bordure](docs/neo/compare-edges.png) |
| Approche arrière | ![Voiture bleue devant le pilote](docs/neo/compare-rear.png) |
| Contact latéral | ![Deux voitures côte à côte](docs/neo/compare-side.png) |

![Braquages opposés des deux joueurs](docs/neo/compare-duo.png)

[**Voir le comparatif au ralenti ×3 en solo et en duo**](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.14/Lotus-0.8.14-Volant-et-contacts.mp4) · [Mesures des 66 courses](docs/neo/chase-cockpit.csv)

Sous Musashi, les états de course concordent sur 166 752 rafraîchissements, hors sélection de caméra. Sous Geolith, la moyenne des 33 circuits atteint **49,996 images/s en solo** et **49,946 en duo**, avec des baisses ponctuelles. [Conditions de mesure et journaux](neo/README.md)

## Éclairage et moteur

De nuit, le capot s’assombrit et les phares se relèvent. Les deux faisceaux s’étalent sur la chaussée et suivent le braquage. [Projection dans le jeu](neo/ir68/README.md) · [Module public IR68](https://github.com/mindofillusion/ir68/blob/7ea45fa44e6a3498849db7a33590f82d9e41353f/neogeo/port/ir68_3d/ground_light.md)

| Capot de nuit · circuit 25 | Capot en duo | Cockpit en duo |
| --- | --- | --- |
| ![Phares relevés](docs/neo/lamps-0814.png) | ![Capot du joueur 1](docs/neo/two-hood.png) | ![Combiné compact du joueur 1](docs/neo/two-cockpit.png) |

Les vingt voitures utilisent les cinq rapports de la Turbo SE et ses courbes de couple et de puissance pour calculer leur accélération. Pour chaque pilote, le YM2610 synthétise le quatre-cylindres, le sifflement du turbo et le souffle au lever de pied. Aucun son moteur échantillonné dans la cartouche. La musique en course est prévue pour une prochaine étape.

[Écouter le moteur en solo puis en duo (WAV)](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.14/Lotus-0.8.14-YM2610.wav) · [Pilote Z80](neo/engine.asm) · [Modèle moteur](neo/motor.rs)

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
