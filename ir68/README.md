# Export pour Motorola 68000

Pour construire la cartouche jouable, consulter [le guide Neo Geo](../neo/README.md).

Le jeu Windows appelle les fonctions Rust. Le dossier contient les sorties de 18 fonctions isolées destinées au portage. Le fichier [abi.json](abi.json) indique les registres, les opérations et les budgets estimés. Les valeurs de cycles concernent ces routines seules.

La version 0.6.1 ajoute car_stage_offset, qui calcule la position du mot de taille d’une voiture dans la banque de perspective. La profondeur d’entrée est comprise entre 0 et 127. La fonction points suit le classement à vingt pilotes.

## Reproduire

Installer Python, llvmlite 0.50.0 et Rust nightly avec rust-src. Depuis la racine du jeu, exécuter dans PowerShell avec Git disponible.

~~~powershell
git clone https://github.com/mindofillusion/ir68.git ../ir68
git -C ../ir68 checkout --detach de1f22ab79060261dd2db87e6c923bf0ddeab5d7
py -m pip install -r ../ir68/requirements.txt
rustup toolchain install nightly --component rust-src
./export.ps1 -IR68 ../ir68
~~~

Le script produit l’IR LLVM de la bibliothèque no_std pour m68k-unknown-none-elf puis appelle ir23c.py en mode asm-only. Comparer les fichiers .s du dossier export aux fichiers de ce dossier. Le script ne lie aucune ROM. La chaîne de vérification a utilisé rustc 1.98.1 avec les sources core correspondantes. L’empreinte source dans abi.json dépend du module LLVM produit.

Avec [IR68 de1f22a](https://github.com/mindofillusion/ir68/tree/de1f22ab79060261dd2db87e6c923bf0ddeab5d7), les 18 fonctions sont reconnues et les 18 fichiers assembleur sont identiques à ceux du paquet Arcade. Aucune modification du compilateur n’a été nécessaire.
