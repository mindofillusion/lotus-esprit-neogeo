# Cartouche Lotus 0.8.24

[Retour au jeu](../README.md) · [Bordures](validation-0824.md) · [Vitesse et visibilité](validation-0823.md) · [Essais solo et duo 0.8.22](validation-0822.md) · [Contacts et télémétrie](validation-0821.md) · [Conduite et volant](validation-0820.md)

Pour vérifier la version compilée, lancer depuis la racine du dépôt les commandes suivantes avec IR68_KIT et GEO_CORE configurés. Si les sources publiques sont séparées du kit, définir aussi IR68_SOURCE vers leur dossier neogeo. [Reproduction de la ROM et contrôle SHA-256](validation-0821.md#reproduire-la-rom-publiée-avec-ir68-public). Le test de télémétrie utilise les relevés fournis, sans disquette ni BIOS Amiga.

~~~bash
bash neo/build.sh
sha256sum -c neo/rom-0824.sha256
python3 neo/check_mvs.py
python3 neo/probe.py
python3 neo/test.py
python3 neo/test.py duo
python3 neo/test.py duo duo-cockpit
python3 neo/check_music.py
python3 neo/check_music.py night
~~~

Les deux projets Tracker68 et les banques compilées sont dans [music](music). La construction standard assemble les banques fournies avec Pasmo. Après modification des projets, [join.py](music/join.py) accepte le dossier de Tracker68 Studio 0.3 pour reconstruire les banques instrumentales.

## Optimisations IR68 de la version 0.8.24

[Table de projection latérale, tri stable et comparaison avec le code générique](validation-0824.md#optimisations-ir68) · [Résultats des 66 essais](../mesures/0824/specialisation.csv)

## Archives techniques

[Conduite, caméras et son en 0.8.19](validation-0819.md) · [Trafic et contacts en 0.8.18](validation-0818.md)

Les sections suivantes décrivent les réglages et résultats de leurs versions respectives.

[Retour au jeu](../README.md) · [Mesure du débit vidéo](meter.py) · [Test des courses](test.py)

## Réduction de la banque graphique · 0.8.16

La cartouche utilise deux pages graphiques de 8 Mio. Le [guide IR68 des pages et transferts vidéo](https://github.com/mindofillusion/ir68/blob/70090b8dbbb36fa4b53f53b06189f5cd77dd2313/neogeo/port/ir68_2d/tile_pages.md) décrit les fonctions réutilisables. En vue Cockpit duo, deux tuiles partagées prolongent les combinés jusqu’aux bords de l’écran. Les cadrans restent à la même échelle et les deux bases touchent les dernières lignes de chaque vue. Le [rapport de validation](validation-0816.md) décrit le partage des tuiles, les données de circuit conservées, les transferts 68000, les mesures sous Geolith et le contrôle de l’affichage sous Musashi. Les sections suivantes retracent les versions précédentes.

## Cockpit duo · 0.8.15

En duo, chaque pilote dispose du combiné du solo à 40 %, sans volant, avec ses cinq cadrans et ses deux rangées de boutons. La bande grise et le bas beige tiennent dans les 32 lignes du premier plan. Le volant animé reste disponible en solo.

[Captures, débit en duo et dimensionnement de la cartouche MVS](validation-0815.md)

## Volant et bordures · ROM publiée 0.8.14

![Volant à gauche, au centre et à droite](../docs/neo/steering.png)

Les neuf positions du braquage de chaque pilote commandent le volant, de −24° à +24° par pas de 6°. Cette amplitude est un choix de lisibilité pour la vue embarquée. La jante garde ses reflets tandis que les branches, le moyeu, l’écusson et le repère jaune tournent ensemble. En écran partagé, seul le haut de la jante est visible. Le repère indique la direction de chaque joueur.

En solo, le compilateur de graphismes déduplique les tuiles des combinaisons volant et aiguilles. La table `cockpit.bin` contient 93 960 octets. En duo, les petites bandes précomposées utilisent directement les tuiles. Chaque combiné garde ses vingt colonnes. La banque C occupe 32 887 552 octets sur 33 554 432.

Le seuil de ralentissement hors piste reste fixé à 108 unités de décalage du centre au-delà de 68 km/h. La limite extérieure de la bordure passe de 198 à 144 unités à l’échelle de référence dans toutes les vues. Elle correspond au décalage de 108 plus les 36 unités de demi-largeur arrière d’une voiture droite. Le test de sortie de piste utilise toujours le centre de la voiture. Les contacts entre véhicules utilisent les trapèzes orientés de longueur 48, indépendamment de la caméra.

Le [test de conduite sous Geolith](../docs/neo/steering.log) reproduit les deux bas-côtés, le choc arrière et le frottement latéral en solo et en duo. Les deux vues donnent les mêmes mesures aux pas échantillonnés. La vérification [Poursuite contre Cockpit](../docs/neo/chase-cockpit.csv) sous Musashi compare les deux états de course après chaque rafraîchissement, en excluant seulement les octets de caméra. Sur 33 circuits par mode, aucun écart en 166 752 rafraîchissements. Les colonnes `old` et `new` désignent ici la poursuite et le cockpit respectivement. Le [contrôle IR68](../docs/neo/steering-ir68.csv) compare séparément code générique et optimisé avec les mêmes vues, palettes et mémoire vidéo.

Sur les 66 courses du contrôle IR68, aucun écart en 166 707 rafraîchissements. Les pics de la version optimisée atteignent 185 898 cycles en solo et 194 230 en duo.

Geolith atteint en moyenne 49,996 images/s en solo et 49,946 en duo pendant les courses avec changements de caméra. La moyenne inclut les baisses de débit ponctuelles. Ces mesures concernent l’émulation.

Journaux de la 0.8.14 · [Solo](../docs/neo/solo-steering.log) · [Duo](../docs/neo/duo-steering.log) · [Phares de nuit](../docs/neo/night-steering.log) · [Vidéo comparative au ralenti, sans son](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.14/Lotus-0.8.14-Volant-et-contacts.mp4)

La ROM de 35 917 824 octets porte l’empreinte SHA-256 `57fda27ff291a3558f01da84bee4d7d725a012386fd393d2bbf9ea7b2383bb3d`. Les mesures historiques ci-dessous documentent les étapes de développement.

~~~bash
python3 neo/test.py steering dense
python3 neo/test.py steering dense duo
python3 neo/replay.py . . --cockpit --jobs 8
~~~

## Physique, vues embarquées et éclairage · 0.8.14

Les vingt voitures utilisent la même [courbe du moteur](motor.rs) et les cinq rapports SE indiqués plus bas. Les courbes de couple et de puissance décrivent le même moteur. Le générateur calcule la force transmise par chaque rapport puis la borne par la puissance disponible à cette vitesse et par l’adhérence. Les changements de rapport conservent les seuils de la version Arcade et la vitesse reste plafonnée à 230 km/h.

La [fiche SE de Lotus Esprit World](https://www.lotusespritworld.com/EModels/SE.html) donne les deux repères de calibration, une masse de 1 305 kg et un 0 à 100 km/h en 5 s. Le rendement de 88 %, l’adhérence de 8 200 N, le patinage au départ et la résistance de 186 + 0,0305 × vitesse² en newtons, vitesse en km/h, sont des réglages de jeu. Aucun étagement supplémentaire ni rapport de pont ne s’applique aux vitesses fournies à 7 000 tr/min.

Le 68000 lit deux tables d’accélération et de décélération par pas de 20 ms. Un mot par voiture garde les fractions de vitesse et de position. Freinage, sortie de piste et contacts agissent sur cette intégration. Le [départ sur piste libre](../docs/neo/dyno-0814.log) en émulation atteint 100 km/h en 5,00 s, 180 km/h en 14,24 s et 230 km/h en 28,78 s. Les dix-neuf adversaires sont désactivés pour cette seule mesure.

Les caméras 3 et 4 utilisent en solo la projection du haut de l’écran partagé. La profondeur de référence vaut 40 et l’horizon de base se trouve à la ligne 68. Le relief et les poses basses du trafic sont communs. Les 224 lignes en solo accueillent la vue et le premier plan. La vérification compare les pixels des lignes 16 à 39 et 48 à 79 pour les mêmes positions de voitures, sur trois profils de route, de jour et de nuit. Les lignes du décompte et de l’interface sont exclues.

Le [capot issu du modèle](../docs/Sketchfab.md) descend jusqu’à l’essuie-glace. Sur le circuit 25, les blocs relevés et la palette nocturne remplacent la carrosserie de jour. Le [combiné](../src/panel.rs) place le régime à gauche et la vitesse à droite. Les deux aiguilles se mettent à jour séparément, y compris au changement de rapport. La variante du combiné reprend une casquette allongée, deux rangées de trois interrupteurs et les garnitures beiges. Les trois cadrans auxiliaires en solo, les deux en duo et les témoins latéraux sont décoratifs.

| [Combiné de jour](../docs/neo/cluster-0814.png) | [Vue de nuit à deux](../docs/neo/duo-0814.png) |
| --- | --- |
| ![Cockpit en solo](../docs/neo/cluster-0814.png) | ![Capot et cockpit](../docs/neo/duo-0814.png) |

Les résultats ci-dessous concernent la ROM 0.8.14 initiale. La variante du combiné change les tuiles et la palette 6. Sur les trois séquences `windscreen` de 2 280 images au total, les lignes au-dessus du combiné et les sorties audio restent identiques à la ROM initiale.

Le [module de projection IR68](ir68/README.md) éclaire la chaussée en Capot et Cockpit. Les deux empreintes oblongues se recouvrent en profondeur. Les deux rangées de tuiles sous les montagnes portent leur trame, après le dessin de la route et avant le trafic. Le défilement du ciel et du relief reste indépendant. Les autres caméras conservent leurs masques. La banque C occupe 32 969 472 octets après compression sur 33 554 432 disponibles.

Le module installé et la copie embarquée produisent une ROM identique. Le compilateur local ignore la renumérotation des étiquettes internes pour vérifier ses empreintes, en conservant les cibles des branchements. Sur les [66 courses Musashi](../docs/neo/replay-0814.csv), les deux compilations, générique et optimisée, concordent sur 166 707 rafraîchissements pour l’état des pilotes, la mémoire vidéo et les palettes. Le pic optimisé atteint 171 004 cycles en solo et 193 996 en duo sur ce parcours. Les mesures en émulation ne garantissent pas le débit sur une console physique.

~~~bash
python3 neo/test.py dyno
python3 neo/test.py forward
python3 neo/test.py forward duo
python3 neo/test.py forward dark
python3 neo/test.py forward dark duo
python3 neo/test.py windscreen
python3 neo/test.py windscreen dark
python3 neo/test.py windscreen dark duo
~~~

| Mesure Geolith MVS | Images/s en moyenne | Changements de page / rafraîchissements |
| --- | ---: | ---: |
| [33 circuits solo](../docs/neo/solo-0814.log) | 49,996 | 69 990 / 82 854 |
| [33 circuits duo](../docs/neo/duo-0814.log) | 49,946 | 69 912 / 82 845 |
| [Circuit 25 en duo](../docs/neo/night-0814.log) | 49,979 | 760 / 900 |

La fenêtre de 60 rafraîchissements la plus lente présente 42 changements en duo et 50 en solo. Les mesures d’occupation atteignent 93 colonnes en duo pour la limite de 96. Le contrôle des [contacts](../docs/neo/checks-0814.log) ne trouve aucun recouvrement des trapèzes dans les échantillons stables. Le [contrôle audio](../docs/neo/motor-0814.log) couvre les menus, la pause et les deux pilotes.

## Son moteur · 0.8.13

Le [pilote Z80](engine.asm) de 1 572 octets, tables comprises, exploite la synthèse FM et le bruit du [YM2610](https://wiki.neogeodev.org/index.php?title=YM2610_registers). L’[extrait de la Lotus Esprit Turbo SE de 1990](https://www.prosoundeffects.com/sound-effects/PSE_ODY5/f7KIg/1990-lotus-esprit-turbo-se-cu-start-02) a servi à situer les harmoniques et la montée du moteur. La ROM ne contient aucun enregistrement. La zone V1 de 1 Mio est entièrement nulle et V2 est vide.

Le 68000 écrit une consigne d’un octet par retour vertical au port `0x320000`. En duo il alterne entre les deux pilotes. Le pilote reprend le protocole de démarrage et de changement de slot d’audio68. Le temporisateur B du YM2610 cadence le lissage à environ 193 Hz. Chaque pilote dispose de deux voies FM et d’un réglage de bruit SSG. La partie FM du joueur 1 se place à gauche et celle du joueur 2 à droite en duo. Les deux sorties reçoivent le même moteur en solo. Les adversaires restent silencieux.

- Le quatre-cylindres produit deux combustions par tour. Au ralenti de 1 080 tr/min, la fréquence de base est de 36 Hz. Les harmoniques à 72 et 108 Hz dominent. Au-delà d’environ 3 500 tr/min, la modulation diminue et le timbre s’adoucit.
- La turbine monte en fréquence sous charge. Au lever de pied, son inertie prolonge le sifflement. Le bruit de décharge dépend de la pression accumulée. Un changement de rapport produit un souffle plus court.
- Les [tables de régime](motor.rs) sont calculées à la compilation. Les vitesses théoriques fournies pour la SE servent de repères à 7 000 tr/min. On multiplie la vitesse par 7 000 puis on divise par le repère du rapport engagé. La boîte du jeu conserve ses seuils et la voiture conserve sa vitesse de pointe.

Les deux graphiques fournis pour la Turbo SE 1990 sont deux représentations de la même approximation ProfessCars / Automobile-Catalog. Le [modèle partagé](motor.rs) interpole 15 points relevés sur la courbe métrique. Le couple culmine à environ 354 Nm vers 3 900 tr/min. La puissance, calculée à partir du couple et de la vitesse angulaire, atteint environ 197 kW vers 6 500 tr/min. Le premier repère règle la présence de l’échappement sous charge, le second la vitesse cible du sifflement. Ces correspondances sont des choix de synthèse sonore. Les graphiques ne fournissent aucune mesure de pression de turbo.

Le fichier `motor.bin` contient 217 paires de paramètres, soit 434 octets de consignes que Pasmo intègre au programme Z80. Les deux valeurs de chaque paire décrivent la vitesse cible de la turbine et l’atténuation de l’échappement pour un régime intermédiaire. En 0.8.13, ces paramètres concernaient uniquement le son.

| Rapport | Démultiplication | km/h à 7 000 tr/min | Passage du rapport suivant dans le jeu |
| --- | ---: | ---: | ---: |
| 1 | 3,36 | 70 | 66 km/h |
| 2 | 2,05 | 115 | 104 km/h |
| 3 | 1,38 | 170 | 142 km/h |
| 4 | 1,03 | 228 | 180 km/h |
| 5 | 0,82 | 287 | Vitesse maximale de 230 km/h |

À 230 km/h, la consigne est de 5 610 tr/min. Le son utilise 55 paliers avec interpolation temporelle. La barre du HUD solo affiche un segment par tranche de 700 tr/min, avec arrondi. Le bandeau sous l’image dans la vidéo indique les consignes théoriques avant lissage et les commandes des pilotes. Il est ajouté au montage.

### Vérifications sous Geolith MVS en 0.8.13

| Parcours | Images/s | Changements de page / rafraîchissements |
| --- | ---: | ---: |
| [33 courses solo](../docs/neo/solo-0813.log) | 49,998 | 54 101 / 64 043 |
| [33 courses duo](../docs/neo/duo-0813.log) | 49,999 | 59 479 / 70 408 |
| [Nuit en duo](../docs/neo/night-0813.log) | 49,979 | 760 / 900 |

Le [contrôle sonore](../docs/neo/motor-0813.log) vérifie que les menus et la pause restent silencieux, que le niveau reste sous la saturation et que les sorties gauche et droite diffèrent en duo. Sur le [banc 68000](../docs/neo/replay-0813.csv), les 139 226 rafraîchissements comparés à la 0.8.12 conservent le même état de course, les palettes et la mémoire vidéo hors des dix cases du compte-tours solo. Aucun des 107 630 pas chronométrés n’atteint 202 752 cycles. Ces observations restent à vérifier sur matériel réel.

Après la [construction](#chaîne-de-compilation), utiliser Geolith avec les fonctions `audio25` et `count25` en mode brut. Les captures audio sont des sorties de test. Elles ne servent jamais à fabriquer la ROM.

~~~bash
export GEO_CORE=/chemin/vers/core.so
python3 neo/test.py motor video
python3 neo/test.py motor duo video
python3 neo/engine_demo.py target/demo
python3 neo/engine_listen.py target/demo
# Avec Musashi et une seconde construction 0.8.14 sous IR68_GENERIC=1
python3 neo/replay.py /chemin/lotus-generique . --jobs 8 > replay.csv
~~~

La [page d’écoute](engine_listen.py) embarque la capture WAV et synchronise la position sur les courbes avec la vitesse et le rapport de chaque pilote. Elle s’ouvre localement dans un navigateur. Les deux sorties de test ne participent pas à la compilation de la ROM.

Le [script vidéo](engine_demo.py) utilise FFmpeg, libass, DejaVu Sans Mono et libx264. Le WAV stéréo est rééchantillonné à 48 kHz. La copie vidéo ajoute 8 dB de gain à l’écoute. La comparaison stricte sans `--compare-0812` reste disponible pour contrôler la totalité de la mémoire vidéo entre deux constructions de la même version.

## Débit vidéo · 0.8.12

![Débit moyen par circuit sous Geolith](../docs/neo/debit-0812.svg)

| Geolith MVS | 0.8.11 | 0.8.12 | Changements de page / rafraîchissements en 0.8.12 |
| --- | ---: | ---: | ---: |
| 33 circuits en solo | [48,946](../docs/neo/solo-0811.log) | [49,998](../docs/neo/solo-0812.log) | 54 101 / 64 043 |
| 33 circuits en duo | [47,707](../docs/neo/duo-0811.log) | [49,999](../docs/neo/duo-0812.log) | 59 492 / 70 423 |
| Nuit en duo, trafic dense | [46,888](../docs/neo/night-0811.log) | [49,979](../docs/neo/night-0812.log) | 760 / 900 |

Le [banc Geolith](test.py) mesure les images présentées en course. Il multiplie la proportion de changements de page par la fréquence vidéo émulée de 12 000 000 / 202 752 Hz. Les moyennes pondèrent chaque circuit par sa durée. Les deux pilotes ont terminé les 33 courses en duo. Sur les 66 courses, le minimum dans chaque série de blocs complets de 60 rafraîchissements est de 50 changements de page. La courbe peut légèrement dépasser 50 sur une fenêtre finie. Le pic reste à 51 colonnes par ligne en solo et 73 en duo. Une vérification sur console physique reste à faire.

Le [contrôle des positions](contacts.py) a examiné 9 282 instantanés stables en solo et 10 271 en duo. Sur les 111 767 paires dont les longueurs se recoupent, il n’a relevé aucune intersection résiduelle. Ce contrôle par échantillonnage exclut les mises à jour en cours. L’image 20 de la convergence de la verte et de la mauve est identique à la [capture 0.8.11](../docs/neo/pair-0811.png). Le passage de nuit montre les neuf orientations des phares pour chaque pilote.

### Ce que fait IR68

La [passe locale](codegen/race68.py) intervient après le profil 2D et avant l’édition des liens. Le code de référence des contacts et du dessin reste dans [cart.rs](cart.rs). Deux routines spécialisées en assembleur MC68000 sont intégrées à la cartouche.

- [contacts68](codegen/contacts68.s) regroupe le tri, la recherche d’un espace libre entre deux voitures et la résolution des contacts. Les curseurs, les bornes latérales et les adresses restent en registres. Les vingt voitures utilisent toujours les trapèzes de [body.rs](../src/body.rs) à chaque pas, avec les mêmes corrections et pénalités.
- [columns68](codegen/columns68.s) parcourt les colonnes des concurrents par adressage post-incrémenté et utilise la boucle DBRA du 68000. La pose, les limites de colonnes, les hauteurs de une à trois tuiles, les palettes et les écritures vidéo sont conservées.

Aucune modification de l’atelier IR68 installé n’est nécessaire. La passe exige que l’objet Rust corresponde à la sortie du compilateur avant spécialisation. Elle vérifie les empreintes des fonctions concernées et, pour les contacts, celle de la table des largeurs. Une empreinte différente conserve la fonction générique. Le journal de construction indique les routines sélectionnées. Après une évolution du compilateur, refaire la comparaison ci-dessous avant de renouveler ces empreintes. La commande `IR68_GENERIC=1 bash neo/build.sh` désactive les deux optimisations. Sur la révision 0.8.12 de l’atelier testé, cette construction donne la ROM 0.8.11 aux deux chiffres de version près.

### Comparaison à commandes identiques

Sur Geolith, les commandes dépendent de la position réelle au moment du rafraîchissement. Deux ROM de débits différents peuvent donc suivre des trajectoires différentes. Un [second banc](replay.py) exécute les deux programmes 68000 sous Musashi avec les mêmes commandes et la même horloge simulée, même lorsque l’un dépasse son budget. Il compare les ressources avant le départ, puis, dès le lancement de la course, les 338 octets de l’état de jeu, les 65 536 mots de mémoire vidéo et les 8 192 octets de palettes à chaque rafraîchissement. L’écran titre porte un numéro différent.

Les [66 essais détaillés](../docs/neo/replay-0812.csv) couvrent 139 226 rafraîchissements sans différence. Le minutage concerne les 107 630 pas de course calculés après le décompte. Le seuil de 202 752 cycles correspond à un rafraîchissement matériel. Ce banc mesure le coût de la fonction de jeu sur un bus simplifié. La mesure du débit affiché provient de Geolith.

| Cycles par pas | Moyenne 0.8.11 → 0.8.12 | Économie | Pic 0.8.11 → 0.8.12 | Pas au seuil ou au-dessus |
| --- | ---: | ---: | ---: | ---: |
| Solo | 147 229 → 123 357 | 16,2 % | 249 096 → 179 696 | 2 516 → 0 |
| Duo | 172 628 → 146 710 | 15,0 % | 265 646 → 195 508 | 5 453 → 0 |

Pour reproduire les mesures, commencer avec la ROM optimisée. La deuxième partie reconstruit ensuite le témoin générique et la ROM optimisée dans le même atelier. Les commandes Geolith utilisent l’environnement de test décrit plus bas. Le [banc CPU](replay.c) utilise un compilateur C et le répertoire Musashi de l’atelier avec `m68kops.c` généré et `M68K_INSTRUCTION_HOOK` activé. Lancer depuis la racine de la 0.8.12.

~~~bash
FLEET=solo python3 neo/test.py full
python3 neo/contacts.py target/neo/solo.bin 1
FLEET=pair python3 neo/test.py duo full dense
python3 neo/contacts.py target/neo/pair.bin 2
python3 neo/test.py night duo dense aim
python3 neo/test.py contacts
export IR68_MUSASHI="$IR68_KIT/tmp/core/m68k"
# Construction de référence équivalente à la 0.8.11 en course
IR68_GENERIC=1 bash neo/build.sh
mkdir -p target/reference/target/neo
cp target/neo/{lotus.o,program.bin,pal.bin,video.bin,columns.bin,track.bin,profile.bin,sky.bin} target/reference/target/neo/
bash neo/build.sh
python3 neo/replay.py target/reference . --jobs 8 > replay.csv
~~~

## Contacts au sol · 0.8.11

La [géométrie commune](../src/body.rs) décrit quatre coins par voiture. L’avant et l’arrière se décalent au braquage. Dans le repère de la route, le pare-chocs arrière se trouve à z et le nez à z + 48. Les largeurs sur Neo Geo sont de 72 à l’arrière et de 60 à l’avant. Les unités longitudinales et latérales ont des échelles différentes. La caméra ne participe pas au calcul.

Les bords du trapèze sont linéaires. Il suffit de comparer les marges latérales aux deux extrémités de l’intervalle commun en profondeur. Les tests Rust comparent ce calcul à un balayage de toutes les sections pour les 81 couples de braquages. Le 68000 consulte une table de 7 776 octets produite à la compilation. L’ordre des voitures le long de la route est conservé d’un pas au suivant et sert aussi à l’affichage du trafic. Le classement du HUD est actualisé tous les huit pas, le rang à l’arrivée est définitif immédiatement.

Le calcul s’applique aux vingt voitures à chaque pas, y compris entre deux adversaires et à la jonction des tours. Si les flancs se touchent, la correction est latérale. Si la place manque, le suiveur est replacé derrière le pare-chocs et sa vitesse est plafonnée par celle de la voiture de tête. Le délai entre pénalités ne suspend plus les contacts. Une correction en peloton peut entraîner un bref recul. Une voiture éloignée peut encore être masquée par une autre dans l’axe de la caméra.

### Essai contrôlé

![Convergence de la verte et de la mauve](../docs/neo/contacts.png)

[Image 0.8.10](../docs/neo/pair-0810.png) · [Image 0.8.11](../docs/neo/pair-0811.png) · [Simulateur de contact à ouvrir localement](../docs/neo/contacts.html)

L’essai `python3 neo/test.py contacts` place les concurrentes 4 et 8 sur le circuit 25, de part et d’autre de la même voie cible. Pour cet essai uniquement, le banc fixe la grille en RAM pendant le compte à rebours. La position et la vitesse initiales, les commandes, la projection et la stratégie de conduite sont identiques dans les deux ROM. Après le départ, seules les manettes sont pilotées. La capture montre la trame 20 de ce cas reproduit, et non une image extraite de la course libre. Les abscisses relevées à cet instant passent de 55 et 57 à 55 et 127. La mauve reste à droite de la verte.

### Faut-il ajouter une réaction d’évitement ?

[Résultats de l’essai sur ordinateur](../docs/neo/contacts-ab.log) · [Banc de comparaison](compare_contacts.py)

Le banc Rust sur ordinateur reprend les fonctions de conduite et de contact de la cartouche. Il compare le même contrôleur de maintien de voie et deux freinages par pilote sur les 33 circuits en solo et en duo. Une variante expérimentale demandait à un rival bloqué de viser une autre voie. Les commandes humaines simulées suivent la position réelle, elles peuvent donc diverger entre les deux courses.

| Mesure sur les 66 courses | Trapèzes seuls | Avec changement de cible |
| --- | ---: | ---: |
| Courses terminées | 66 | 66 |
| Intersections après correction | 0 | 0 |
| Part des pas des adversaires au contact du pare-chocs précédent | 21,9 % | 8,4 % |
| Pas avec recul en profondeur, tous pilotes confondus | 1 088 | 1 769 |
| Arrêts continus d’un adversaire d’au moins une seconde | 0 | 0 |

La 0.8.11 garde la stratégie de la 0.8.10. La variante raccourcit les files mais augmente les reculs et ne corrige aucune intersection supplémentaire. Elle existe uniquement dans le banc de comparaison.

Pour reproduire cet essai sur Linux après la construction de la ROM, utiliser le compilateur hôte de l’atelier dans le même environnement que pour `build.sh`.

~~~bash
python3 neo/compare_contacts.py
rustc --edition=2021 --crate-name ir68_race --crate-type=rlib "$IR68_KIT/port/ir68_race/lib.rs" -O -o target/neo/host/libir68_race.rlib
rustc --edition=2021 --extern ir68_race=target/neo/host/libir68_race.rlib -C overflow-checks=off -O target/neo/ab.rs -o target/neo/ab
target/neo/ab
~~~

### Validation de la 0.8.11 sous Geolith MVS

| Parcours complet | Retours verticaux | Changements de page | Images/s | Pic de colonnes par ligne |
| --- | ---: | ---: | ---: | ---: |
| [33 circuits en solo](../docs/neo/solo-0811.log) | 63 915 | 52 857 | 48,95 | 51 |
| [33 circuits en duo](../docs/neo/duo-0811.log) | 70 663 | 56 958 | 47,71 | 73 |

Le [contrôle des positions](contacts.py) a examiné 9 281 relevés en solo et 11 006 en duo, soit 120 637 paires dont les longueurs se recoupent, sans intersection résiduelle. Les instantanés pris au cours de l’intégration physique sont exclus. Cette mesure est un échantillonnage. La [séquence de nuit en duo](../docs/neo/night-0811.log) affiche 46,89 images/s et les neuf orientations des phares de chaque pilote. Les mesures proviennent de l’émulateur.

~~~bash
FLEET=solo python3 neo/test.py full
python3 neo/contacts.py target/neo/solo.bin 1
FLEET=pair python3 neo/test.py duo full dense
python3 neo/contacts.py target/neo/pair.bin 2
~~~

## Caméra 5 en écran partagé · 0.8.10

[Comparatif vidéo 0.8.9 et 0.8.10](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.10/Lotus-0.8.10-comparatif.mp4) · [Détail du virage](../docs/neo/camera5-comparatif.png) · [ROM testée](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.10/Lotus-the-tribute.neo)

Les neuf poses supplémentaires à 3° occupent 123 tuiles uniques de plus après découpage, soit 15 744 octets. La cartouche reste dans la région C de 32 Mio. Le pas de braquage est commun aux deux élévations. Le test aim vérifie le choix du bloc de neuf poses en lisant les adresses de tuiles de la page affichée.

Les enregistrements Geolith 0.8.9 et 0.8.10 couvrent chacun 900 rafraîchissements sur quatre séquences. Les deux séquences solo sont identiques pixel par pixel. Les seules différences en duo sont dans les rectangles de 72 × 39 pixels des pilotes. Le [contrôle](camera_compare.py) prend les deux dossiers de construction en arguments après les captures arcade et night dans chaque mode. Le passage illustré dans le README est la trame 352 du test night duo, avec une numérotation commençant à zéro.

Pour reproduire la comparaison, compiler séparément [la 0.8.9](https://github.com/mindofillusion/lotus-esprit-neogeo/tree/3af20d59c234a5769ca689f75222e7f9e1123027) et [la 0.8.10](https://github.com/mindofillusion/lotus-esprit-neogeo/tree/v0.8.10), puis lancer les quatre commandes de capture `arcade` et `night` décrites plus bas dans chaque dossier. Depuis la 0.8.10, exécuter le contrôle suivant.

~~~bash
python3 neo/camera_compare.py /chemin/vers/lotus-089 /chemin/vers/lotus-0810
~~~

Le compteur `outside` doit rester à zéro pour chaque séquence. Le compteur `changed` indique 0 pour les deux séquences solo, 900 pour le duo de jour et 466 pour le duo de nuit.

## Résultats sous Geolith MVS · 0.8.10

| Parcours automatisé | Retours verticaux mesurés | Changements de page | Images/s | Pic de colonnes par ligne |
| --- | ---: | ---: | ---: | ---: |
| [33 circuits en solo](../docs/neo/solo.log) | 57 893 | 48 898 | 49,99 | 52 |
| [33 circuits en duo](../docs/neo/all2.log) | 61 575 | 51 986 | 49,97 | 73 |

Le débit correspond aux changements de page SCB3 pendant les boucles de course, pondérés par leur durée. Il exclut les écrans de menu, la pause et la séquence de vérification des commandes. Le banc compte les pages présentées, y compris si le contenu est identique à l’arrêt. La cadence MVS émulée est de 12 000 000 / 202 752 Hz. L’horloge Pal de la bibliothèque ir68_3d déclenche 50 pas par seconde. Le moteur évite de redessiner quand aucun pas ni changement de caméra n’est dû.

Les essais courts du circuit 01 couvrent la grille et les cinq caméras. Sur 1 800 rafraîchissements, le solo atteint 1 521 présentations, le duo 1 517 et le duo avec accélération immédiate 1 520. Le banc relit les adresses de tuiles et les coordonnées horizontales des deux plans à chaque changement de page. Il contrôle le rapport de trois à un avec une tolérance d’un pixel du relief et vérifie que les vues des deux joueurs divergent en course.

[Essai solo](../docs/neo/fps1.txt) · [Essai duo](../docs/neo/fps2.txt) · [Départ accéléré à deux](../docs/neo/fps3.txt) · [Rapport des sprites](../docs/neo/cart.sprites.stats)

## Phares et reliefs

Le circuit 25 est le circuit nocturne. Le 68000 sélectionne à chaque image une empreinte calculée à la construction pour la pose du joueur. Les vues de poursuite utilisent un pas de 2°. En vue Arcade, les angles suivent les neuf rendus Sketchfab. L’empreinte s’élargit avec la distance et les pixels transparents laissent voir la chaussée. Il s’agit d’un effet en pixel art sans éclairage dynamique des objets.

Le faisceau du pilote occupe huit colonnes en poursuite et en Arcade. Depuis la 0.8.14, les vues Capot et Cockpit réutilisent les colonnes du relief. Le jeu réutilise la même fonction d’orientation pour chaque concurrent et sa zone de lumière. L’affichage donne priorité aux voitures. Il montre au plus deux éclairages proches en solo et un par vue en duo. Les feux des concurrents sont omis en vue embarquée, en duo quand les cinq places de trafic sont occupées ou lorsque les colonnes manquent.

| Circuit 25 · Deux séquences de 900 rafraîchissements | [Témoin sans phares](../docs/neo/unlit.log) | [Avec phares](../docs/neo/night.log) |
| --- | ---: | ---: |
| Solo | 760 images · 49,98 images/s | 760 images · 49,98 images/s |
| Duo avec braquages opposés | 760 images · 49,98 images/s | 754 images · 49,58 images/s |

Le témoin provient de la 0.8.9, où les quatre conditions de course nocturne dans cart.rs sont remplacées par faux. Il reçoit la même séquence de commandes. Le test aim décode séparément les adresses de tuiles des voitures Arcade et des faisceaux dans la page affichée. Les neuf poses ont été observées pour chaque joueur. Le [contrôle de jour](compare.py) compare les entrées, la télémétrie et les pixels hors des zones du panorama et des deux voitures sur [900 images par mode](../docs/neo/arcade.log). Il requiert deux dossiers de construction contenant les sorties arcade du même pilote de test.

Les [reliefs](../src/ridges.rs) sont des panoramas périodiques de 960 × 32 pixels. Les crêtes lointaines, les versants, les plateaux, les neiges et les premiers plans sont générés par circuit. Chaque rangée de tuiles utilise quinze couleurs opaques et une entrée transparente. Un test Rust vérifie que les trente couleurs sont distinctes et utilisées après conversion sur cinq bits par canal.

## Chaîne de compilation

Le moteur de la cartouche est écrit en Rust sans bibliothèque standard. [cart.rs](cart.rs) est le programme exécuté sur le 68000. [assets.rs](assets.rs) tourne sur la machine de construction. Il extrait des couleurs, prépare les tuiles et convertit les tracés depuis les banques de données. Le jeu n’exécute aucun code du programme Amiga. Le démarrage et le vecteur d’interruption sont fournis par l’atelier IR68.

Depuis la racine du dépôt, [build.sh](build.sh) compile directement [le générateur de ressources](../src/main.rs) avec le compilateur hôte de l’atelier. Celui-ci ne dépend d’aucune bibliothèque externe. Les fichiers de `data/` suffisent à reconstruire les tuiles, les palettes, les tracés et les tables de projection. Le script enchaîne ensuite avec la compilation de la cartouche. Pour contrôler le générateur et les trapèzes séparément, utiliser `cargo test --release --locked --offline`. La commande `cargo run --release --locked --offline` produit uniquement les ressources.

La construction complète se fait sous Linux. Pour le Z80, installer Pasmo 0.5.3 ou indiquer son chemin dans la variable `PASMO`. Le script reconnaît aussi l’installation de l’atelier dans `tmp/pasmo/usr/bin/pasmo`. Il faut une installation de l’atelier IR68 avec ses outils et ses dépendances. Les sources de l’atelier, le BIOS et l’émulateur ne sont pas inclus dans le paquet. Le profil utilisé dispose de rustc 1.85.1, des métadonnées core et compiler_builtins m68k, des modules ir68_2d 0.28, ir68_3d, ir68_portal, ir68_fps, pad68, audio68, ir68_race et ir68_traffic, de la chaîne ir68_codegen avec llvmlite, des binutils m68k, de VASM et du répertoire console. Ajuster IR68_KIT à l’installation locale. Le script attend cette arborescence et son fichier env.sh.

~~~bash
export IR68_KIT=/chemin/vers/atelier
bash neo/build.sh
~~~

Le résultat se trouve dans target/neo/Lotus-the-tribute.neo. [build.sh](build.sh) produit le code LLVM, l’assembleur et l’objet ELF. [link.py](link.py) invoque le profil 2D du compilateur IR68, contrôle les instructions, lie l’objet avec elf68, assemble le démarrage et construit le conteneur. Le rapport lotus.ccr.json permet de contrôler les transformations du code. Les [anciennes routines isolées](../ir68/README.md) sont conservées pour référence.

## Organisation

- La cartouche contient 1 Mio de programme P, 128 Kio de caractères S, 128 Kio pour M et 1 Mio pour V1. V2 est vide. M contient le pilote Z80. V1 reste vide. Les graphismes occupent 11 777 152 octets avant remplissage à 16 Mio. Le fichier .neo mesure 19 140 608 octets avec l’en-tête.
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

[Le test](test.py) pilote les manettes et lit la RAM sans modifier les positions des voitures, sauf la grille spécifique du scénario contacts. Il vérifie la grille, le choix du circuit, la pause, les cinq caméras, le freinage, le classement final et le passage au circuit suivant. En duo, les deux manettes sont indépendantes. [Journal solo](../docs/neo/solo.log) · [Journal du duel](../docs/neo/duo.log) · [Rapport du compilateur](../docs/neo/lotus.ccr.json).

La mesure des colonnes par ligne prend en compte le chaînage des sprites. Elle porte sur chaque rafraîchissement du test duo complet avec dense et sur un rafraîchissement sur six en solo. Le test ne valide ni une console réelle ni un firmware NeoSD. La commande optionnelle `capture` produit la [démonstration 0.8.12](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.12/Lotus-0.8.12-Neo-Geo.mp4). Elle affiche les vues du circuit 01 puis le duo sur le circuit 04. Les temps de menu entre les deux courses sont coupés.

Pour encoder le fichier brut de démonstration à la cadence du MVS, utiliser FFmpeg avec libx264.

~~~bash
ffmpeg -f rawvideo -video_size 320x224 -pixel_format bgra -framerate 15625/264 -i target/neo/demo.bgra -vf 'scale=1280:896:flags=neighbor,format=yuv420p' -threads 6 -preset veryfast -c:v libx264 -crf 15 -movflags +faststart Lotus-0.8.12-Neo-Geo.mp4
~~~

Les crédits des graphismes figurent dans [Sketchfab.md](../docs/Sketchfab.md) et sur la [page d’accueil](../README.md).
