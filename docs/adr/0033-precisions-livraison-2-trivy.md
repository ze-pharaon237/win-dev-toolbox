# 0033 : précisions de la livraison 2 de Trivy

**Date :** 2026-12-29
**Remplace :** dans la fiche [04-trivy](../cadrage/04-trivy.md), le réglage « Tout effacer » de RG-277.
**Complète :** la même fiche (RG-240, RG-242, RG-248, RG-249, RG-254, RG-263, RG-267, RG-270).

## Pourquoi

RG-277 cite un réglage qui n'existe plus depuis l'[ADR 0015](0015-question-a-la-fermeture.md), et le tableau des réglages de Trivy n'en prévoit aucun. La fiche ne dit pas non plus si un fichier choisi seul est scanné tout de suite, ni ce qu'ouvre un clic sur une ligne avant la livraison 3.

## Décision

| N° | Règle ajoutée |
|---|---|
| **RG-301** | La liste, les copies et les résultats sont toujours gardés à la fermeture, sans question ni réglage. Pour tout effacer, il y a « Tout supprimer » dans l'outil. Les bases ne sont pas concernées |
| **RG-302** | Un fichier choisi ou déposé seul passe par le même écran qu'un dossier : il est coché, avec son projet et son tag. Rien n'est scanné avant « Scanner 1 fichier » |
| **RG-303** | Jusqu'à la livraison 3, un clic sur une ligne ouvre la liste simple des vulnérabilités de la livraison 1, à la place de la liste des projets. `Échap` la ferme |
| **RG-304** | Dans une série, un téléchargement de base raté n'est pas retenté pour chaque fichier : les suivants utilisent l'ancienne base, ou échouent tout de suite s'il n'y en a pas |
| **RG-305** | Les dossiers `session/` et `.cache/` de l'appli ne sont jamais parcourus, et un fichier qui s'y trouve est refusé. Sinon, ses propres copies seraient prises pour des projets, avec un nom comme `files.2` |
| **RG-306** | La date d'un scan suit la règle des anciens tokens du JWT (RG-130) : « il y a 5 min » si elle a moins d'un jour, sinon la date et l'heure au format ISO, `2026-12-28 12:48` |
| **RG-307** | Si la copie gardée est absente ou illisible, « Rescanner » le dit et propose « Mettre à jour », qui la refait depuis l'original. Le message d'un original introuvable (RG-267) ne sert plus dans ce cas. L'ancien résultat reste (RG-288) |

## Conséquences

- Trivy est le seul outil sans réglage « À la fermeture ». Ses copies peuvent être lourdes : l'espace occupé reste toujours visible (RG-286).
- La livraison 3 remplacera le contenu ouvert par un clic, pas la façon de l'ouvrir.
