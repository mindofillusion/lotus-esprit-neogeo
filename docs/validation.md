# Lotus Esprit Turbo Challenge : the tribute

Édition Arcade Rust 0.7.0. La signature « the tribute » est superposée au logo de l’accueil. Le jeu utilise le lettrage intégré dans data/tribute.rgba.

## Modes d’affichage

Le rendu Tribute est actif au lancement. F4 restaure les graphismes de référence. F3 bascule entre la portée normale et Horizon +, y compris pendant une course ou dans le mode F2. La barre de titre indique le mode après bascule. Le rendu de référence utilise 128 profondeurs. Horizon + en utilise jusqu’à 192 et extrapole la perspective après le dernier échantillon de l’ADF. Cela augmente de 50 % la portée de calcul maximale. Les crêtes peuvent masquer les profondeurs supplémentaires. Les objets ajoutés sur les bas-côtés viennent des banques du circuit. Le filtre Horizon de video68, fourni dans vendor/video68 à partir du SDK IR68 23, limite les détails supplémentaires lorsque l’horizon est chargé.

F2 depuis l’accueil ouvre le parcours libre au circuit 02, position 0640. Maintenir droite ou gauche pour parcourir le relief. Utiliser haut et bas pour changer de circuit, virgule et point pour le pas à pas. F2 ou Échap ferme cette vue. Les huit dernières lignes de la route prolongent la perspective en solo et en duo.

## Comparer les styles graphiques

[Avant-Apres.html](../Avant-Apres.html) embarque les captures 320 × 224 des deux moteurs de rendu Rust. Le banc positionne la caméra et les véhicules une seule fois par paire. Les essais de course utilisent les mêmes commandes et les mêmes ticks. Les captures de gauche ont été vérifiées par comparaison binaire avec le moteur du commit 4224d0f recompilé avec les mêmes scénarios de test. Les 164 rendus de course utilisés à gauche sont identiques, y compris les 74 en portée étendue. Le décompte inclut 74 positions en portée normale et 10 instants de simulation. Le comparateur offre 84 choix de scène.

Pour régénérer les captures dans un dossier existant, définir FRAMES et lancer la commande suivante à la racine.

~~~powershell
$env:FRAMES = (Resolve-Path dist).Path
cargo test --release --locked preview
~~~

Les noms c et new associent les vues de portée normale. Les noms ext et plus concernent Horizon +. Les numéros de circuit dans ces noms commencent à zéro. Les fichiers pair contiennent les deux vues côte à côte. Le test atlas parcourt les 33 tracés dans les deux styles et les deux portées, en solo et en écran partagé.

## Comparer les passages Amiga en mode classique

Après téléchargement, ouvrir [Comparer.html](../Comparer.html) dans un navigateur. Les captures sont intégrées au fichier. Les résultats numériques figurent dans [images.csv](../mesures/images.csv). Les deux images sont à la résolution de référence de 320 × 96 pixels. Le curseur parcourt 314 paires et le volet inférieur montre les différences. La vue solo en 320 × 224 recalcule la perspective sur une surface plus haute. Ses pixels ne sont pas inclus dans le score.

Le banc utilise PUAE 5.3.1 f239f06, modèle A500 PAL et Kickstart 1.3. Sur une copie de travail de l’ADF, le bloc du second circuit de 1 556 octets a remplacé celui du premier à partir de 0x2c00 pour accéder directement au relief. Les 116 entrées du circuit chargé ont été contrôlées. L’ADF original est resté intact. Empreinte SHA-256 de la copie de test d47819e7dcdc9bf88e839d56aed2775e080cc1e7335996fae228a47513a629f3.

