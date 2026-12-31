# Conduite et rendu · 0.8.19

## Conduire

Le plein écran reste actif en solo. La touche C de chaque joueur parcourt les trois vues dans l’ordre arrière, capot, cockpit. Les identifiants internes sont 0, 1 et 2. La vue arrière correspond à la première caméra de la 0.8.18. Le volant animé reste réservé au cockpit solo. En duo, chaque pilote conserve son combiné sans volant.

A accélère, B freine. Relâcher A laisse agir le frein moteur. Anticiper les courbes serrées puis remettre les gaz en sortie. Après une immobilisation au bord, braquer vers l’asphalte en accélérant. Aucun changement de rapport manuel ou drift n’a été ajouté.

## Direction

La 0.8.18 appliquait immédiatement quatre unités de translation latérale. La force centrifuge arrondie à l’entier pouvait rester à zéro, et le moteur reprenait dès que la vitesse dans l’herbe descendait à 68 km/h.

Le [calcul de conduite](cart.rs) travaille à 50 Hz. Chaque joueur a sa vitesse latérale et une fraction de position au seizième d’unité. Le braquage progresse par crans. La réponse conserve trois quarts de l’écart de vitesse latérale à chaque pas. La demande en courbe augmente avec le carré de la vitesse tandis que la capacité de correction plafonne. Les rapports et la courbe de couple [du moteur](motor.rs) sont inchangés.

Le centre franchit le seuil de l’herbe à 108 unités. Au-delà, la résistance augmente au-dessus de 55 km/h. Un premier contact avec l’accotement extérieur à 123 unités au-dessus de 90 km/h coûte 3/8 de la vitesse. Continuer à pousser contre le bord immobilise progressivement la voiture. La limite physique reste à 130. Ces valeurs sont des réglages de jouabilité à tester à la manette. Les trapèzes de collision et la protection contre les reculs sont conservés.

## Image et trafic

- Les points provenaient du bruit de texture ajouté aux tuiles. Le [générateur](assets.rs) conserve désormais les aplats et les bandes de défilement. La demi-largeur de la route peut atteindre zéro. Les bordures et les marques trop petites disparaissent près de l’horizon.
- Chaque pose reçoit une ombre de contact elliptique dans ses pixels transparents. Son empreinte dépend des dimensions de la pose. Le point d’ancrage des pneus est préservé. Aucun sprite d’ombre indépendant n’est envoyé au 68000.
- Les voitures qui reculent dans le champ restent projetées au-delà de la hauteur du joueur. La table de proximité avance par unité de distance. La sélection couvre 22 unités en arrière en vue haute et 44 en vue basse. Les poses plafonnent à 39 pixels de haut. La priorité aux voitures proches et la limite matérielle de colonnes restent applicables.
- Le classement tient compte des vingt voitures, y compris au départ. La recherche de la voiture du joueur dans la liste de profondeur est isolée pour éviter une comparaison écrasée par une instruction MOVE sur 68000.
- Les anciennes poses Arcade spécifiques et leurs faisceaux ne sont plus compilés dans la ROM. Les données de travail restent dans les sources.

## Son

Le pilote du [YM2610](engine.asm) additionnait 116, 5 et 11 pour le niveau de la seconde porteuse de turbine. La valeur 132 ramenée à sept bits devenait 4 et produisait une note soutenue à environ 1 333 Hz quand le turbo retombait. Le pilote fixe les deux atténuations à 127 au repos et sature la seconde. La banque instrumentale V1 reste identique. Le test [check_turbo.py](check_turbo.py) isole le moteur en désactivant le traitement musical uniquement dans la copie en mémoire du test. La prise de course garde la musique et les moteurs.

## Contrôles sur émulateur

- [Accélérateur seul](pedal.py) sur 33 circuits, suivi de la remise en piste. Les journaux new-N.log indiquent la position d’arrêt et la reprise. Les cinq mesures old-N.log correspondent à la 0.8.18.
- [Virage du circuit 1](corner_test.py) à partir de la même grille préparée, sans trafic actif. À 216 km/h en entrée, 27 rafraîchissements hors piste. À 149 km/h, aucun. Après 290 rafraîchissements, le pilote qui freine a parcouru 97 unités de plus. Les commandes et vitesses figurent dans les CSV turn-*.
- [Dépassements](pass_test.py) avec une grille contrôlée dans les trois vues en solo et en duo. Les essais surveillent les colonnes vidéo de la bleue et le passage du repère longitudinal zéro. Le comparatif utilise le départ et les deux dépassements face à la 0.8.18, puis deux passages de la 0.8.19 dans le même virage.
- [Comparaison des trajectoires](../mesures/0819/steering-duo.log), collisions, deux accotements et [banc moteur sur ligne droite simulée](../mesures/0819/dyno.log). Le banc remplace uniquement les courbes en mémoire. Les 99 courses, les prises de jeu et les essais à l’accélérateur seul utilisent les vrais tracés.
- [Vérification Musashi](../mesures/0819/motion.csv) sur 66 courses. Même état, mêmes palettes et même mémoire vidéo pour le calcul générique et les optimisations de collision. Contrôle du déplacement et des deux extrémités communes des trapèzes sur chaque pas de course.
- [Cadence](../mesures/0819/fps.csv) mesurée dans Geolith MVS. Les minima sont des nombres de présentations sur 60 rafraîchissements et ne constituent pas une garantie de cadence constante. La capacité de la cartouche a été contrôlée sur le [plan logique](../mesures/0819/mvs.log).

Depuis la racine du projet, après construction avec IR68 et configuration de GEO_CORE, voici les tests complémentaires.

~~~bash
python3 -B neo/test.py steering
python3 -B neo/test.py duo steering
python3 -B neo/test.py dyno
for n in $(seq 1 33); do python3 -B neo/pedal.py "$n" check; done
for mode in solo duo; do
  python3 -B neo/check_turbo.py "$mode" check
  for v in 0 1 2; do python3 -B neo/pass_test.py "$v" "$mode" check; done
done
for mode in neutral gas brake; do python3 -B neo/corner_test.py "$mode"; done
mkdir -p reference
cp -R src data neo reference/
(cd reference && LOTUS_GENERIC_CONTACTS=1 bash neo/build.sh)
LOTUS_CHECK_MOTION=1 python3 -B neo/replay.py reference . --jobs 6
~~~

Pour refaire le comparatif, générer également les prises day-solo et pass-solo0, pass-duo0 sur la ROM 0.8.18 avec le même script de dépassement sans l’option check. Lancer ensuite `python3 neo/compare_0819.py /chemin/vers/0.8.18 sortie` depuis la 0.8.19.
