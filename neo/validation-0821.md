# Contacts en Italie · 0.8.21

Sur le départ sans braquer, la 0.8.20 enregistrait un premier choc vers 3,3 s. Avec la même commande, l’Amiga le déclenche à 1,04 s. La grille du portage utilisait la longueur des voitures dessinées pour espacer les concurrents. Le défaut s’amplifiait à mesure que le peloton accélérait.

## Trois départs avec les 19 adversaires

L’essai utilise le premier circuit italien en boîte automatique et en solo. Les deux jeux reçoivent la même consigne. On maintient l’accélérateur et on fait varier le braquage au départ. Chaque essai couvre 656 pas de 20 ms après l’état initial. Les temps sont ceux de la course, indépendamment du ralenti dans la vidéo.

| Entrée de direction | Chocs arrière sur les deux versions | Vitesse avant et après en km/h |
| --- | --- | --- |
| A · aucune | 1,04 s · 4,86 s · 12,52 s | 63 → 39 · 126 → 78 · 194 → 121 |
| B · droite au départ pendant 23 pas | 0,54 s · 1,72 s · 5,96 s | 43 → 26 · 64 → 40 · 133 → 83 |
| C · gauche au départ pendant 16 pas | 1,04 s · 4,86 s | 63 → 39 · 126 → 78 |

Les deux premiers pas servent au lancement. Au premier choc de A, la Lotus est à droite du centre de la voiture percutée. Elle est repoussée vers la droite. Huit pas plus tard, l’adversaire qui revient à sa hauteur est repoussé latéralement. À 12,52 s la situation est inversée. En C, le décalage initial suffit pour passer à gauche sans contact.

Le [contrôle au pas de simulation](../mesures/probe.log) compte 39 420 états de voiture, état initial inclus. Les coordonnées longitudinale et latérale entière et la vitesse interne sont identiques dans les deux relevés pour ces trois essais. Cette mesure porte sur les 13,12 premières secondes du circuit avec ce tirage de grille. Elle ne garantit pas les mêmes contacts sur tous les circuits, contre les obstacles ou entre deux joueurs humains.

## Changements dans la ROM

- [Simulation](cart.rs) · Les 20 voitures utilisent 65 536 unités par segment. La distance de contact vaut 8 192 unités. Les adversaires gardent un espacement minimal de 16 384 unités. Quand l’un rattrape le précédent, les paramètres d’allure et de déport sont échangés sans permuter leurs positions. Le profil de la piste tient compte du décalage de la grille de départ.
- [Gabarit](../src/body.rs) · La largeur minimale de contact est de 64 unités. Les trapèzes peuvent l’augmenter en fonction du braquage. Lors d’un contact latéral, l’adversaire s’écarte. Lors d’un choc arrière en rattrapage, le joueur conserve cinq huitièmes de sa vitesse avant le calcul moteur. La réponse latérale dépend du côté et de la vitesse. Une entrée en diagonale peut nécessiter un recul physique supérieur à l’avancement du pas. Le compteur de route absorbe alors la correction sans défiler à l’envers.
- [Moteur](pal.rs) · Le mouvement précède le contact, puis la transmission traite la nouvelle commande. L’adhérence en bordure est échantillonnée un pas sur deux pour chaque joueur. Cette différence est mesurable en C au pas 651.
- Rendu · La profondeur projetée, l’écartement des poses proches et le lissage horizontal du trafic sont distincts du calcul physique. Le jeu garde le plein écran solo et ses couleurs propres. Les anciens raccourcis assembleur de collision ne sont plus sélectionnés. Les transferts graphiques optimisés par IR68 restent actifs.

## Vérifications

La référence est l’ADF fourni, identifié dans la [fiche précédente](validation-0820.md). Les captures viennent de PUAE en profil A500 PAL et de Geolith en MVS. Les deux machines ont leurs adversaires actifs. Les séquences ont été enregistrées avec les commandes de jeu, sans modifier la mémoire des voitures. Aucun code Amiga ni fichier de mesure n’est injecté dans la ROM.

