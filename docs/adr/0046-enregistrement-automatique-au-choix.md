# 0046 : l'enregistrement automatique du bloc-notes au choix

**Date :** 2026-12-30
**Change :** la fiche [05-bloc-notes](../cadrage/05-bloc-notes.md) (RG-353, RG-354, RG-356, RG-370, RG-397) et l'[ADR 0044](0044-ouvrir-un-fichier-externe.md) (RG-445).
**Statut :** fait, dans une livraison à part, après la livraison 4 (0.22.0).

## Pourquoi

Tout s'enregistre pendant la frappe. C'est ce qu'on veut pour des notes, mais pas toujours : pour un fichier modifié sur place, on peut préférer décider soi-même du moment où il change.

## Décision

| N° | Règle ajoutée |
|---|---|
| **RG-450** | Deux réglages activent ou désactivent l'enregistrement automatique : un pour les notes, un pour les fichiers modifiés sur place. Activés au départ : rien ne change alors par rapport à RG-356 |
| **RG-451** | Désactivé, un bouton « Enregistrer » apparaît. Il enregistre la note affichée |
| **RG-452** | La barre du bas montre toujours la date et l'heure du dernier enregistrement de la note, même s'il est automatique |
| **RG-456** | `Ctrl` + `S` enregistre tout de suite la note affichée, quelle que soit la touche choisie pour les raccourcis (RG-397), même « Désactivés ». Quand cette touche est `Ctrl`, « Exporter » passe de `Ctrl` + `S` à `Ctrl` + `Maj` + `S`. `Alt` + `S` ne change pas |
| **RG-457** | Fermer un onglet ou l'appli avec des changements non enregistrés pose la question : « Enregistrer », « Ne pas enregistrer » ou « Annuler ». Pour l'appli, une seule question nomme toutes les notes concernées. Installer une mise à jour la pose aussi (RG-53) |
| **RG-458** | Seulement sans enregistrement automatique : tant qu'une note ou un fichier n'est pas enregistré, une copie de secours est écrite dans le dossier de l'appli, dans les délais de RG-356. La note ou le fichier d'origine n'est pas touché. Après une coupure ou un plantage, la note revient avec ses changements, toujours « Non enregistré ». La copie est effacée dès que j'enregistre ou que je choisis « Ne pas enregistrer » |
| **RG-459** | La limite de RG-353 se choisit : 10, 20 (au départ), 50, 100 Mo ou illimitée. Illimitée, aucune note n'est libérée et la bande de RG-460 ne s'affiche jamais |
| **RG-460** | Quand la taille totale des onglets ouverts dépasse cette limite, une bande au-dessus de la note le dit et conseille d'en fermer. Elle se ferme, et revient au prochain dépassement. Rien ne s'affiche avec un seul onglet |
| **RG-461** | Au-delà de la limite, une note non enregistrée reste en mémoire. Un réglage, activé au départ, permet de changer cela : la note quitte alors la mémoire et reste dans sa copie de secours, relue quand j'y reviens, toujours « Non enregistré » |

## Précisions, sans enregistrement automatique

- **Renommer** une note change son nom tout de suite dans son fichier. Son texte attend toujours.
- **Supprimer** une note ne pose pas la question : la corbeille garde la version affichée, changements compris.
- **Dupliquer ou importer** crée une note qui attend d'être enregistrée, comme une nouvelle note.
- **« Ne pas enregistrer »** une note qui n'a jamais été enregistrée la retire de la liste. Une note vide se ferme sans question.
- **À la fermeture de l'appli**, cette question vient d'abord. Celle des autres outils (RG-102) suit s'il y en a une, et « Annuler » arrête tout.
- **Un fichier changé ailleurs** depuis la copie de secours n'est pas écrasé, même après avoir rouvert l'appli (RG-358).

## Conséquences

- RG-354 disait qu'aucune question n'est posée à la fermeture. C'est encore vrai avec l'enregistrement automatique.
- La copie de secours d'un fichier modifié sur place met son texte dans le dossier de l'appli, le temps de l'enregistrer. Le journal n'en dit rien (RG-43).
- **Limite :** si le dossier de l'appli n'est pas modifiable, il n'y a pas de copie de secours.
- **Limite :** une coupure peut faire perdre les dernières secondes de frappe, comme avec RG-356.
