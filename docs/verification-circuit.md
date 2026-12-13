# Vérification structurelle d'un atlas de route

Cet outil autonome est une première brique de vérification pour un éventuel éditeur de circuits. Il vérifie quelques contraintes du moteur Venturi expérimental à 15 circuits : tailles de tampons en RAM, nombres et longueurs d'enregistrements, puis références effectivement atteignables des cartes vers les groupes, colonnes, tuiles C et palettes. Aucun fichier de jeu, aucune image ni aucune ROM ne sont fournis.

Il **ne crée ni ne modifie de circuit**. Un résultat positif ne démontre ni l'acceptation des courbes et objets par le moteur, ni la validité des changements de palette, du placement dans les banques, des transitions, de la conduite, de la fluidité ou du fonctionnement sur NeoSD. La vérification complète exigera aussi la construction et l'exécution sur les cibles appropriées. Les entrées non atteintes par les cartes sont volontairement ignorées.

Les données doivent avoir déjà été extraites et décompressées légalement par l'utilisateur. Le manifeste JSON référence des fichiers binaires existants par des chemins relatifs à son propre répertoire ; les entiers des six tableaux sont des mots 16 bits en ordre gros-boutiste.

```json
{
  "segments": 1,
  "samples": 16,
  "c_tiles": 2,
  "files": {
    "maps": "maps.bin",
    "map_groups": "map_groups.bin",
    "column_refs": "column_refs.bin",
    "column_top": "column_top.bin",
    "column_bottom": "column_bottom.bin",
    "tile_pairs": "tile_pairs.bin",
    "slopes": "slopes.bin",
    "hazards": "hazards.bin",
    "models": "models.bin",
    "colors": "colors.bin"
  }
}
```

Exécution : `python tools/verifier_circuit.py chemin/manifest.json`. Le code de sortie est 0 si les seuls contrôles indiqués réussissent, 1 si un contrôle ou une lecture échoue. Tests synthétiques : `python -m unittest discover -s tests -v`.


