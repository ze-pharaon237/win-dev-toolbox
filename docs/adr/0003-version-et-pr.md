# 0003 : une seule version, contrôlée à chaque PR

**Date :** 2026-12-27
**Complète :** la fiche [01-fondations](../cadrage/01-fondations.md) (F-07, F-19) et l'[ADR 0001](0001-ci-tests-unitaires.md) : la CI contrôle aussi la version.

## Décision

- Le numéro de version est écrit à un seul endroit : `version`, dans le `Cargo.toml` de la racine, au format `X.Y.Z`. Tous les programmes du projet en héritent. `Cargo.lock` le recopie, et `make lock` le met à jour.
- `main` sera bloquée : tout changement passera par une PR, qui devra réussir deux contrôles.

| Contrôle | Réussit si |
|---|---|
| `check` | `make check` passe |
| `version` | La version est supérieure à celle de `main`, ou la PR porte le label `sans-release` |

## Conséquences

- Une PR sans effet sur l'appli (documentation, CI) porte le label `sans-release`.
- Ajouter ou retirer le label relance seulement le contrôle `version`.
- Dans la protection de `main`, exiger une branche à jour avant la fusion. Sinon, deux PR ouvertes en même temps pourraient prendre le même numéro.
