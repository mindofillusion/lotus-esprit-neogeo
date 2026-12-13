# Lotus / Venturi Neo Geo — documentation et outils

Ce dépôt documente une adaptation expérimentale de jeu de course vers Neo Geo et rassemble des outils indépendants. Le projet est en cours : les versions de travail ne sont pas déclarées compatibles avec toutes les configurations matérielles et les championnats n'ont pas tous été validés en jeu.

Aucune ROM, aucun BIOS, aucune image de jeu, musique, graphisme, marque graphique ou autre ressource de tiers n'est distribué ici. L'outil fourni inspecte un fichier que l'utilisateur possède déjà ; il ne le modifie pas et ne fournit aucun contenu de jeu.

## Vérifier un conteneur NeoSD générique

L'outil dans `outils/verifier-neo/` lit l'en-tête d'un fichier `.neo`, vérifie la cohérence de la taille et la compare aux limites documentées par le fichier `readme.txt` de [NeoBuilderUI 1.06](https://stoneagegamer.com/content/flash/neosd/NeoBuilderUI_1.06.zip) pour les jeux indépendants génériques. Il vérifie notamment la taille de P et l'usage d'une région audio V commune. Il accepte un fichier local et fonctionne avec Python 3, sans dépendance externe :

```sh
python outils/verifier-neo/verifier_neo.py chemin/jeu.neo
python outils/verifier-neo/verifier_neo.py chemin/jeu.neo --json
python outils/verifier-neo/test_verifier.py -v
```

Une vérification d'en-tête ne permet pas de confirmer la compatibilité effective avec une cartouche, une version de firmware ou une machine physique. La documentation et les limitations détaillées sont dans le sous-dossier de l'outil.

Des [notes d’implémentation](docs/implementation.md) détaillent le rendu, l’audio et les vérifications disponibles.

## Pistes techniques en cours

Le moteur expérimental utilise des données de route précalculées et bancarisées ; la priorité est de conserver la fluidité tout en réduisant la taille de la zone programme. La compression d'un flux global ne suffit pas : la route et les objets nécessitent des accès pendant la course, avec des contraintes de mémoire et de temps processeur, particulièrement à deux joueurs. Des essais de déduplication et de chargement entre courses sont en cours ; les formats utilisés et leurs performances doivent encore être validés sur matériel réel.

Les réglages des moteurs de véhicules s'appuient pour le moment sur des caractéristiques publiées et des estimations. Les courbes complètes mesurées et la ressemblance sonore avec les véhicules n'ont pas été établies. Les futures musiques de remplacement doivent être sélectionnées et leurs droits vérifiés avant toute diffusion.

L'outil indépendant `tools/verifier_circuit.py` vérifie certains invariants structurels d'un atlas décompressé fourni localement. Il ne contient pas de données de jeu et ne valide pas la jouabilité, les banques ou le matériel. Format et limites : [vérification d'un circuit](docs/verification-circuit.md).
