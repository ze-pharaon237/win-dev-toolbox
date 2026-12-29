# 0032 : précisions de la livraison 1 de Trivy

**Date :** 2026-12-29
**Complète :** la fiche [04-trivy](../cadrage/04-trivy.md) (RG-260, RG-283, RG-290).

## Pourquoi

Trivy écarte par défaut les bibliothèques de test d'un `gradle.lockfile` : 4 vulnérabilités au lieu de 12 sur un fichier d'essai. La fiche n'a qu'un réglage, pour `package-lock.json`. Elle ne dit pas non plus d'où vient le proxy, ni quoi faire des réglages personnels que Trivy sait lire.

## Décision

| N° | Règle ajoutée |
|---|---|
| **RG-298** | Un réglage de plus : « Dépendances de test » d'un `gradle.lockfile`, incluses ou ignorées. Incluses par défaut. Il est séparé de celui d'un `package-lock.json` |
| **RG-299** | Le proxy repris est celui des variables `HTTP_PROXY`, `HTTPS_PROXY` et `NO_PROXY`, pas celui des paramètres de Windows |
| **RG-300** | Trivy ne voit ni le dépôt Maven local (`~/.m2`) ni les réglages de Docker (`~/.docker`). Son dossier personnel est un dossier vide de l'appli |

## Conséquences

- Un même fichier donne le même résultat sur tous les PC, comme le veut RG-260.
- **Limite :** les bibliothèques internes d'un `pom.xml`, absentes des dépôts publics, donnent un résultat « Incomplet » (RG-283).
- **Limite :** derrière un proxy réglé seulement dans Windows, les bases ne se téléchargent pas. Il faut définir ces variables.
