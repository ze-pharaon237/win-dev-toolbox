# evol-0013 : un champ de texte ligne par ligne

**Date :** 2026-12-31
**Concerne :** les champs de texte du JWT et d'Ansible Vault. Précise RG-125, RG-143 et RG-506.
**Statut :** fait (0.36.0), validé le 2026-12-31 et essayé sous Windows.

## Pourquoi

Modifier un texte de 1 Mo dans le JWT est lent et demande beaucoup de RAM : environ 0,15 s par frappe, et de 260 à 380 Mo ([ADR 0019](../adr/0019-retours-essai-jwt.md)). Le champ d'egui remet **tout** le texte en page à chaque frappe. Le bloc-notes, lui, ne refait que les lignes changées : une note de 5 Mo reste fluide. Je veux la même chose partout. Avec un texte de 249 Ko, la RAM reste au-dessus de 100 Mo même après l'avoir supprimé : le bouton « Mémoire » (evol-0011) ne peut rien y faire, car ce n'est pas l'historique qui pèse.

## Ce qui change

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-630** | Un champ du JWT ou d'Ansible Vault ne met en page que les lignes affichées, et ne refait que celles qui changent |
| **RG-631** | Une ligne très longue, comme un token de 1 Mo ou un JSON sur une seule ligne, est découpée : seuls les morceaux affichés sont mis en page |
| **RG-632** | Tout ce que fait le champ actuel marche encore : sélection à la souris et au clavier, clic droit, `Ctrl` + `Z` (RG-629), numéros de ligne, couleurs, bulles des dates, texte masqué, champ sur une seule ligne |
| **RG-633** | Ce champ est un composant commun. Le bloc-notes garde le sien, qui gère en plus la mise en forme. Ce que les deux partagent va dans `ui/components/` : un outil n'utilise jamais le code d'un autre (RG-20) |
| **RG-125** | Le cadenas automatique au-delà de 250 Ko est gardé. L'avertissement donne la taille du texte et la raison : chaque modification peut demander un long calcul. Il ne parle plus de RAM |
| **RG-506** | Les couleurs du JSON et du YAML sont affichées jusqu'à 1 Mo, en lecture seule comme en modification |

## Critères d'acceptation

- [x] Avec un JSON de 5 Mo modifiable, une frappe ne se remarque pas, au début comme à la fin du texte (RG-630) : 2 à 6 ms.
- [x] La même chose avec un texte de 1 Mo sur une seule ligne (RG-631) : 3 ms au plus.
- [x] Mémoire mesurée sous Linux avec 0,75 Mo modifiable : 5,6 Mo, contre 224 avant.
- [x] Avec 0,75 Mo modifiable et ses couleurs, une frappe prend 3 à 4 ms (RG-506).
- [x] À la main : la RAM dans le Gestionnaire des tâches, avec des JSON de 1 Mo et de 5 Mo. Le détail est dans l'[evol-0011](evol-0011-memoire-liberable.md).
- [x] Les tests du champ, du JWT et d'Ansible Vault vérifient toujours la même chose (RG-632). Ceux qui cherchaient un seul bloc de texte à l'écran cherchent maintenant ses rangées.
- [x] À la main : sélection, menu du clic droit, accents, emojis, `AltGr` et touches mortes.

## Conséquences

- Fait en une seule livraison. L'architecture est dans l'[ADR 0055](../adr/0055-champ-de-texte-ligne-par-ligne.md).
- Le calcul après une frappe (lire le JSON, signer) garde sa durée : il se fait déjà dans un autre thread.
