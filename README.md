# Lotus Esprit Turbo Challenge : the tribute

**Neo Geo · Rust et IR68 · 0.8.24**

[**Télécharger la ROM .neo**](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.24/Lotus-the-tribute.neo) · [Sources, documentation et mesures](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.24/Lotus-0.8.24-Sources.zip) · [Notes de version](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/tag/v0.8.24) · [Empreintes SHA-256](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.24/SHA256SUMS.txt)

33 circuits, 20 voitures, deux tours par course. Le solo occupe tout l’écran en 320 × 224 pixels. En duo, chaque pilote choisit indépendamment sa caméra.

## Comparatifs avec l’Amiga 500

Les vidéos reprennent les mêmes commandes avec les adversaires en piste. Elles sont muettes pour faciliter la comparaison visuelle. La ROM inclut les moteurs et la musique.

| Film | Durée | À observer |
| --- | ---: | --- |
| [Bordures · 0.8.24](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.24/Lotus-0.8.24-Bordures.mp4) | 34 s | Accélération, pleine vitesse à 11 s et duo à 21 s |
| [Défilement et décors · 0.8.23](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.24/Lotus-0.8.23-Italie.mp4) | 44 s | Apparition des panneaux et des arbres, avec une loupe sur l’horizon |
| [Trafic et contacts · 0.8.22](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.24/Lotus-0.8.22-Amiga-NeoGeo.mp4) | 2 min 29 s | Deux tours en solo, puis les passages en duo et les contacts au ralenti |

## Bordures en 0.8.24

Les bandes rouges et blanches sont deux fois plus courtes en solo et en duo. La vitesse de la voiture, les pointillés et les décors conservent le même rythme. [Comparaison et mesures](neo/validation-0824.md)

[![Bordures à pleine vitesse](docs/neo/0824/vitesse.png)](docs/neo/0824/vitesse.png)

[Accélération en solo](docs/neo/0824/solo.png) · [Écran partagé](docs/neo/0824/duo.png) · [Vérification des pixels](mesures/0824/bordures.csv)

## Défilement et visibilité en 0.8.23

Sur le circuit italien, les bandes au sol défilent 2,86 fois plus vite à vitesse égale. La projection examine huit segments de piste devant le pilote. Au départ, les premiers panneaux des stands deviennent visibles 3,36 s plus tôt en solo et près de quatre secondes plus tôt en duo. Les [mesures](neo/validation-0823.md) portent sur des commandes identiques avec le trafic actif.

[![Italie en solo avec un agrandissement du point de fuite](docs/neo/0823/solo.png)](docs/neo/0823/solo.png)

[Arbres](docs/neo/0823/arbres.png) · [Pleine vitesse](docs/neo/0823/vitesse.png) · [Duo](docs/neo/0823/duo.png)

## Italie avec les adversaires en 0.8.22

La 0.8.22 recale le départ du second joueur, les contacts de bord de piste et la lecture du sol en écran partagé. La projection et les collisions utilisent désormais les mêmes emplacements pour les panneaux et les obstacles.

| Solo · 19 adversaires | Duo · 18 adversaires |
| --- | --- |
| [![Panneaux et trafic](docs/neo/0822/solo.png)](docs/neo/0822/solo.png) | [![Premier virage](docs/neo/0822/duo.png)](docs/neo/0822/duo.png) |

Sur les deux tours du test solo, les 3 898 relevés du pilote concordent avec les mesures sur Amiga. La position des adversaires et les conditions d’arrivée présentent encore des écarts. En duo, à 22,90 s dans l’essai en courbe, [J2 rejoint J1](docs/neo/0822/contact.png) et ressort à 91 km/h sur Amiga contre 146 km/h sur Neo Geo. La [fiche de validation](neo/validation-0822.md) détaille les essais et les écarts mesurés.

## Musique et moteurs

