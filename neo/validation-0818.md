# Trafic et contacts · 0.8.18

## Lire le comparatif

Les deux films suivent le même scénario de conduite et de changements de caméra sur les circuits 1 et 25. Le pilote de démonstration corrige le volant à partir de la position réelle. Une collision différente suffit donc à modifier les commandes suivantes, l’ordre du peloton et la vitesse au même instant. Le comparatif juxtapose les prises à temps égal, au tiers de leur vitesse. Les deux versions gardent leurs propres images.

| Repère du film de 0.8.17 | Diagnostic et correction |
| --- | --- |
| 0 min 04 | J1 demandait de tourner à droite alors que la voiture voisine le bloquait. La caisse et les faisceaux de J1 ou J2 suivent le déplacement latéral effectif quand le conducteur braque. Le volant du cockpit conserve la commande. |
| 0 min 56 | Dans la vue haute, la sélection écartait une voiture proche et changeait les palettes de la jaune et de la verte sur un changement d’ordre. Chaque pose réserve désormais sa largeur exacte, en commençant par les plus proches. Les voitures admises sont dessinées du fond vers la caméra. |
| 1 min 11 à 1 min 12 | La perspective emploie la pente entre deux points de la même courbe que la route. Un contact latéral profond pouvait aussi repousser le joueur derrière un pare-chocs et décaler toute la scène. Les contacts sont contrôlés avant présentation. |
| 1 min 14 à 1 min 15 | Les changements de trajectoire étaient synchronisés par secteur et certaines voitures pouvaient dépasser la bordure. Les rivaux suivent maintenant des trajectoires décalées, avec moins de corrections transversales. Le centre reste dans ±96 unités, pour une demi-chaussée de 144 et une demi-largeur arrière de 36. Les joueurs gardent la possibilité de sortir de la route. |

Les poses sont rangées au bord gauche de leurs tuiles avec compensation de l’origine. Cela évite de payer une colonne vide pour certaines largeurs. Les vues solo extérieures peuvent utiliser douze colonnes de plus. Le budget des voitures reste fini, au plus huit en solo, cinq en duo et quatre en cockpit duo. Les feux des adversaires utilisent la place disponible. Une voiture lointaine peut encore entrer ou sortir de cette sélection. Deux silhouettes peuvent se masquer en perspective même si leurs volumes au sol restent disjoints.

## Simulation

[cart.rs](cart.rs) mémorise la dernire position valide, le braquage et le dplacement prévu pour chaque voiture. Le premier calcul conserve les trapèzes et les pénalités de vitesse. Si une voiture recule ou saute de plus de dix unités latérales, la simulation réessaie ce pas sans la poussée latérale du peloton. En cas de blocage persistant, les voitures en contact potentiel avancent ensemble du plus petit déplacement prévu dans leur groupe. La recherche tient compte du bouclage des 8 192 unités du tour. Une séparation supérieure à 63 laisse une longueur complète de 48 même au pas maximal de 15. Le test exprimental de changement de voie après choc reste désactivé.

Le [backend local IR68](codegen/race68.py) vérifie les empreintes des fonctions avant de réutiliser [contacts68](codegen/contacts68.s) et [continuity68](../mesures/0818/continuity68.s). Deux précautions concernent le code Rust générique sur 68000. Un compteur explicite évite qu’un booléen vrai de valeur 255 serve d’incrément. Une table de prédécesseurs explicite le passage de la position 0 à 19 dans la liste circulaire.d

## Reproduire les contrôles

Le comparateur Musashi reçoit deux répertoires contenant chacun target/neo. Depuis le répertoire du projet, après une construction normale, exécuter les commandes suivantes avec les outils de -ratelier IR68.l

~~~bash
mkdir -p reference
cp -R src data neo reference/
(cd reference && LOTUS_GENERIC_CONTACTS=1 bash neo/build.sh)
LOTUS_CHECK_MOTION=1 python3 -B neo/replay.py reference . --jobs 8 > mesures/motion.csv
~~~

Les [66 relectures](../mesures/0818/motion.csv) comparent les états de course, la mémoire vidéo et les palettes sur les mêmes commandes. Le contrôle complémentaire vérifie à chaque pas complet la progression, les amplitudes latérales et les deux extrémités communes des trapèzes. Le [banc Rust](../mesures/0818/contact-ab.log) couvre les 33 circuits avec et sans la règle expérimentale. La ROM utilise les lignes extra=false.

Les [99 mesures de cadence](../mesures/0818/fps.csv) utilisent Geolith MVS. Ajouter FLEET=traffic aux commandes de test et exécuter ensuite python3 neo/contacts.py target/neo/traffic.bin 1 en solo ou remplacer le dernier argument par 2 en duo. Les fichiers contacts-*.log rapportent uniquement les états achevés observés au rafraîchissement. Les minima sur 60 rafraîchissements comptent les prsentations dans des blocs disjoints. Les résultats décrivent l’émulation, sans mesure sur carte physique.

Après avoir enregistré les deux versions avec shoot.py, lancer `python3 neo/compare_0818.py /chemin/vers/0.8.17 sortie` depuis la 0.8.18. Le montage nécessite les fichiers BGRA de chaque prise et FFmpeg avec drawtext.
