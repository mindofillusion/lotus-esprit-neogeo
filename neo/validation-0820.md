# Conduite, adversaires et volant · 0.8.20

## Référence

Le fichier de départ est l’ADF de Lotus Esprit Turbo Challenge fourni par le propriétaire du projet, édition Angels. Son SHA-256 est 6a7c7cac2d122795c3e254348e4519f0838ed7e535ba10c60406c1adffe1c02d. Le banc PUAE utilise le profil A500 PAL, le Kickstart 1.3, un joueur, Italy, la commande normale et la boîte automatique.

L’ADF contient le programme compilé. L’étude combine lecture du désassemblage 68000 en mémoire et entrées de manette contrôlées. Les adresses de repérage suivantes sont propres à ce chargement. Les calculs ont été réécrits en Rust. Les mesures et données de calibration sont conservées séparément des instructions du programme Amiga.

| Zone observée | Fonction |
| --- | --- |
| 0x77F92 à 0x7820E | Régime, rapport, accélération, frein et commande latérale |
| 0x78210 à 0x782B6 | Avance, déplacement transversal et limite extérieure |
| 0x76FE2 à 0x77082 | Limites de passage des adversaires selon les obstacles |
| 0x79F68 à 0x7A068 | Vitesse, déport et échanges entre adversaires |
| 0x77D9E à 0x77E84 | Contact du joueur avec le trafic |

## Joueur

Le [modèle à 50 Hz](pal.rs) conserve la vitesse interne et convertit en km/h pour l’affichage. Le décompte des tours et la projection restent propres à la Neo Geo. Un appui maintenu construit le braquage jusqu’à 32 dans chaque direction. Après relâchement, il revient d’un cran par pas. Le contre-braquage accélère ce retour. Le déplacement transversal dépend du braquage, de la vitesse, des gaz et de la courbure. La formule en carré de la vitesse de la 0.8.19 a été retirée.

Le rapport supérieur est demandé en montée de régime à partir de 4 000 tr/min, le rapport inférieur sous 2 500 tr/min quand le régime ne monte plus. Le changement doit laisser le moteur dans sa plage de fonctionnement. Les données de la vraie SE conservées dans motor.rs ne commandent plus la conduite. Les jauges, le rapport et le son utilisent la simulation de course.

La résistance de l’herbe augmente en deux étapes. La limite latérale bloque la dérive vers l’extérieur et laisse la voiture avancer. Dans cette configuration, garder A enfoncé peut donc suffire à progresser lentement sans piloter. Le premier circuit a été [testé avec A seul](../mesures/pedal.log). Le portage garde ses deux tours et ses propres conditions de classement. Il ne reproduit pas tout le championnat, les arrêts au stand ou les pannes de carburant.

## Trafic et contacts

La vitesse cible des adversaires combine une valeur de circuit et un décalage individuel. À chaque pas, la voiture rattrape une fraction de l’écart restant. Elle traverse la route à raison d’une ou deux unités par pas. Hors de son couloir, elle revient de quatre unités en inversant le déport si nécessaire. Le [calcul des couloirs](corridors.py) utilise les quatre emplacements d’obstacles de chaque segment et propage les rétrécissements vers les segments précédents. Pour régénérer les données, lancer python3 neo/corridors.py /chemin/Lotus.adf sur le même exemplaire. Les 33 suites de courbure et pente sont comparées à courses.bin avant écriture.

La version Amiga conserve un ordre longitudinal et échange vitesse, cible et déport quand deux adversaires se rattrapent. Un contact latéral avec le joueur peut repousser un adversaire et inverser son déport. Un joueur qui percute l’arrière d’une voiture plus lente conserve cinq huitièmes de sa vitesse et reçoit une impulsion latérale. Cette perte ne s’applique plus à une simple sortie de route.

Le [portage](cart.rs) conserve les trapèzes, les protections contre les sauts et les trois caméras. L’espacement des adversaires est adapté à la longueur des sprites. Le tirage des adversaires est fixé à un départ observé en Italie. Le dernier circuit sans valeur de trafic ordinaire reprend la base du premier en course libre. Les 22 derniers pixels de déplacement latéral compriment le bas-côté dans les limites du dessin Neo Geo. La courbure et la pente sont représentées par segment. La convergence des trajectoires après un choc, les objets de bord de piste et les collisions entre joueurs ne sont pas certifiés identiques à l’Amiga.

## Vérification

- [Banc moteur](../mesures/amiga.csv). Le banc maintient la position longitudinale en ligne droite, sur une copie de travail en mémoire. Les colonnes donnent les vitesses internes au pas pair depuis le départ. À partir du pas 1 368, deux essais relâchent les gaz ou freinent. Deux autres imposent les positions 208 et 224, avec effet mesuré au pas 1 370. Le [test Rust](check_pal.rs) vérifie les 884 valeurs de chaque colonne, soit 4 420 comparaisons exactes.
- [Comparaison de la ROM](../mesures/rom-italie.csv). Sous Geolith, piste rendue droite en mémoire et trafic écarté pour le test. Les 120 lectures sur des pas terminés concordent en vitesse interne et en régime avec l’accélération A500. Cette comparaison ne mesure pas les virages.
- [Grille de départ Amiga](../mesures/rivaux.csv). Le [modèle de contrôle indépendant](check_rivals.py) retrouve les 1 121 états des 19 voitures pendant 59 pas et 66 échanges. Au pas 60, le joueur entre en contact avec la dernière voiture. La simulation sans joueur prévoit x = 1 et l’Amiga donne x = 46 avec inversion de direction. Ce test documente le comportement d’origine, il ne compare pas deux ROM.
- [Comparaison Musashi](../mesures/check.csv). Sur les 33 circuits en solo et en duo, les calculs génériques et optimisés du portage produisent les mêmes états et le même contenu vidéo. Les contrôles de déplacement et de séparation des trapèzes sont actifs. La référence est une compilation avec LOTUS_GENERIC_CONTACTS=1 et le contrôle utilise LOTUS_CHECK_MOTION=1 python3 neo/replay.py /chemin/reference . --jobs 12.
- Le [volant](../src/panel.rs) conserve sa jante, le repère jaune et neuf angles. La planche comparative juxtapose la 0.8.19 puis la 0.8.20 en haut, les deux braquages de la 0.8.20 en bas. Le test du combiné duo vérifie son indépendance du braquage.

## Cadence Geolith MVS

| Essai | Images/s moyennes | Minimum de présentations sur 60 rafraîchissements |
| --- | ---: | ---: |
| [Solo, circuit 1](../mesures/solo.log) | 49,994 | 50 |
| [Duo, circuit 4](../mesures/duo.log) | 50,032 | 50 |
| [Deux cockpits, circuit 4](../mesures/cockpit.log) | 49,988 | 49 |

Le compteur suit les bascules de page à la fréquence vidéo de la Neo Geo. La moyenne peut dépasser légèrement 50 sur une fenêtre finie. Ces trois chronométrages ne garantissent pas une cadence fixe partout. Le [contrôle de capacité](../mesures/mvs.log) vérifie le placement logique et l’entrelacement des puces. Aucun test sur carte physique n’a été réalisé.
