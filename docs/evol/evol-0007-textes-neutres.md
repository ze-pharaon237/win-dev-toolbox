# evol-0007 : des textes neutres et professionnels

**Date :** 2026-12-30
**Concerne :** tous les textes affichés, en français et en anglais. Aucune règle n'est remplacée : les textes cités dans les fiches et les ADR changent de forme, pas de sens.
**Statut :** fait (0.32.0), validé le 2026-12-31 et essayé sous Windows. Relecture de tous les textes : [fix-0015](../fix/fix-0015-relecture-des-textes.md).

## Pourquoi

Une soixantaine de textes tutoient, et certains sont trop familiers pour un outil de travail.

## Ce qui change

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-534** | Un texte affiché en français est neutre : l'infinitif pour une action, sinon une phrase sans destinataire. Si ce n'est pas possible, il vouvoie. Il ne tutoie jamais |
| **RG-535** | Un message d'erreur dit ce qui s'est passé, puis quoi faire. Pas de ton familier, de plaisanterie ni de reproche |
| **RG-536** | La même action a le même nom partout dans l'appli, dans chaque langue |

| Aujourd'hui | Demain |
|---|---|
| « Colle un vault à gauche, ou un texte à chiffrer à droite. » | « Coller un vault à gauche, ou un texte à chiffrer à droite. » |
| « Calcul annulé. Tes textes sont toujours là. » | « Calcul annulé. Les textes saisis sont conservés. » |
| « Enregistré quand tu le demandes » | « Enregistré à la demande » |

## Critères d'acceptation

- [x] Un test refuse le tutoiement dans les fichiers de textes français (RG-534).
- [x] Les textes de l'installeur et de la mise à jour sont relus aussi.
- [x] À la main : relecture de tous les textes modifiés, avant et après, dans les deux langues (RG-535, RG-536).
- [x] À la main : aucun texte plus long n'est coupé, à la taille minimale.

## Conséquences

- Les textes ajoutés par les évolutions précédentes suivent déjà RG-534.
- Les fiches et les ADR ne sont pas corrigés : ils sont figés, et le document le plus récent l'emporte.
