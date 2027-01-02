# Lotus 0.8.23 · Défilement et visibilité

[Vidéo comparative](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.24/Lotus-0.8.23-Italie.mp4) · [Sources de cette étape](https://github.com/mindofillusion/lotus-esprit-neogeo/tree/95f8f200f72ba095f941264d27e62083b3b0e5f8)

Le comparatif italien montre la version Amiga 500, la Neo Geo 0.8.22 et la Neo Geo 0.8.23. Les trois écrans suivent les mêmes commandes à 50 Hz, avec 19 adversaires en solo et 18 en duo. La vidéo de 44 secondes est muette. La banque audio et le programme sonore de la ROM sont inchangés.

| Séquence | Début dans la vidéo | Temps en course |
| --- | --- | --- |
| [Départ solo](../docs/neo/0823/solo.png) | 0 min 00 | 0 à 16 s |
| [Pleine vitesse](../docs/neo/0823/vitesse.png) | 0 min 16 | 37 à 48 s |
| [Duo](../docs/neo/0823/duo.png) | 0 min 27 | 0 à 17 s |

Chaque extrait passe à vitesse réelle. La loupe sous chaque écran agrandit la zone de fuite de J1 quatre fois depuis la résolution native. Le compte à rebours est exclu. Les [écarts avec l’Amiga](validation-0822.md) concernant le peloton et les collisions entre pilotes restent à traiter.

## Vitesse perçue

La 0.8.22 utilisait la position ramenée à 8 192 unités par tour pour animer les bandes au sol. Leur défilement dépendait donc de la longueur du circuit. La 0.8.23 fait avancer les huit phases graphiques sur la même échelle que les adversaires et les éléments du bas-côté. Chaque quart de segment parcouru représente 16 384 unités de simulation, soit 48 unités de projection. En Italie, le facteur vaut 976 × 3 / 1 024, soit 2,859375. Il varie selon le circuit.

Le facteur mesure le changement de défilement entre les deux ROM. La sensation de vitesse reste à apprécier en mouvement, notamment en solo où la caméra Neo Geo est plus haute. Les relevés des vingt voitures sur les deux parcours rejoués sont identiques entre les deux ROM pour la distance, la position latérale et la vitesse.

## Décors

La projection examine 32 emplacements au lieu de huit. Chaque case libre indique la longueur du saut jusqu’au prochain objet, dans la limite de la fin du tour. Les arbres et panneaux éloignés utilisent quatre tailles sur une seule tuile par silhouette. La position du pied reste commune au dessin et à la collision. Les petits panneaux sont montés sur des poteaux plus hauts pour être visibles par-dessus le trafic. Les flaques restent limitées au premier plan.

| Italie, première apparition du jaune des stands | 0.8.22 | 0.8.23 | Avance |
| --- | ---: | ---: | ---: |
| Solo | 4,94 s | 1,58 s | 3,36 s |
| Duo J1 | 5,50 s | 1,58 s | 3,92 s |
| Duo J2 | 5,16 s | 1,20 s | 3,96 s |

Le [relevé](../mesures/0823/panneaux.csv) retient la première image contenant au moins dix pixels de la teinte jaune de la palette 87 dans la zone de piste. À cet instant, on distingue la couleur. Le pictogramme devient lisible en approchant. La portée de huit segments est un maximum. Les voitures peuvent masquer le décor et les objets proches sont prioritaires. La vue extérieure réserve jusqu’à six objets en solo et quatre par joueur en duo. Les vues embarquées en réservent trois. Les contacts demeurent actifs indépendamment de ce plafond.

## Vérification de la ROM

| Série Geolith MVS | Circuits | Images/s pondérées | Minimum par bloc de 60 rafraîchissements | Pic de colonnes par ligne |
| --- | ---: | ---: | ---: | ---: |
| Solo | 33 | 49,9986 | 50 | 73 |
| Duo avec changements de caméra | 33 | 50,0521 | 50 | 94 |
| Duo en cockpit | 33 | 50,0014 | 50 | 93 |

Les [99 démarrages à froid](../mesures/0823/fps.csv) comptent les pages effectivement présentées. Les [66 essais Musashi](../mesures/0823/cpu.csv) comparent la vue extérieure et le cockpit de la même ROM, dans les colonnes old et new. Le pic atteint 201 790 cycles sur 202 752, soit 962 cycles de marge dans le cas le plus chargé. Ces mesures en émulation ne couvrent pas toutes les situations de jeu sur matériel réel.

Les spécialisations locales IR68 de [rival](codegen/rivals68.s) et du [tri stable](codegen/order68.s) économisent les recalculs d’adresses et utilisent une table de projection latérale. Leur activation dépend de l’empreinte des fonctions Rust compilées. Les [66 comparaisons avec le code générique](../mesures/0823/specialisation.csv) vérifient l’état de course et le rendu. Le contrôle de [capacité MVS](../mesures/0823/mvs.log) laisse 31 028 octets en P1 et 5 312 640 octets en mémoire graphique. Deux compilations depuis IR68 public 4103fe0 donnent la [même empreinte](rom-0823.sha256).

## Reproduire les mesures

Avec [l’atelier configuré](README.md), lancer les commandes depuis la racine du jeu. Pour le dernier contrôle, compiler aussi une seconde copie des sources dans ../generic avec IR68_GENERIC=1.

~~~bash
bash neo/build.sh
sha256sum -c neo/rom-0823.sha256
python3 neo/check_mvs.py
python3 neo/probe.py
LOTUS_CHECK_MOTION=1 python3 neo/replay.py . . --jobs 6 --cockpit > mesures/0823/cpu.csv
python3 neo/bench/campaign.py ../mvs23 12
python3 neo/bench/results23.py ../mvs23
LOTUS_CHECK_MOTION=1 python3 neo/replay.py ../generic . --jobs 6 > mesures/0823/specialisation.csv
~~~

Pour le film, exécuter le [protocole Amiga et Neo Geo](validation-0822.md#reproduire-les-essais) séparément avec les sources de chaque version et deux dossiers de capture privés. Conserver les fichiers run1 et curve2 dans chaque dossier. Les images de disquette et les BIOS restent hors des sources. Le montage nécessite NumPy, Pillow, DejaVu Sans et FFmpeg.

~~~bash
python3 neo/bench/film23.py ../bench22 ../bench23 ../film23
~~~
