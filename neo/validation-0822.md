# Lotus 0.8.22 · Italie, trafic actif

[Vidéo comparative](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.24/Lotus-0.8.22-Amiga-NeoGeo.mp4) · [Sources de cette étape](https://github.com/mindofillusion/lotus-esprit-neogeo/tree/1ec37234b523619ea0126246b906a94f3c717264)

Cette version de travail cible la Neo Geo MVS. Le portage reste en Rust avec IR68. La ROM utilise les données de circuit et les réglages issus des essais sur la disquette fournie. Elle ne contient aucune routine du programme Amiga, aucun relevé de position ni aucune séquence de manette.

## Conduite et décor

- En duo, J2 remplace le concurrent situé un emplacement devant J1. Le décalage initial de 16 384 unités correspond au quart d’un segment. Les 18 adversaires retrouvent leur place. En solo, 19 adversaires prennent le départ.
- La direction et l’accélération entrent en jeu un pas plus tard en duo. Les deux vues échantillonnent le sol en alternance. Le contact latéral tient compte de la borne droite à exactement 64 unités. Les collisions conservent les enveloppes trapézoïdales et la longueur de la voiture.
- Le [générateur](corridors.py) associe au plus quatre emplacements par segment. Chaque entrée de [roadside.bin](../data/roadside.bin) occupe deux octets. Un emplacement libre indique combien de cases sauter. Les 33 circuits occupent 67 584 octets. Les objets au-delà de 30 unités de placement sont hors de portée et exclus de cette table.
- Le moteur utilise les mêmes emplacements pour le contact du nez de la voiture et la projection. Une collision avec un obstacle fixe réduit de moitié la vitesse avant le calcul moteur. Elle peut se répéter tant que la voiture touche l’obstacle. Deux types de surface modifient l’impulsion ou la vitesse. Les chevrons et les panneaux des stands ont leurs propres sprites. Les autres objets utilisent les silhouettes du thème. Les deux montants du portique ont une collision, la traverse n’est pas reproduite.
- La vue extérieure dessine jusqu’à deux objets proches et les vues embarquées un seul. Ce plafond visuel ne désactive aucune collision. Le rendu peut donc occulter un obstacle. Les bandes transparentes au-dessus des petits objets ne sont plus envoyées à la mémoire vidéo.
- Le filtre de proximité utilise la partie fractionnaire de la position pour écarter rapidement les voitures trop loin, y compris au changement de tour. Le test complet vérifie ensuite la distance sur le circuit avant le calcul du trapèze.

## Vidéo de comparaison

Le film muet dure 2 min 28,86 s. Les images proviennent de PUAE en A500 PAL et de Geolith en MVS. Le montage double les pixels sans interpolation. Il conserve le garage Amiga en solo et le plein écran Neo Geo. Le compteur Amiga reste en mph. Les courbes sous les images utilisent les vitesses internes converties en km/h par troncature. Le titre indique le temps de course. Les ralentis répètent des images.

| Début dans le film | Essai | Point à observer |
| --- | --- | --- |
| 0 min 00 | run1 | Deux tours Neo Geo sans coupure, mêmes commandes sur Amiga |
| 1 min 18 | grid1 | Sortie de piste et choc contre le chevron à 13,90 s, ralenti ×3 |
| 1 min 27 | pass1 | Freinage, reprise et contact à 8,88 s |
| 1 min 35 | grid2 | Deux voitures et 18 adversaires au départ |
| 1 min 52 | curve2 | Braquages indépendants dans la première courbe |
| 2 min 02 | curve2 | Ralenti ×5 du contact entre joueurs qui diverge |
| 2 min 11 | run2 | Recalage sur le passage de J1 au portique |
| 2 min 20 | run2 | Recalage sur le passage de J2 au portique |

Les six premiers chapitres suivent les mêmes instants après le départ. Les deux derniers alignent séparément les passages de chaque joueur à la coordonnée du portique Amiga, après un tour. La caméra de l’autre pilote reste synchronisée avec sa propre machine. Deux chronos distincts affichent l’écart sans accélérer ni ralentir une des versions.

## Mesures et limites

Chaque fichier .pad contient deux octets par pas de 20 ms, J1 puis J2. Les masques décimaux 4 et 8 commandent la direction, 16 les gaz et 32 le frein. Les longs essais utilisent des entrées préparées avec un pilote de test sur la Neo Geo, puis rejouées sur les deux versions sans correction en cours de route. Ils ne mesurent donc pas le meilleur temps de chaque version. Aucun état de voiture n’est réinjecté.

Le [tableau des six essais](../mesures/0822/comparison.csv) compare la distance depuis la grille, l’abscisse entière et la vitesse interne pour chaque voiture, état initial inclus. Les totaux utilisent une égalité stricte au même pas. La dernière colonne signale le premier décalage longitudinal supérieur à 6 400 unités pour un pilote, un seuil de diagnostic distinct du score exact.

**Solo.** Les 22 secondes de grid1 et les 32 secondes de pass1 donnent respectivement 22 020 et 32 020 états identiques sur les vingt voitures. Dans run1, la voiture du joueur concorde à chacun des 3 898 relevés, jusqu’à l’arrivée Neo Geo à 77,94 s. En comptant tous les adversaires, 74 586 états sur 77 960 coïncident. Certains contacts latéraux divergent et la Neo Geo immobilise les arrivants après deux tours de grille. Le portique Amiga se situe 5,25 segments devant la grille. Les classements et les règles de fin de course diffèrent.

**Duo.** Dans grid2 et curve2, les premiers contacts avec le trafic surviennent à 1,20, 3,84 et 9,18 s pour J1 et à 1,78, 4,50, 8,18 et 13,96 s pour J2. Un relevé vidéo Amiga peut tomber en pleine mise à jour des deux pilotes. L’avance et la vitesse peuvent alors appartenir à deux pas consécutifs. Les résultats bruts incluent ces écarts. À 22,90 s dans curve2, J2 rejoint J1 sur la gauche. Le contact Amiga fait tomber J2 à 91 km/h tandis que la Neo Geo le laisse passer à 146 km/h. Le traitement latéral entre les deux joueurs reste à reprendre.

**Essai long en duo.** Dans run2, J1 atteint la position du portique après un tour en 62,84 s sur Amiga et 58,38 s sur Neo Geo. Pour J2, les temps sont de 59,74 et 48,38 s. Ce sont deux écarts cumulés sur une nouvelle séquence d’entrées. Ils ne mesurent pas la seule conséquence du contact de curve2. La comparaison Amiga couvre l’Italie et une grille déterministe. Les autres circuits sont testés sur Neo Geo.

## Cadence et cartouche

Les [99 courses Geolith](../mesures/0822/fps.csv) démarrent chacune à froid. Chaque série couvre 33 circuits. La cadence pondérée est la somme des changements de page vidéo divisée par la durée des rafraîchissements MVS, à 12 000 000 / 202 752 Hz. Le minimum est mesuré sur des blocs entiers, non glissants, de 60 rafraîchissements. Le fichier vidéo à 50 images/s ne sert pas à cette mesure.

| Série | Images/s | Minimum par bloc | Pic de colonnes par ligne |
| --- | ---: | ---: | ---: |
| Solo | 49,9986 | 50 | 73 |
| Duo avec changements de caméra | 50,0521 | 50 | 94 |
| Duo en cockpit | 50,0014 | 50 | 93 |

Les [66 épreuves Musashi](../mesures/0822/cpu.csv) rejouent chaque course en solo et en duo, avec contrôle des distances et de l’indépendance des caméras. Les colonnes old et new désignent la poursuite et le cockpit de la même ROM. Le pic atteint 202 336 cycles sur le circuit 22 en duo, soit 416 cycles de marge. Aucun pas ne dépasse 202 752 cycles dans cet échantillon. La marge reste étroite. Le [contrôle de capacité MVS](../mesures/0822/mvs.log) laisse 31 756 octets disponibles en P1 et 5 312 640 en C. Il vérifie la disposition logique et l’entrelacement des puces. Aucun essai physique n’a été réalisé.

## Reproduire les essais

La [chaîne de compilation publique](validation-0821.md#reproduire-la-rom-publiée-avec-ir68-public) reste utilisable. La compilation de contrôle emploie IR68 public au commit 4103fe0 et une installation locale du kit. Depuis la racine du jeu, configurer IR68_KIT, IR68_SOURCE, GEO_CORE et Pasmo comme indiqué dans le guide.

~~~bash
bash neo/build.sh
sha256sum -c neo/rom-0822.sha256
python3 neo/check_mvs.py
python3 neo/probe.py
LOTUS_CHECK_MOTION=1 python3 neo/replay.py . . --jobs 6 --cockpit > mesures/0822/cpu.csv
python3 neo/bench/campaign.py ../mvs22 12
python3 neo/bench/results22.py ../mvs22
~~~

La ROM se construit sans disquette. Pour les comparaisons, préparer un dossier privé ../bench22 contenant Lotus.adf de l’édition Angels [identifiée ici](validation-0820.md), puae.so, libretro.h et variants/kick34005.A500. Le démarrage et les adresses de lecture dépendent de cette édition et du cœur. Le programme conserve deux instantanés au départ et restaure le menu pour le mode duo. Les commandes suivantes relancent les deux émulateurs et le banc 68000, puis créent le montage avec Python, NumPy, Pillow, DejaVu Sans et FFmpeg. Prévoir environ 9 Go de travail. Sans --movie, le contrôle se limite à PUAE et au programme lié sous Musashi.

~~~bash
python3 neo/bench/replay22.py ../bench22 --boot --movie
python3 neo/bench/film22.py ../bench22 ../film22
~~~

La [vérification](bench/compare22.py) recoupe les positions et vitesses de chaque pilote sous Geolith avec les pas achevés sous Musashi. Le relevé du peloton complet utilise Musashi pour éviter une lecture pendant que le 68000 actualise les premières voitures. La capture vidéo utilise uniquement les images des émulateurs. Les contrôles de la [0.8.21](validation-0821.md) restent disponibles pour les départs historiques.
