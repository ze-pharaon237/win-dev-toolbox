# 0010 : pas d'outil d'exemple, et ce qui en dépendait arrive avec les vrais outils

**Date :** 2026-12-27
**Remplace :** dans la fiche [01-fondations](../cadrage/01-fondations.md), F-02, la description de l'outil d'exemple et le contenu des livraisons 4 et 5. Dans l'[ADR 0004](0004-contenu-livraison-2.md), le point sur l'outil d'exemple.
**Complète :** RG-31, RG-32 et RG-34, et l'[ADR 0007](0007-reglages-par-outil.md).

## Pourquoi

Un outil jetable ne servira pas : les outils seront ajoutés au fur et à mesure. Sans lui, rien ne lance de traitement et rien n'est à garder. Coder ces éléments maintenant donnerait du code inutilisé, impossible à essayer à la main.

## Décision

- F-02 est supprimée. Le numéro n'est pas réutilisé.
- Les éléments ci-dessous sont codés avec le premier outil qui en a besoin, et rattachés à une livraison de cet outil dans sa fiche. Leurs règles restent valables.

| Élément | Fonctionnalités | Règles | Prévu avant en livraison |
|---|---|---|---|
| Traitement en arrière-plan, états, annulation | F-03 | RG-08 à RG-11 | 4 |
| Erreurs affichées dans un outil | F-04 | RG-16 | 4 |
| Notifications | F-12 | RG-31 à RG-35 | 4 |
| Confirmation de fermeture | | RG-06, RG-53 | 4 |
| Traitements notés au journal | F-14 | RG-43 | 4 |
| Contenu gardé | F-13 | RG-03 (fermeture), RG-28, RG-30 | 5 |

- La livraison 4 est donc sans contenu, et la suite des fondations est la livraison 5, réduite aux tests de confidentialité et aux mesures. Les livraisons 6 et 7 ne changent pas.

## Notifications : ce qui est décidé

| N° | Précision |
|---|---|
| **RG-31** | La notification apparaît aussi quand l'outil concerné est affiché, si la fenêtre est réduite ou derrière une autre. L'icône clignote en plus (RG-34) |
| **RG-32** | Une notification devient lue quand j'ouvre l'outil concerné. Ouvrir le panneau de la cloche ne change pas le nombre |

| N° | Règle ajoutée |
|---|---|
| **RG-67** | Les notifications s'activent et se désactivent outil par outil, dans son bloc de la page Réglages. Elles sont activées par défaut. Désactivées, il n'y a ni message ni ajout dans la cloche. Le repère sur l'onglet (RG-33) et le clignotement (RG-34) restent |

**À trancher dans la fiche du premier outil concerné :** quand devient lue la notification d'un outil déjà affiché, au retour sur la fenêtre.

## Conséquences

- Jusqu'au premier outil, la liste des outils reste vide et l'accueil affiche « Aucun outil disponible ». La navigation vers un outil n'est vérifiée que par les tests, avec de faux outils.
- RG-07 s'applique déjà : rien de long sur le fil de l'interface, par exemple le nettoyage du journal.
- Le collage de 1 Mo est mesuré avec le premier outil qui a un champ de texte, donc avant Ansible Vault.
- Dans la fiche, les critères de ces éléments restent à cocher : ils le seront avec l'outil concerné.
