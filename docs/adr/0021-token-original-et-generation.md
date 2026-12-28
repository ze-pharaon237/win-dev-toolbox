# 0021 : token d'origine, dates, génération et couleurs des états du JWT

**Date :** 2026-12-28
**Complète :** la fiche [02-jwt](../cadrage/02-jwt.md) (RG-74, RG-76, RG-79, RG-104, RG-110, RG-126, RG-130, section « Écran »).
**Modifié par :** l'[ADR 0023](0023-etats-au-dessus-des-blocs.md), qui remplace RG-157 par RG-168.

## Pourquoi

La fiche dit que je peux afficher, copier et reprendre le token d'origine (RG-104), sans dire où. Elle ne donne pas non plus les valeurs du choix « Déjà expiré » (RG-126). Enfin, le contenu `{}` créé par RG-110 gêne le collage suivant : le texte collé s'ajouterait à côté, et le JSON serait incorrect.

Les états du token étaient de simples textes : sans couleur, un problème ne se remarquait pas.

## Décision

| N° | Règle ajoutée |
|---|---|
| **RG-157** | Une ligne toujours visible, au-dessus du champ du token, contient la liste déroulante des anciens tokens (RG-130) et, à côté, un bouton « Original ». Il recharge le token collé, tel quel, avec son en-tête et son contenu. Il est désactivé quand il n'y a rien à reprendre |
| **RG-158** | Un texte collé dans un contenu `{}` créé par l'outil (RG-110) le remplace |
| **RG-159** | « Déjà expiré » écrit `iat` à il y a 2 h, et `exp` à il y a 1 h : même une API qui tolère quelques minutes d'écart le refuse. Les deux autres choix écrivent `iat` à maintenant |
| **RG-160** | L'état de la signature et la validité dans le temps sont chacun dans une pastille arrondie, avec une icône et un texte de la couleur de l'état. Grise pendant l'attente de RG-79 |

| Couleur (RG-160) | Signature | Validité |
|---|---|---|
| Vert | Valide | En cours |
| Bleu | Non vérifiée, non signé | Sans expiration |
| Orange | À signer, périmée, vérification impossible | Pas encore valable |
| Rouge | Invalide | Expiré |

- La liste déroulante arrive à la livraison 3, avec les anciens tokens. Le bouton « Original » arrive à la livraison 2.
- Jusqu'à la livraison 3, « Original » abandonne les modifications. À la livraison 3, le token affiché rejoindra la liste (RG-130).

## Conséquences

- La ligne prend un peu de hauteur au champ du token.
- **Écarté :** afficher l'original à la place du token, avec un bouton pour y revenir. Un clic de plus pour le même résultat.