Le relevé couvre 6 300 trames, de 14 900 à 21 199, soit les 1 856 positions au seizième de segment du circuit 02. Le banc réutilise les positions et les mesures des instruments de l’Amiga. Les 19 adversaires sont actifs. La projection et le panorama utilisent la position du joueur à T−4 trames, les adversaires et le braquage à T−6, la pente du ciel à T−2. Les instruments ont des cadences distinctes. Sur les paires impaires puis paires, la vitesse affichée utilise T−6 puis T−2 et le régime T−4 puis T−8. Ce recalage a été ajusté et évalué sur la même séquence. Le banc mesure le rendu. Le jeu Windows simule son propre trafic, sans lire ces enregistrements.

Les mesures avant et après correction se trouvent dans mesures/avant.csv et mesures/projection.csv. Les sept contrôles portent sur le nombre de points, l’horizon, les hauteurs, le décalage transversal avec le bit des stands, la demi-largeur en seizièmes de pixel, la profondeur en 256es et le choix de bande. Sur 377 980 lignes, le nouveau calcul ne produit aucun écart mesuré. Les résultats avant correction masquaient le bit des stands dans la mesure transversale. Le contrôle final l’inclut. Les autres circuits sont couverts par des tests de géométrie internes et n’ont pas fait l’objet de cette comparaison synchronisée.

Sur les 314 paires de mesures/images.csv, 9 644 896 pixels sur 9 646 080 sont identiques en RVB 4 bits par canal, soit 99,9877 %. Les 200 images entièrement identiques et les 114 autres comptent toutes dans ce score. Le maximum est de 46 écarts par vue. Un second rendu Rust sans concurrents isole 23 799 pixels modifiés par les adversaires sur 172 images. Parmi eux, 49 diffèrent de l’Amiga. Ce masque ne repère pas un éventuel véhicule entièrement absent du rendu Rust. La bande droite de 42 pixels comprend les instruments et leur arrière-plan. Elle présente 200 écarts au total. Sur cet enregistrement le joueur reste en première et en 20e position, ce qui limite la validation des rapports et des rangs.

Le mode de référence associe les 17 tailles de voitures à leur angle, utilise une profondeur à 16 bits fractionnaires et trie les voitures et les objets de la route ensemble. En mode F3, les emplacements libres accueillent aussi des groupes de décors locaux à différentes distances du bord. À la racine du projet, Virage.png et Horizon.png montrent la même position. Course.png montre une partie simulée par Rust. La grille de vingt pilotes comprend un ou deux joueurs. Le barème Arcade attribue 40 points au premier et 2 au dernier par pas de deux.

Le test replay utilise mesures/circuit02.bin. Seules les coordonnées et les valeurs nécessaires au contrôle ont été conservées. Pour sortir un nouveau CSV, définir LOTUS_CSV avec le chemin du fichier voulu avant de lancer cargo test --release --lib replay. Le test same_passages utilise aussi mesures/trafic.bin et écrit native.rgb et traffic.mask dans le répertoire FRAMES si cette variable est renseignée. Chaque relevé de trafic occupe 134 octets en ordre grand-boutiste. Les dix mots décrivent la vitesse, le braquage signé, le carburant, le rang, le rapport à partir de zéro, le résidu de phase, le segment et la phase du ciel, la progression et la vitesse pour le compte-tours. Suivent 19 couples de profondeur relative Q16 sur 32 bits et de déplacement latéral signé sur 16 bits. Les enregistrements du banc ne font pas partie de l’exécutable.

## Jouer sous Windows x64

Lancer le fichier [windows/Lotus-the-tribute.exe](../windows/Lotus-the-tribute.exe) ou sa copie compilée dans dist. Toutes les données requises sont incorporées. Deux pressions sur Entrée lancent la première course en solo. Pour le duo, choisir Settings, descendre à Players, appuyer sur Entrée, revenir par Échap et choisir Play Game. Le jeu est muet, y compris à l’écran de sélection musicale.

La course utilise toute la surface de 320 × 224 pixels en solo et deux vues de 320 × 112 en duo. La fenêtre est redimensionnable.

