# 0008 : précisions pour la livraison 3

**Date :** 2026-12-27
**Complète :** la fiche [01-fondations](../cadrage/01-fondations.md) (F-10, RG-05, RG-37, RG-41, RG-42) et l'[ADR 0004](0004-contenu-livraison-2.md).

## Décision

| Sujet | Précision |
|---|---|
| Groupe « Mises à jour » (F-10) | Affiché dès la livraison 3, mais grisé, avec la mention « Disponible dans une prochaine version ». Il devient actif à la livraison 7 |
| Durée du journal (RG-42) | 7, 14, 30 ou 90 jours dans les réglages. Une autre durée, d'au moins un jour, est possible en modifiant `settings.toml` |
| Thème et langue (RG-38, RG-59) | Tant que je n'ai rien choisi, ils suivent Windows et ne sont pas écrits dans `settings.toml` |
| Fichier de réglages illisible (RG-37) | Renommé `settings.invalid.toml`, puis `settings.invalid-2.toml`, etc. : un fichier déjà mis de côté n'est pas écrasé. S'il ne peut pas être renommé, rien n'est enregistré |
| Réglage inconnu dans `settings.toml` | Ignoré, pour qu'une ancienne version lise le fichier d'une plus récente. Il disparaît au prochain enregistrement |
| Bandeau (RG-37, RG-41) | Sous la barre de titre, avec une croix pour le fermer. Il sert aussi quand un enregistrement échoue |
| Fenêtre unique (RG-05) | En plus du mutex, un signal en mémoire (événement nommé de Windows) demande à la fenêtre ouverte de revenir au premier plan. Le second lancement se ferme sans rien écrire |

## Dépendance

`chrono` (licence MIT ou Apache 2.0) est ajoutée pour l'heure locale et le calcul des jours. La bibliothèque standard de Rust ne connaît pas l'heure locale. Sans `chrono`, il faudrait un appel `unsafe` à Windows et un calendrier écrit à la main.
