# 0046 : l'enregistrement automatique du bloc-notes au choix

**Date :** 2026-12-30
**Change :** la fiche [05-bloc-notes](../cadrage/05-bloc-notes.md) (RG-356) et l'[ADR 0044](0044-ouvrir-un-fichier-externe.md) (RG-445).
**Statut :** prévu, dans une livraison à part, après la livraison 4. Rien n'est codé.

## Pourquoi

Tout s'enregistre pendant la frappe. C'est ce qu'on veut pour des notes, mais pas toujours : pour un fichier modifié sur place, on peut préférer décider soi-même du moment où il change.

## Décision

| N° | Règle ajoutée |
|---|---|
| **RG-450** | Un réglage du bloc-notes active ou désactive l'enregistrement automatique. Activé au départ : rien ne change alors par rapport à RG-356 |
| **RG-451** | Désactivé, un bouton « Enregistrer » apparaît. Il enregistre la note affichée |
| **RG-452** | La barre du bas montre la date et l'heure du dernier enregistrement de la note |

## À décider avant de coder

- **Raccourci :** `Ctrl` + `S`, comme partout ailleurs ?
- **Portée :** le réglage vaut-il pour les notes et les fichiers modifiés sur place, ou un réglage pour chacun ?
- **Fermer l'appli ou un onglet avec des changements non enregistrés :** demander, enregistrer quand même, ou les perdre ?
- **Mémoire :** au-delà de 20 Mo de notes ouvertes, RG-353 enregistre la plus ancienne avant de la libérer. Sans enregistrement automatique, faut-il la garder en mémoire ?
- **Coupure ou plantage :** tout ce qui n'est pas enregistré est perdu. Faut-il une copie de secours ?
- **RG-452 :** aussi quand l'enregistrement automatique est activé ?
