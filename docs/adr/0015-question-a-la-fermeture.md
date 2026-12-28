# 0015 : garder le contenu d'un outil, au choix à la fermeture

**Date :** 2026-12-28
**Remplace :** dans la fiche [01-fondations](../cadrage/01-fondations.md), les deux choix de RG-03, la suppression immédiate de RG-30 et la dernière phrase de RG-06 (« Sans traitement en cours, l'appli se ferme sans question »).
**Complète :** RG-28, RG-53 et l'[ADR 0007](0007-reglages-par-outil.md), qui laissait à trancher la valeur par défaut.

## Pourquoi

Un travail commencé un jour doit pouvoir reprendre le lendemain, sans tout ressaisir. Garder ou non ce contenu doit rester le choix de l'utilisateur, outil par outil.

## Décision

| N° | Règle modifiée |
|---|---|
| **RG-03** | À la fermeture, le contenu d'un outil suit son réglage : « Demander » (par défaut), « Garder » ou « Ne pas garder » |
| **RG-06** | L'appli se ferme sans question si aucun traitement n'est en cours et si aucun outil réglé sur « Demander » n'a de contenu à garder. Un outil peut aussi prévenir d'une perte, dans la même fenêtre, si sa fiche le prévoit |
| **RG-30** | Avec « Ne pas garder », le contenu de l'outil est supprimé du disque à la fermeture normale de l'appli, sauf ce que l'utilisateur a épinglé. Le réglage peut donc changer à tout moment sans rien effacer du travail en cours |

| N° | Règle ajoutée |
|---|---|
| **RG-102** | La question propose « Garder », « Ne pas garder » et « Annuler », qui laisse l'appli ouverte. Elle nomme les outils concernés, sans citer leur contenu |
| **RG-103** | « Ne plus demander » enregistre la réponse comme réglage des outils nommés. Elle se change ensuite dans les Réglages |

- Un calcul qui se relance sans rien perdre, comme la mise à jour d'un token, ne compte pas comme un traitement en cours : il est abandonné sans question.
- S'il y a aussi un traitement en cours, une seule fenêtre pose les deux questions.
- Installer une mise à jour ferme l'appli : la même question est posée avant (RG-53).
- Si le dossier n'est pas modifiable (RG-41), rien ne peut être gardé : la question n'est pas posée.

## Conséquences

- Un outil peut écrire son contenu sur le disque pendant le travail, quel que soit le réglage, pour libérer la mémoire et reprendre après un plantage. Sa fiche le dit, et l'aide du réglage aussi.
- La réponse à la question décide de ce qui reste après la fermeture. Après un plantage ou un arrêt de Windows, elle n'a pas été posée : rien n'est supprimé, et la dernière session est retrouvée.
- Le contenu gardé est en clair dans `session/`, comme déjà décidé. Le reste est en clair dans `.cache/` ([ADR 0016](0016-dossier-cache-renomme.md)).
