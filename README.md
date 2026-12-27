# NgBlays - Dev ToolBox

Appli Windows de bureau qui regroupe de petits outils de développement et fonctionne en local : aucune donnée ne sort du PC. Écrite en Rust, avec egui.

**État :** fondations en cours. L'appli s'ouvre sur un accueil, en français ou en anglais, avec un thème clair et un thème sombre. Elle garde ses réglages et tient un journal. Aucun outil n'est encore disponible.

## Fichiers de l'appli

L'appli n'écrit que dans son propre dossier, celui de l'exe.

| Fichier ou dossier | Contenu |
|---|---|
| `settings.toml` | Réglages, modifiables à la main quand l'appli est fermée |
| `logs/` | Journal, un fichier par jour, jamais le texte saisi. Il se désactive et son niveau se choisit dans les réglages |
| `cache/` | Fichiers temporaires, à supprimer sans risque |

## Développer

Il faut `make` et Docker, rien d'autre.

| Commande | Effet |
|---|---|
| `make check` | Vérifie le formatage, le lint, les tests, la confidentialité et les dépendances |
| `make check-ci` | La même chose sans les tests d'interface et de confidentialité, pour la CI |
| `make build` | Produit `dist/NgBlays-DevToolBox.exe` |
| `make fmt` | Remet le code en forme |
| `make lock` | Met `Cargo.lock` à jour après un changement de version |
| `make clean` | Supprime `target/` et `dist/` |

Le premier lancement est long : il prépare l'image Docker et compile les bibliothèques.

La version est écrite à un seul endroit, dans le `Cargo.toml` de la racine. Une PR doit l'augmenter, ou porter le label `sans-release`.

### Changer un texte

Les textes de l'appli sont dans `crates/app/locales/`, un fichier par langue. `make check` échoue si un texte manque dans l'une des deux.

### Ajouter un outil

1. Créer le dossier `crates/app/src/tools/<outil>/`. Il contient tout ce qui concerne l'outil : sa logique dans un fichier sans egui, son affichage et ses textes dans les deux langues.
2. Y implémenter le trait `Tool`, décrit dans `crates/app/src/tools/mod.rs` : icône, nom, description et affichage.
3. Déclarer le module et ajouter l'outil à la liste `all()`, dans ce même fichier `mod.rs`.

L'accueil et la barre de titre l'affichent alors sans autre changement.

## Documentation

- [Projet](docs/projet.md) : but, contraintes, architecture et feuille de route.
- [Fondations](docs/cadrage/01-fondations.md) : règles et critères de l'étape en cours.

## Licence

[MIT](LICENSE)