La vidéo muette montre la fenêtre de course Amiga et la vue solo Neo Geo au même agrandissement entier. Les deux graphiques utilisent les vitesses internes converties en km/h par troncature. Le compteur Amiga d’origine reste en mph. Le montage compense le délai d’affichage des émulateurs. L’Amiga répète des images et le compteur peut être décalé de quelques rafraîchissements par rapport à la simulation.

| Repère vidéo | Séquence |
| --- | --- |
| 0 min 00 | A en temps réel |
| 0 min 13 | Premier contact au ralenti ×4 |
| 0 min 19,62 | Deuxième contact |
| 0 min 24,58 | Choc à grande vitesse |
| 0 min 29,30 | B en diagonale |
| 0 min 38,82 | C au même endroit que le choc à grande vitesse |

Après la compilation, lancer `python3 neo/probe.py` depuis la racine. Musashi exécute le programme 68000 lié. Le test compare les observations en fin de pas aux trois CSV Amiga du dossier mesures, nommés italie-0, italie-23 et italie--16. Les fichiers neo correspondants conservent les mesures de cette livraison. Chaque ligne commence par le pas, suivi de 20 groupes de trois entiers (distance depuis la grille, déport, vitesse). Le joueur est suivi des adversaires du fond de grille vers la tête. La vitesse en km/h vaut la partie entière de v × 2575 / 65536.

La [vérification des caméras](../mesures/cameras-0821.csv) compare la vue arrière au cockpit sur les 33 circuits en solo et duo. La [vérification des optimisations](../mesures/generic-0821.csv) compare l’exécution générique au programme optimisé sur les mêmes 66 courses. Les deux contrôles portent sur la Neo Geo. Activer LOTUS_CHECK_MOTION=1 avec neo/replay.py pour vérifier aussi l’avancement, l’espacement du trafic et les distances latérales avec les joueurs.

Geolith a mesuré [50,001 images/s en solo](../mesures/solo-0821.log) sur le circuit 1, [50,052 en duo](../mesures/duo-0821.log) et [50,004 en double cockpit](../mesures/cockpit-0821.log) sur le circuit 4. Le [contrôle MVS](../mesures/mvs.log) porte sur les tailles logiques et l’entrelacement des puces. Ces essais ne remplacent pas un test sur carte physique.

## Refaire les captures

Les sources de capture se trouvent dans [bench](bench). Le banc Linux utilise les mêmes versions de PUAE et de Geolith que l’atelier du projet. Les BIOS, le cœur PUAE, libretro.h, le Kickstart et la disquette sont à fournir séparément. La séquence de démarrage et les adresses de mémoire dépendent de cette édition précise. Pour reproduire la vidéo depuis la racine, préparer un dossier bench avec puae.so, libretro.h, Lotus.adf et variants/kick34005.A500. Le montage utilise FFmpeg, NumPy, Pillow et les polices DejaVu Sans. Les captures intermédiaires occupent environ 1 Go.

~~~bash
python3 neo/probe.py
(
  cd bench
  cc -O2 -I. ../neo/bench/start.c ./puae.so -o start
  cc -O2 -I. ../neo/bench/run.c ./puae.so -o run
  ./start Lotus.adf
  for turn in 0 23 -16
  do
    ./run Lotus.adf "$turn" video
  done
)
python3 neo/bench/check_amiga.py
python3 neo/bench/collect.py g 0 movie
python3 neo/bench/collect.py k 23 movie
python3 neo/bench/collect.py h -16 movie
OUT="$PWD/target" python3 neo/bench/film.py encode
~~~

Le banc PUAE enregistre chaque pas depuis la mémoire émulée. Dans les fichiers bruts a0, a23 et a-16, le pas zéro correspond à la ligne 30 en comptant depuis zéro. Une ligne contient 204 mots de 16 bits en ordre grand-boutiste. Les positions et vitesses de référence sont indépendantes des images utilisées pour le montage.

## Reproduire la ROM publiée avec IR68 public

