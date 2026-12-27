# NgBlays - Dev ToolBox

Appli Windows de bureau qui regroupe de petits outils de développement et fonctionne en local : aucune donnée ne sort du PC. Écrite en Rust, avec egui.

**État :** fondations en cours. L'appli s'ouvre sur une fenêtre vide, aucun outil n'est encore disponible.

## Développer

Il faut `make` et Docker, rien d'autre.

| Commande | Effet |
|---|---|
| `make check` | Vérifie le formatage, le lint, les tests et les dépendances |
| `make build` | Produit `dist/NgBlays-DevToolBox.exe` |
| `make fmt` | Remet le code en forme |
| `make lock` | Met `Cargo.lock` à jour après un changement de version |
| `make clean` | Supprime `target/` et `dist/` |

Le premier lancement est long : il prépare l'image Docker et compile les bibliothèques.

La version est écrite à un seul endroit, dans le `Cargo.toml` de la racine. Une PR doit l'augmenter, ou porter le label `sans-release`.

## Documentation

- [Projet](docs/projet.md) : but, contraintes, architecture et feuille de route.
- [Fondations](docs/cadrage/01-fondations.md) : règles et critères de l'étape en cours.

## Licence

[MIT](LICENSE)
