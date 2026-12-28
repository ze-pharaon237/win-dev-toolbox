# 0022 : fermeture, épingles et anciens tokens du JWT

**Date :** 2026-12-28
**Complète :** la fiche [02-jwt](../cadrage/02-jwt.md) (RG-116, RG-121, RG-130, RG-135) et l'[ADR 0015](0015-question-a-la-fermeture.md).

## Pourquoi

La fiche laisse quatre cas ouverts : la fermeture quand l'enregistrement échoue, la question quand le JWT n'a pas été ouvert, la place d'une page épinglée, et ce que montre une ligne de la liste des anciens tokens.

## Décision

| N° | Règle ajoutée |
|---|---|
| **RG-161** | À la fermeture, si une page à garder ne peut pas être enregistrée, l'appli reste ouverte et un message le dit. Une page à ne pas garder n'empêche jamais de fermer |
| **RG-162** | Si l'outil n'a pas été affiché depuis le lancement, la question n'est pas posée et ses pages restent telles quelles. Avec « Ne pas garder », les pages non épinglées sont quand même supprimées (RG-30) |
| **RG-163** | Les pages épinglées sont regroupées en haut de la liste. Une page qui n'est plus épinglée passe juste sous ce groupe |
| **RG-164** | Chaque ligne des anciens tokens montre l'heure du remplacement et la fin du token : le début est presque toujours le même |

## Conséquences

- Disque plein, l'appli ne se ferme qu'après avoir libéré de la place, supprimé les pages concernées ou répondu « Ne pas garder ».
- **Écarté :** « Fermer quand même », qui perdrait un contenu que j'ai demandé à garder.
