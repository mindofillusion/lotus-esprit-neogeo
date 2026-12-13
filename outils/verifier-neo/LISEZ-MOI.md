# Vérification statique d'un conteneur NeoSD

`python verifier_neo.py chemin/jeu.neo` lit uniquement l'en-tête et la taille du fichier. `--json` produit un rapport exploitable par une autre application. Retour : 0 si aucune anomalie de taille n'est détectée, 1 si la disposition sort du cadre générique documenté, 2 si le fichier ne peut être lu.

La référence est le fichier `readme.txt` de [NeoBuilderUI 1.06](https://stoneagegamer.com/content/flash/neosd/NeoBuilderUI_1.06.zip), section de conversion générique pour créations indépendantes : programme jusqu'à 1+8 Mio, S 512 Kio, M 256 Kio, V commun jusqu'à 16 Mio et C 64 Mio. Cette documentation indique V2 nul pour les jeux indépendants et les deux types ADPCM réunis. Elle date de cette version de l'outil ; d'autres configurations ou firmwares peuvent présenter des possibilités différentes.

Le contrôle ne prouve pas l'acceptation d'une image par la cartouche, sa compatibilité électrique, les adresses de banques, le chargement effectif des échantillons, la fluidité ou les droits de redistribution. Une région vide peut servir à une mise à jour partielle et déclenche un avertissement pour une image autonome. L'outil ne fournit ni jeu, ni BIOS, ni ressource tierce.
