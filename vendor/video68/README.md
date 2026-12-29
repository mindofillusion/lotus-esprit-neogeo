# video68 0.1.0

Cette copie locale du SDK Rust est la même que celle utilisée depuis Arcade 0.5. Le jeu dépend de cette bibliothèque no_std par un chemin Cargo relatif. Il peut ainsi être compilé indépendamment du dépôt du compilateur.

Le mode Horizon + utilise [Horizon::skip](src/horizon.rs) pour limiter les objets de décor ajoutés au loin. Les indices de taille augmentent lorsque le sprite rétrécit. Le moteur conserve les quatre premières positions et peut retirer les ajouts de classe 14 ou supérieure à partir de vingt événements. Le filtre ne retire pas les concurrents ni les panneaux du mode de référence.

Les autres modules traitent notamment du tri, des priorités, de la réservation des sprites, du balayage des lignes et des palettes. Pour exécuter les 29 tests de la bibliothèque depuis la racine du jeu, utiliser la commande suivante.

~~~powershell
cargo test --release --manifest-path vendor/video68/Cargo.toml
~~~
