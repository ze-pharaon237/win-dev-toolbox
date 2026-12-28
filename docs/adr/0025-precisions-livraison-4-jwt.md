# 0025 : clés PEM du JWT, cas que la fiche ne tranche pas

**Date :** 2026-12-28
**Complète :** la fiche [02-jwt](../cadrage/02-jwt.md) (RG-80, RG-84 à RG-87, RG-105, RG-109).

## Pourquoi

En codant les clés PEM, cinq cas n'avaient pas de réponse dans la fiche. Une signature `PS…`, par exemple, contient une part de hasard : la refaire à chaque calcul changerait le token à chaque mise en forme, et à chaque réouverture de la page.

## Décision

| N° | Règle ajoutée |
|---|---|
| **RG-170** | Dans la liste des algorithmes, chaque ligne montre une famille : `HS…`, `RS…`, `PS…`, `ES…`, puis `EdDSA` et `none`. Les quatorze choix se voient sans défiler, même à la taille minimale |
| **RG-171** | Un token dont la signature est déjà valide avec la clé présente n'est pas signé de nouveau. Il ne change que si l'en-tête, le contenu, l'algorithme ou la clé change |
| **RG-172** | Une clé pas encore reconnue, ou illisible, est masquée comme un secret, avec un bouton pour l'afficher |
| **RG-173** | Une clé RSA trop courte pour contenir la signature donne « Vérification impossible », avec la raison. En pratique : 1024 bits avec `PS512`. Un type de clé ou une courbe que l'outil ne connaît pas a aussi son message |
| **RG-174** | Si le texte collé contient plusieurs blocs PEM, la première clé prise en charge est utilisée. Un certificat ou un bloc `EC PARAMETERS` placé avant elle est ignoré |

## Conséquences

- « Retirer la clé » vide aussi l'historique d'annulation du champ : `Ctrl` + `Z` ne la fait pas revenir.
- **Écarté :** une liste d'une seule colonne. Elle dépasse la hauteur minimale de la fenêtre, et il faudrait défiler pour trouver `EdDSA` ou `none`.