La [ROM de la vidéo](https://github.com/mindofillusion/lotus-esprit-neogeo/releases/download/v0.8.21/Lotus-the-tribute.neo) reste la référence. La compilation avec [IR68 b8122b4](https://github.com/mindofillusion/ir68/commit/b8122b41bde04485272b8ad8b5cd1c64978eb171) donne exactement les mêmes 19 140 608 octets. L’empreinte SHA-256 est `ccde614fae76a7019d9e3e8b373231546cc7aa7f6908b1c721753a3f91e0942e`.

### Vérification sous Linux

Utiliser le script de construction de la branche principale de Lotus. Il accepte un dossier de sources IR68 distinct du dossier d’outils. Le code de la ROM, les données, le tag v0.8.21 et les fichiers de la release sont inchangés.

Le profil contrôlé utilise rustc 1.85.1, LLVM 19.1.7, Python 3.13, llvmlite 0.44, les binutils GNU m68k 2.44, VASM et Pasmo. Le [guide Debian 13](https://github.com/mindofillusion/ir68/blob/b8122b41bde04485272b8ad8b5cd1c64978eb171/neogeo/DEBIAN.md) explique la préparation des métadonnées Rust et de VASM. Installer également Pasmo. Le script utilise le compilateur du kit s’il est présent, sinon celui du PATH.

Depuis la racine du jeu, avec le dépôt IR68 dans le répertoire voisin et le kit déjà installé, exécuter les commandes suivantes. Pour conserver un autre état de travail d’IR68, utiliser un clone distinct.

~~~bash
git -C ../ir68 checkout --detach b8122b41bde04485272b8ad8b5cd1c64978eb171
export IR68_SOURCE="$(cd ../ir68/neogeo && pwd)"
export IR68_KIT="$HOME/ir68-debian13"
bash neo/build.sh
sha256sum -c neo/rom-0821.sha256
~~~

Le contrôle lit le fichier produit, sans le modifier. Pour une comparaison directe, si la ROM téléchargée est dans le répertoire parent, lancer aussi `cmp ../Lotus-the-tribute.neo target/neo/Lotus-the-tribute.neo`. Le code de retour zéro confirme l’égalité octet par octet.

### Origine des 59 différences

Le [générateur antérieur](https://github.com/mindofillusion/ir68/tree/66bb646bebd8c97d8ccbf876d7a0363a1b8bfe61/neogeo) produisait l’empreinte `05541e1637f366bace4477d81a605ef3d4176330214cea0f41467d06381e7d36`. Les fichiers LLVM, assembleur et objet bruts émis par Rust étaient identiques. La différence apparaissait ensuite dans la passe [spills](https://github.com/mindofillusion/ir68/blob/b8122b41bde04485272b8ad8b5cd1c64978eb171/neogeo/port/ir68_codegen/flags68.py) de la fonction de rendu.

Le 68000 sauvegarde quatre octets par registre avec MOVEM.L. Dans cette fonction, deux sauvegardes commençaient aux décalages 74 et 76 par rapport au pointeur de pile. La première case avait déjà servi à un octet temporaire. IR68 déplaçait les deux sauvegardes alors que le départ de celle à 76 libérait déjà la place nécessaire. La correction conserve la case à 74 après vérification des autres accès. La réservation de pile revient de 228 à 224 octets.

| Valeurs modifiées dans P1 avant correction | Octets différents |
| --- | ---: |
| Réservation et libération de la pile | 2 |
| Accès à la case déplacée de 74 à 192 | 7 |
| Accès aux autres cases décalées de quatre octets | 50 |
| Total à taille de fichier constante | 59 |

Les banques graphiques et sonores étaient déjà identiques. La [comparaison historique sous Musashi](../mesures/ir68-public-0821.csv) avait vérifié les états de course, les palettes et la mémoire vidéo sur 328 158 pas cumulés, soit 33 circuits en solo et en duo, sans divergence observée. La version corrigée passe aussi la comparaison binaire intégrale et les trois essais de télémétrie.