- Flèches et Entrée dans les menus. Échap revient en arrière ou quitte depuis l’accueil. Pour les noms, haut et bas modifient une lettre, gauche et droite déplacent le curseur.
- J1 utilise les flèches. C et V changent de rapport en boîte manuelle.
- J2 utilise Z, Q, S et D. R et T changent de rapport. Le clavier est lu via minifb et la disposition peut influer sur les touches.
- En mode NeoGeo, X et W doublent accélération et freinage pour J1, F et G pour J2. En mode Alternate, seul le raccourci d’accélération est actif.
- P met en pause. Échap abandonne. Après deux tours, Entrée passe à la manche suivante. À deux, chaque joueur doit finir.

## Origine des données

Le décodeur extract.rs traite l’ADF Amiga Angels fourni localement, dont le SHA-256 est 6a7c7cac2d122795c3e254348e4519f0838ed7e535ba10c60406c1adffe1c02d. Il produit data/graphics.bin, 803584 octets, SHA-256 a7589d461f9beda0ab6cbaf5073a1a9e97867c0486994675c7a5f76f8aa85cdd. Le paquet ne contient ni la disquette ni un exécutable Amiga. Le programme Rust lit les dessins et les données, sans exécuter de routines du jeu original.

Les voitures et leurs masques, les feux, les numéros, les instruments, les panoramas, les motifs de chaussée, les tables de perspective, les palettes des parcours et les événements de décor proviennent de la disquette. Les palettes complémentaires des objets et les repères des sprites suivent la documentation technique de l’atelier. Les images RGB incluses ui0 à ui3 viennent des captures du projet Arcade de décembre 2026, dans l’ordre accueil, crédits, lecteur et options. Le curseur, les réglages et la sélection de piste sont pilotés par le code Rust. Game Information décrit les commandes de cette version.

## Portée de cette version

Le moteur exploite les données de virages et de décor des 32 circuits et de l’entraînement. Les longueurs restent normalisées. La gestion des pentes, les distances, le comportement des vingt pilotes, les règles de championnat, la cadence et les palettes dynamiques restent des adaptations. La consommation dépend de la distance et de l’accélérateur. Le carburant reste indicatif. Les arrêts aux stands, le son et la reproduction au pixel près ne sont pas validés. Le compteur Amiga indique des miles par heure. Le bandeau supérieur ajoute la vitesse en km/h.

Les 38 tests Rust comprennent la simulation des 33 parcours, le rendu des deux formats sur les segments de chaque parcours et le contrôle de séparation des vues. Ils ne constituent pas une comparaison intégrale avec un Amiga. Le jeu Windows utilise un rendu logiciel. Le dossier ir68 contient les dix-huit fonctions exportées en assembleur 68000 et le contrat de registres. La [cartouche 0.8.7](../neo/README.md) possède son propre banc de contrôle sous Geolith.

## Construction

Les ressources sont incluses. Pour tester et compiler sans [build.ps1](../build.ps1), lancer cargo test --release --locked puis cargo build --release --locked. Le moteur se trouve dans src/race.rs et src/projection.rs, le rendu dans src/video.rs, les menus dans src/lib.rs et la fenêtre dans src/main.rs. La variable FRAMES peut pointer vers un dossier existant pour enregistrer les images PPM du test preview.

Pour régénérer les données à partir de la même édition, vérifier d’abord l’empreinte de l’ADF. Depuis le répertoire du projet, compiler avec rustc --edition 2021 extract.rs -o extract.exe puis lancer ./extract.exe suivi du chemin de l’ADF décompressé. Le décodeur est spécifique à cette édition. Recompiler ensuite le programme pour intégrer la banque.

Pour régénérer le sous-ensemble IR68, utiliser Cargo nightly avec rust-src, Python et llvmlite 0.50.0. Appeler ./export.ps1 -IR68 suivi du chemin de l’atelier IR68 23 contenant ir23c.py. Le script écrit dans export. Les fichiers fournis dans ir68 ont été générés avec rustc 1.98.1, build-std et les sources correspondantes de core. Une autre révision de LLVM peut produire des formes différentes.