**Turbo Injection** accompagne les circuits de jour et **Midnight Express** le circuit de nuit. Les deux projets [Tracker68](neo/music) utilisent le profil instrumental du YM2610. Les jalons permettent de reprendre une phrase ou de bifurquer vers une autre section pendant que les moteurs restent actifs. [Fonctionnement d’Audio68](https://github.com/mindofillusion/ir68/blob/66bb646bebd8c97d8ccbf876d7a0363a1b8bfe61/neogeo/port/audio68/Interactif.md) · [Tests de jour](mesures/0824/day.log) · [Tests de nuit](mesures/0824/night.log)

## Cadence de la 0.8.24

| Essai sous Geolith MVS | Circuits | Images par seconde en moyenne |
| --- | ---: | ---: |
| Solo | 33 | 49,9986 |
| Duo avec changements de caméra | 33 | 50,0521 |
| Deux cockpits | 33 | 50,0014 |

[Changements de page sous Geolith](mesures/0824/fps.csv) · [Cycles sous Musashi](mesures/0824/cpu.csv) · [Capacité logique de la cartouche](mesures/0824/mvs.log)

Les [optimisations IR68 de Lotus](neo/validation-0824.md#optimisations-ir68) réduisent de 17,23 % le total des cycles mesurés sur 66 essais par rapport à la compilation générique de la même version. Le pic passe de 234 168 à 201 790 cycles pour un budget de 202 752. Ces résultats ont été obtenus en émulation.

## Commandes

| Commande | Au menu | En course |
| --- | --- | --- |
| Gauche / droite | Choisir le circuit | Braquer |
| A | Départ | Accélérer |
| B | Un ou deux joueurs | Freiner |
| C | Crédits | Changer la vue de son pilote |
| D | Aide | Pause ou reprise pour le premier joueur |

En pause, B ramène au menu. Après l’arrivée, A passe au circuit suivant et B revient au menu. La boîte de vitesses est automatique.

Les sprites dérivent du modèle [Lotus Esprit Turbo 1983 de esprit3d.website](https://sketchfab.com/3d-models/lotus-esprit-turbo-1983-886bcf8ce52f46e3b36115e01319ec44), sous [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). [Conversion en pixel art, palettes, ombres et feux](docs/Sketchfab.md).

<details>
<summary>Comparatifs et mesures des éditions précédentes</summary>

### 0.8.21 · Départs et contacts

[Vidéo solo](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.21/Lotus-Collisions-Amiga-NeoGeo.mp4) · [Dossier de validation](neo/validation-0821.md)


## Cockpit duo · de la 0.8.14 à la 0.8.16

**À gauche, la 0.8.14. À droite, la 0.8.16.** Les deux pilotes roulent à 130 km/h au même endroit sur le circuit 01. Le combiné reprend les proportions du solo à 40 %, avec cinq cadrans et deux rangées de boutons. Il touche le bas de chaque vue. Le volant animé reste en solo.

![Comparaison des deux versions à 130 km/h](docs/neo/duo-0814-0816.png)

Sur le circuit 08, l’essai intermédiaire avec le combiné seul figure à gauche et le résultat publié à droite. Deux tuiles occupent **256 octets** et prolongent le tableau de bord des quatre côtés.

![Essai sans garnitures et résultat final](docs/neo/duo-comparatif-0816.png)

## Mémoire et cadence · 0.8.16

[IR68](https://github.com/mindofillusion/ir68/blob/70090b8dbbb36fa4b53f53b06189f5cd77dd2313/neogeo/port/ir68_2d/tile_pages.md) partage les tuiles de route, les éclairages embarqués et les ciels. La banque graphique passe de **32 à 16 Mio** avec 11 777 152 octets utilisés. La ROM passe de 35 917 824 à 19 140 608 octets. Le contrôle de capacité MVS est logiciel. La cartouche reste à tester sur matériel réel.

| Geolith MVS · 33 circuits par série | Moyenne |
| --- | ---: |
| [Solo](docs/neo/solo-0816.log) | 49,996 images/s |
| [Duo avec changements de caméra](docs/neo/duo-0816.log) | 50,005 images/s |
| [Duo avec les deux cockpits](docs/neo/fixed-0816.log) | 50,006 images/s |

Les moyennes incluent les baisses ponctuelles. [Comparaison des tuiles, gestion de la mémoire et protocole de mesure](neo/validation-0816.md)

## Capot et Cockpit · de la 0.8.12 à la 0.8.14

Les deux vues embarquées reprennent en solo la hauteur de caméra du premier joueur en duo. Les captures du circuit 01 permettent de comparer le cadrage et les instruments. La vitesse et la position des adversaires varient entre les versions.

| Vue | 0.8.12 | 0.8.14 |
| --- | --- | --- |
| Capot | ![Ancien capot](docs/neo/hood-0812.png) | ![Capot plongeant avec grilles](docs/neo/solo-hood.png) |
| Cockpit | ![Ancien combiné](docs/neo/cockpit-0812.png) | ![Combiné à aiguilles et volant mobile](docs/neo/solo-cockpit.png) |

Dans la 0.8.14, le volant de chaque pilote suit le braquage sur neuf positions, de −24° à +24°. Le compte-tours et le compteur de vitesse ont chacun leur aiguille. En duo, le repère jaune reste visible sur le haut de la jante.

![Braquage à gauche, en ligne droite et à droite](docs/neo/steering.png)

## Bordures et contacts dans les deux vues · 0.8.14

Chaque paire montre le même instant en Poursuite à gauche et en Cockpit à droite. La limite extérieure de la bordure tient compte de la demi-largeur de la voiture. Les contacts conservent les mêmes trapèzes orientés dans toutes les vues.

| Passage | Poursuite et Cockpit · 0.8.14 |
| --- | --- |
| Bord gauche | ![Franchissement de la bordure](docs/neo/compare-edges.png) |
| Approche arrière | ![Voiture bleue devant le pilote](docs/neo/compare-rear.png) |
| Contact latéral | ![Deux voitures côte à côte](docs/neo/compare-side.png) |

![Braquages opposés des deux joueurs](docs/neo/compare-duo.png)

[**Voir le comparatif au ralenti ×3 en solo et en duo**](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.14/Lotus-0.8.14-Volant-et-contacts.mp4) · [Mesures des 66 courses](docs/neo/chase-cockpit.csv)

Sous Musashi, les états de course concordent sur 166 752 rafraîchissements, hors sélection de caméra. Sous Geolith, la moyenne des 33 circuits atteint **49,996 images/s en solo** et **49,946 en duo**, avec des baisses ponctuelles. [Conditions de mesure et journaux](neo/README.md)

## Éclairage et moteur · 0.8.14

De nuit, le capot s’assombrit et les phares se relèvent. Les deux faisceaux s’étalent sur la chaussée et suivent le braquage. [Projection dans le jeu](neo/ir68/README.md) · [Module public IR68](https://github.com/mindofillusion/ir68/blob/7ea45fa44e6a3498849db7a33590f82d9e41353f/neogeo/port/ir68_3d/ground_light.md)

| Capot de nuit · circuit 25 | Capot en duo | Cockpit en duo |
| --- | --- | --- |
| ![Phares relevés](docs/neo/lamps-0814.png) | ![Capot du joueur 1](docs/neo/two-hood.png) | ![Combinés du circuit 01](docs/neo/cockpit-duo-0816.png) |

Les vingt voitures utilisent les cinq rapports de la Turbo SE et ses courbes de couple et de puissance pour calculer leur accélération. Pour chaque pilote, le YM2610 synthétise le quatre-cylindres, le sifflement du turbo et le souffle au lever de pied. Aucun son moteur échantillonné dans la cartouche. La musique en course est prévue pour une prochaine étape.

[Écouter le moteur en solo puis en duo (WAV)](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.14/Lotus-0.8.14-YM2610.wav) · [Pilote Z80](neo/engine.asm) · [Modèle moteur](neo/motor.rs)

## Collisions et performances · 0.8.12

Les vingt voitures ont maintenant une empreinte trapézoïdale au sol. La longueur, la largeur du nez et le braquage interviennent à chaque pas de course. Lors du rapprochement de la verte et de la mauve, les deux voitures restent distinctes sans changement de stratégie des adversaires.

![Même départ contrôlé sur le circuit 25, avant et après correction](docs/neo/contacts.png)

[Simulateur de contact à télécharger et ouvrir localement](docs/neo/contacts.html) · [Protocole de comparaison](neo/README.md)

Deux optimisations du générateur de code IR68 accélèrent les contacts et le dessin des concurrents. Sous Geolith MVS, la moyenne des 33 circuits atteint **49,998 images/s en solo** et **49,999 en duo**. Les 139 226 rafraîchissements comparés à commandes identiques avec la 0.8.11 donnent les mêmes états de course, palettes et données vidéo. Les mesures sur console physique restent à faire.

![Débit moyen par circuit sous Geolith MVS](docs/neo/debit-0812.svg)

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

</details>

## Construire la ROM

Avec le kit Linux, les [sources publiques d’IR68 vérifiées](https://github.com/mindofillusion/ir68/tree/4103fe0385fb21311bb95a1b6e5450f3c26711ae/neogeo) et Pasmo, la compilation reproduit la ROM publiée octet par octet. Voir les [versions des outils et le détail de la correction](neo/validation-0821.md#reproduire-la-rom-publiée-avec-ir68-public). Depuis la racine du jeu, avec le dépôt IR68 voisin, lancer les commandes suivantes.

~~~bash
export IR68_KIT=/chemin/vers/le/kit
export IR68_SOURCE="$(cd ../ir68/neogeo && pwd)"
bash neo/build.sh
sha256sum -c neo/rom-0824.sha256
~~~

Le script prépare les tuiles et les circuits avec Rust, compile le programme pour le MC68000 et produit `target/neo/Lotus-the-tribute.neo`. Les banques graphiques sont incluses. [Prérequis, tests et structure de la cartouche](neo/README.md#chaîne-de-compilation) · [Générateur de code local](neo/codegen/race68.py)

## Crédits

Projet indépendant dirigé par [mindofillusion](https://github.com/mindofillusion), développé avec Codex, l’agent de programmation d’OpenAI.

Jeu original de Shaun Southern et Andrew Morris, édité par Gremlin en 1990. Les ressources d’origine restent celles de leurs auteurs respectifs.

## Licence

Le code et la documentation propres au portage Neo Geo sont distribués sous [licence MIT](LICENSE). Les éléments du jeu Amiga et les autres ressources tierces conservent leurs droits respectifs. Le [modèle 3D de la Lotus et ses adaptations](docs/Sketchfab.md) restent soumis aux conditions de la [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
