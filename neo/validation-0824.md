# Lotus 0.8.24 · Bordures rouges et blanches

Chaque bande mesure désormais 32 unités de projection au lieu de 64. Une séquence rouge puis blanche couvre 64 unités. Les deux couleurs alternent donc deux fois plus souvent à vitesse égale. Le réglage s’applique aux 33 circuits, quelle que soit la caméra.

Dans le [générateur graphique](assets.rs), la couleur de la bordure change toutes les deux phases de 16 unités. Le basculement de palette intervient après une séquence complète. Les entrées 2 et 6 restent donc fixes dans les deux palettes. Seuls les motifs de l’herbe, de la chaussée et des pointillés continuent à utiliser le cycle de 128 unités. Le calcul s’effectue à la construction de la ROM.

## Comparatif en Italie

Le [film muet de 34 secondes](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.24/Lotus-0.8.24-Bordures.mp4) montre l’Amiga 500, la Neo Geo 0.8.23 et la Neo Geo 0.8.24 à vitesse réelle avec les adversaires. La loupe agrandit la partie gauche de la piste du premier joueur. Le facteur deux compare les deux versions Neo Geo. La projection Amiga reste différente.

| Début | Passage |
| --- | --- |
| 0 s | [Accélération en solo](../docs/neo/0824/solo.png) |
| 11 s | [Pleine vitesse](../docs/neo/0824/vitesse.png) |
| 21 s | [Duo](../docs/neo/0824/duo.png) |

Les [comparaisons de pixels](../mesures/0824/bordures.csv) couvrent 3 898 images en solo et 1 401 en duo. Les deux ROM présentent uniquement des échanges entre les deux teintes des vibreurs. Les relevés de position et de vitesse des vingt voitures sont identiques. Le programme sonore est inchangé.

## Performances

Les [99 courses sous Geolith MVS](../mesures/0824/fps.csv) donnent 49,9986 images/s en solo, 50,0521 en duo avec changements de caméra et 50,0014 en double cockpit. Le pic atteint 94 colonnes par ligne. Les [66 essais Musashi](../mesures/0824/cpu.csv) restent sous le budget de 202 752 cycles avec un maximum de 201 790. La [capacité logique MVS](../mesures/0824/mvs.log) est respectée. Les vérifications ont été faites en émulation.

## Optimisations IR68

Le [générateur local](codegen/race68.py) contrôle les empreintes des fonctions compilées. Il conserve la version Rust générique de chaque fonction qui ne correspond plus. Le [guide IR68](https://github.com/mindofillusion/ir68/blob/1228163a59b8ea6a205cddc8a331e9e599ec75ee/neogeo/port/ir68_codegen/scene_2d.md#spécialiser-une-scène-dans-le-projet) décrit cette méthode.

- [Concurrents](codegen/rivals68.s) — Le 68000 conserve les adresses des voitures voisines et utilise une table pour projeter les positions latérales de −256 à 255. Les positions hors table suivent la formule générale.
- [Ordre de dessin](codegen/order68.s) — Un tri stable par insertion garde l’ordre des voitures à profondeur égale et ne modifie pas leurs positions physiques.

Les [66 essais comparatifs](../mesures/0824/specialisation.csv) opposent la même version 0.8.24 compilée avec la variable IR68_GENERIC=1 (colonnes old) et avec toutes les spécialisations locales (colonnes new). Ces dernières incluent les transferts graphiques précédents. Le gain total englobe donc plus que les deux routines de circulation. Le banc [Musashi](replay.c) compare l’état des voitures, la mémoire vidéo et les palettes à chaque rafraîchissement.

| Mesure | Générique | ROM publiée |
| --- | ---: | ---: |
| Cycles cumulés | 54 406 767 184 | 45 032 347 514 |
| Pic en cycles | 234 168 | 201 790 |
| Rafraîchissements atteignant ou dépassant 202 752 cycles | 2 307 | 0 |

La compilation de contrôle utilise les sources publiques [IR68 4103fe0](https://github.com/mindofillusion/ir68/tree/4103fe0385fb21311bb95a1b6e5450f3c26711ae/neogeo). Le fichier obtenu est identique octet par octet à la [ROM distribuée](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.24/Lotus-the-tribute.neo). Les tests du YM2610 couvrent les boucles, la pause, la reprise et le retour au menu [de jour](../mesures/0824/day.log) et [de nuit](../mesures/0824/night.log).

## Reproduction

Suivre les [consignes de compilation](README.md) et le [protocole de capture](validation-0823.md#reproduire-les-mesures) avec une copie privée de chaque version. Pour le film avant/après, utiliser les sources [0.8.23](https://github.com/mindofillusion/lotus-esprit-neogeo/tree/95f8f200f72ba095f941264d27e62083b3b0e5f8) et [0.8.24](https://github.com/mindofillusion/lotus-esprit-neogeo/tree/v0.8.24). Pour comparer les cycles, préparer une deuxième copie propre de la 0.8.24 dans ../generic. Les commandes suivantes partent de la racine du jeu.

~~~bash
bash neo/build.sh
sha256sum -c neo/rom-0824.sha256
(cd ../generic && IR68_GENERIC=1 bash neo/build.sh)
LOTUS_CHECK_MOTION=1 python3 neo/replay.py ../generic . --jobs 8 > mesures/0824/specialisation.csv
python3 neo/check_mvs.py
python3 neo/probe.py
LOTUS_CHECK_MOTION=1 python3 neo/replay.py . . --jobs 8 --cockpit > mesures/0824/cpu.csv
python3 neo/bench/campaign.py ../mvs24 12
python3 neo/bench/results24.py ../mvs24
python3 neo/bench/kerbs24.py ../bench23 ../bench24
python3 neo/bench/film24.py ../bench23 ../bench24 ../film24
~~~
