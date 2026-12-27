# 0009 : le journal peut être désactivé, et son niveau se choisit

**Date :** 2026-12-27
**Complète :** la fiche [01-fondations](../cadrage/01-fondations.md) (F-14, RG-42 à RG-44) et le groupe « Journal » de l'écran Réglages.

## Décision

| N° | Règle ajoutée |
|---|---|
| **RG-65** | Le journal s'active et se désactive dans les réglages. Désactivé, l'appli n'y écrit plus rien, même en cas de plantage. Il est activé par défaut |
| **RG-66** | Le niveau du journal se choisit dans les réglages. Chaque niveau comprend les plus graves. Par défaut : Infos |

| Niveau | Dans le fichier | Ce qu'il ajoute |
|---|---|---|
| Erreurs | `ERROR` | Plantages, et ce que l'appli n'a pas pu faire |
| Avertissements | `WARN` | Problèmes contournés, par exemple un fichier de réglages mis de côté |
| Infos | `INFO` | Démarrages et arrêts, puis les traitements (livraison 4) |
| Débogage | `DEBUG` | Détails : réglages enregistrés, anciens journaux supprimés, fenêtre rappelée par un second lancement |

- Dans `settings.toml` : `log_enabled` (`true` ou `false`) et `log_level` (`error`, `warning`, `info` ou `debug`).
- Quand le journal est désactivé, les fichiers déjà présents restent, puis sont supprimés après la durée choisie (RG-42).

## Conséquences

- RG-43 ne change pas : aucun niveau, même Débogage, ne contient de texte saisi, collé ou produit.
- Au niveau Erreurs ou Avertissements, les démarrages, les arrêts et les traitements réussis ne sont pas notés.
