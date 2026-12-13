# Notes d'implémentation et limites

Ces notes décrivent les prototypes expérimentaux, sans fournir leurs données de jeu. Le portage complet, l'équivalence avec l'original et la compatibilité avec une NeoSD MVS physique ne sont pas établis.

## Vidéo et circuits

Le moteur préparatoire construit, pour chaque position de circuit, des vues de route à partir d'une représentation de courbure et de pente. Les vues sont découpées en colonnes de tuiles ; des tables de groupes, de colonnes et de paires tuile-attribut évitent d'enregistrer directement chaque image développée. Les accès restent indexés pendant la course. Les projections des adversaires et de leur hauteur sont également stockées sous une forme partagée entre circuits.

En mode solo, la présentation utilise toute la hauteur de la vue ; en mode deux joueurs, elle conserve deux vues. Les objets, les voitures, le tableau de bord et le décor sont rendus avec des sprites et des données de jeu spécifiques. Un rideau remplace le visuel du stand. Les cas limites, notamment le raccord entre les modes, les pentes et l'ensemble des publicités, demandent encore une vérification plus large.

Pour réduire le stockage programme, les cartes d'index sont décompressées au chargement du circuit puis conservées en mémoire ; un cache évite de recharger les mêmes données entre deux courses sur la même piste. Le prototype emploie notamment un décodeur [LZSA](https://github.com/emmanuel-marty/lzsa) et des données chargées en dehors du rendu courant. Les licences applicables aux décodeurs doivent être conservées dans toute distribution qui les inclurait ; aucun décodeur tiers n'est inclus dans ce dépôt.

## Mémoire et fluidité

Le fichier `.neo` contient un en-tête puis les régions programme, caractères fixes, programme sonore, échantillons et sprites. Pour la disposition générique des jeux indépendants, le fichier d'aide de [NeoBuilderUI 1.06](https://stoneagegamer.com/content/flash/neosd/NeoBuilderUI_1.06.zip) indique notamment un programme fixe de 1 Mio et jusqu'à 8 Mio commutables. Cette documentation décrit cet outil et ne prouve pas les possibilités de tous les firmwares.

Une branche expérimentale contenant 33 circuits occupe 19 Mio en P malgré plusieurs déduplications exactes : elle dépasse donc la limite générique documentée. Un prototype distinct ne contenant que les sept premiers circuits occupe 5 Mio en P et 32 Mio en C, et utilise une région audio V commune. Un second prototype limité contient les quinze premiers circuits : P occupe 9 Mio, C 64 Mio et la région V est commune. Les sept premiers circuits forment le championnat EASY ; huit autres sont proposés en course libre. Les autres championnats et circuits sont absents. Ces prototypes ne remplacent pas la version complète.

En Geolith MVS, 42 scénarios courts combinant ces sept pistes, les trois voitures et les modes un et deux joueurs ne montrent pas de nouveau retard dans les fenêtres observées de 681 images. Des captures à des positions contrôlées correspondent à celles des prototypes précédents. Sur le prototype à quinze circuits, 90 scénarios courts couvrant trois voitures et les modes un et deux joueurs n'ont montré aucun retard supplémentaire dans les fenêtres de 681 images examinées. Une reconstruction exhaustive des données de route et objets a également été comparée à sa source pour ces quinze circuits. NeoBuilder 1.06 a reconstitué des régions identiques octet pour octet ; cela ne vérifie pas le matériel. Dans un autre banc artificiel qui saute entre 64 positions, les 15 séries solo concordent ; en écran partagé, 56 images sur 9 015 diffèrent de la référence et leur origine reste à étudier. Ces vérifications couvrent des scénarios limités : elles ne démontrent ni la fluidité de toutes les courses, ni la compatibilité matérielle. Un championnat parcouru avec des arrivées simulées vérifie le déroulement des écrans et scores, pas la possibilité de remporter toutes les courses en conduite réelle.

## Audio

Les musiques du prototype proviennent d'une conversion hors ligne : les modules sont rendus en PCM puis encodés en ADPCM-B ; les effets utilisent ADPCM-A. Le son moteur emploie un échantillon existant dont la hauteur varie avec le régime interne. Les ajustements par modèle restent expérimentaux et ne sont pas des enregistrements des vraies voitures.

Une variante regroupe les échantillons ADPCM-A et ADPCM-B dans une région V commune et décale les adresses des données B ; les données audio restent inchangées. Des extraits capturés en émulation ont été comparés entre les deux dispositions. La restitution, les temporisations du pilote et le chargement effectif restent à vérifier sur la cartouche et le matériel visés.

## Conduite et validation

Le prototype principal met à jour son moteur à 25 Hz ; une étude antérieure de l'original Amiga a observé une cadence de 50 Hz PAL. Des variantes à 50 Hz ont été explorées sans validation suffisante et ne sont pas promues. La conduite tient compte notamment de la vitesse, des rapports, des virages, des pentes, des collisions et de l'adhérence. Les paramètres propres aux trois modèles sont des réglages de jeu fondés sur des caractéristiques publiées et des estimations : des courbes de banc complètes n'ont pas été retrouvées. Les maxima publiés incluent par exemple 281 ch à 5 300 tr/min et 420 N·m à 2 500 tr/min pour la [300 Atlantique monoturbo](https://www.automobile-sportive.com/guide/venturi/atlantique300.php), et 408 ch à 6 000 tr/min pour la [400 GT](https://www.automobile-sportive.com/guide/venturi/400gt.php). Ces points ne permettent pas de reconstituer des courbes de banc. La sensation de conduite, les classements et les performances réelles des véhicules ne sont pas considérés comme reproduits de façon démontrée.

Les tests automatisés contrôlent notamment des transitions de menus, des sélections de voitures, des états de course, des changements de mode et certaines mesures de cadence. Les données de référence, captures de jeu, fichiers exécutables et ressources de tiers restent hors de ce dépôt.
