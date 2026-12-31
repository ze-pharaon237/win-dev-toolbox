# evol-0006 : chiffrer une note

**Date :** 2026-12-30, détaillée le 2026-12-31
**Concerne :** le bloc-notes. Ajoute **F-85**, que la fiche plaçait hors périmètre. Précise RG-352, RG-355, RG-361, RG-365, RG-366 et RG-458. Le format du fichier et l'appel à Windows sont dans l'[ADR 0053](../adr/0053-format-des-notes-chiffrees.md).
**Statut :** validé le 2026-12-31. Fait (0.31.0), essayé sous Windows. L'essai avec un autre compte Windows est abandonné, et l'évolution est gardée.

## Pourquoi

Une note est écrite en clair sur le disque. Je veux pouvoir y ranger un mot de passe : la note s'utilise normalement dans l'appli, mais son fichier est illisible ailleurs. Et sans risque de perdre mes notes à cause d'un mot de passe oublié.

## Les deux modes

| | **Chiffrée** | **Chiffrée, avec le PIN** |
|---|---|---|
| **Fichier lu hors de l'appli** | Illisible | Illisible |
| **Ouvrir la note dans l'appli** | Sans question | Windows demande le PIN, l'empreinte ou le visage |
| **Protège d'une copie du dossier, ou d'un autre compte** | Oui | Oui |
| **Protège de quelqu'un devant ma session ouverte** | Non | Oui, dans l'appli |
| **Protège d'un programme lancé avec mon compte** | Non | Non |
| **Version de Windows** | Celles de l'appli | Windows 11 seulement |

## Ce qui rend le fichier illisible

Dans les deux modes, le chiffrement est celui de Windows, lié à mon compte (DPAPI). Il sert déjà au mot de passe d'Ansible Vault (RG-237). L'appli n'écrit aucun chiffrement elle-même.

```text
mot de passe Windows ──protège──▶ clé maîtresse ──donne──▶ clé de la note ──chiffre──▶ fichier .ngbmd
   (jamais vu par l'appli)     (au hasard, gardée par Windows)   (une par enregistrement)
```

- **La clé n'est pas dans le dossier de l'appli.** Windows garde la clé maîtresse dans mon profil, elle-même chiffrée à partir de mon mot de passe. Copier le dossier de l'appli ne donne donc que des octets illisibles.
- **L'algorithme** est AES, avec une clé de 256 bits, d'après des analyses publiques de Windows. Microsoft ne le fixe pas dans sa documentation.
- **Un fichier modifié est refusé** : une empreinte protégée par la clé est contrôlée au déchiffrement.
- **Le PIN n'est pas la clé.** C'est une vérification demandée à Windows avant d'afficher la note. L'appli ne reçoit qu'un nombre : acceptée, annulée, aucun PIN, etc. Le fichier est aussi bien chiffré dans les deux modes.
- **Rien n'est chiffré en mémoire.** La note est déchiffrée à la lecture, et chiffrée à chaque écriture. Entre les deux, son texte est en clair en mémoire.

La garantie s'arrête là où commence ma session : un programme lancé avec mon compte peut demander à Windows de déchiffrer, comme l'appli.

## Ce qui change

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-522** | Le clic droit sur une note, dans la liste ou sur son onglet, propose « Chiffrer ». Une fenêtre donne alors le choix entre les deux modes (RG-539). Sur une note chiffrée : « Chiffrer avec le PIN de Windows » ou « Ne plus demander le PIN », et « Retirer le chiffrement ». Une icône montre le mode dans la liste et sur l'onglet |
| **RG-523** | Tout le contenu de la note est chiffré. Son nom reste lisible |
| **RG-524** | Le contenu n'est écrit en clair nulle part : ni copie de secours, ni corbeille, ni fichier temporaire, ni journal. Chiffrer une note remplace aussi ses copies en clair. Une note dupliquée garde le mode de l'originale. Avec l'enregistrement manuel, le fichier et sa copie de secours sont chiffrés chacun de leur côté : les changements non enregistrés le restent |
| **RG-525** | Si Windows refuse de chiffrer, rien n'est écrit et un message le dit. La note n'est jamais enregistrée en clair à la place |
| **RG-526** | Une note avec PIN s'ouvre verrouillée, y compris au lancement de l'appli : seuls son nom et « Déverrouiller » s'affichent. Elle reste ouverte jusqu'à la fermeture de son onglet ou de l'appli, jusqu'à « Verrouiller » au clic droit, ou jusqu'au délai de RG-567. Libérée de la mémoire puis relue (RG-353), elle ne redemande pas le PIN |
| **RG-567** | Un réglage fixe le délai maximal, en heures ou en jours, le même pour toutes les notes : de 1 heure à 30 jours, 1 jour par défaut. Il part du dernier PIN accepté pour cette note. Quand il est passé, la note est enregistrée, chiffrée, puis verrouillée, même si l'appli est restée ouverte. Le PIN est demandé à la lecture suivante, jamais pour enregistrer : une demande annulée ne fait donc rien perdre. Avec l'enregistrement manuel, les changements non enregistrés vont dans la copie de secours |
| **RG-527** | Le PIN est demandé aussi pour exporter ou dupliquer une note verrouillée. Pour ne plus demander le PIN ou retirer le chiffrement, il est **toujours** demandé, même si la note est déverrouillée. Il n'est pas demandé pour la renommer, car son nom est lisible, ni pour la supprimer. Une vérification refusée ou annulée ne change rien |
| **RG-528** | Le mode est aussi écrit dans la partie chiffrée, et c'est lui qui compte : modifier le fichier à la main ne retire pas le PIN |
| **RG-529** | Sans PIN dans Windows, « Chiffrer avec le PIN » demande d'en créer un, et dit où : Paramètres, Comptes, Options de connexion. La note n'est pas chiffrée en attendant. Avant Windows 11, ce choix est grisé, avec la raison. Une note qui demande déjà le PIN reste verrouillée, avec le même message |
| **RG-539** | Avant de chiffrer, une fenêtre présente les risques, décrit en quelques mots la différence entre les deux modes, et propose trois boutons : « Chiffrer le fichier », « Chiffrer avec le PIN de Windows » et « Annuler ». Pour ajouter le PIN à une note déjà chiffrée, elle ne propose que les deux derniers. Elle dit que la note sera **définitivement perdue** si je change de PC, réinstalle Windows ou perds mon compte, qu'il n'existe aucune récupération, et qu'il faut retirer le chiffrement avant. Elle dit aussi que le nom de la note reste lisible, et que le PIN protège l'affichage dans l'appli, pas davantage le fichier. Elle ne parle pas des programmes malveillants : cette limite n'est que dans cette fiche. « Annuler » est le choix par défaut |
| **RG-530** | « Chercher partout » lit les notes chiffrées. D'une note verrouillée, il ne lit que le nom |
| **RG-531** | Le texte copié depuis une note chiffrée n'entre pas dans l'historique de Windows, comme RG-198 |
| **RG-532** | L'export d'une note chiffrée est en clair, et la fenêtre d'export le dit |
| **RG-533** | Une note que Windows ne peut plus déchiffrer reste dans la liste, avec la raison. Son fichier n'est ni modifié ni supprimé |

Un fichier `.md` ou `.txt` modifié sur place ne se chiffre pas : d'autres programmes doivent le lire.

## Aucune récupération

Un PIN oublié se change dans Windows, sans rien perdre : il n'est pas la clé. Mais la note dépend de mon compte Windows. Elle devient **définitivement illisible** :

- sur un autre PC, ou après une réinstallation de Windows ;
- si je perds mon compte ;
- en général, si un administrateur réinitialise le mot de passe de mon compte. Le changer moi-même ne pose pas de problème.

L'appli ne propose aucune méthode de récupération : c'est la responsabilité de l'utilisateur, prévenu avant chaque chiffrement (RG-539). Avant de changer de PC ou de compte, il retire le chiffrement (RG-522).

## Critères d'acceptation

- [x] Un texte repère, dans chaque mode, est absent de tous les fichiers de l'appli : note, copie de secours, corbeille, temporaire, index et journal (RG-523, RG-524).
- [x] Chiffrer, modifier, fermer, rouvrir, dupliquer, supprimer, restaurer, changer de mode, retirer (RG-522, RG-524).
- [x] Refus de Windows au chiffrement, puis au déchiffrement (RG-525, RG-533).
- [x] Délai passé, appli ouverte ou fermée, avec des changements en cours : note enregistrée puis verrouillée, rien de perdu (RG-567).
- [x] Vérification acceptée, refusée, annulée et indisponible, avec un faux Windows (RG-526, RG-527, RG-529).
- [x] La fenêtre des risques s'affiche dans les deux modes et les deux langues. « Annuler » et `Échap` ne chiffrent rien (RG-539).
- [x] Sans PIN configuré : le message dit où en créer un, et la note reste en clair (RG-529).
- [x] Mode changé à la main dans le fichier : le PIN est toujours demandé (RG-528).
- [x] Recherche avec une note verrouillée, puis déverrouillée (RG-530).
- [x] Notes de 1 et de 50 Mo : durée du chiffrement et RAM mesurées.
- [x] À la main, sous Windows : PIN demandé devant la fenêtre de l'appli, et texte copié absent de `Win` + `V` (RG-526, RG-531).
- Abandonné le 2026-12-31, jamais essayé : ~~à la main, dossier copié sur un autre compte, note illisible (RG-533)~~.

## Livraisons

| Livraison | Contenu | Statut |
|---|---|---|
| **0** | Essai jetable : afficher la demande de PIN depuis une appli Rust, sous Windows 11, et mesurer le chiffrement de 50 Mo. Choix du format, avec l'ADR | Fait |
| **1** | Mode « Chiffrée » (RG-522 à RG-525, RG-530 à RG-533, RG-539) | Fait |
| **2** | Mode « avec le PIN » (RG-526 à RG-529, RG-567, et la partie de RG-522, RG-530 et RG-539 sur le PIN) | Fait |

## Résultat de la livraison 0

Essai du 2026-12-31, sous Windows 11 :

| Essai | Résultat |
|---|---|
| Demande de PIN, acceptée puis annulée | Windows répond 0 (`Verified`), puis 6 (`Canceled`) |
| Note de 1 Mo | Chiffrée en 50 ms, déchiffrée en 44 ms, contenu identique, 78 Mo de RAM au plus haut |
| Note de 50 Mo | Chiffrée en 2,3 s, déchiffrée en 2,3 s, contenu identique, 324 Mo de RAM au plus haut |

## Précisions de la livraison 2

- Les délais proposés sont 1, 4 et 8 heures, puis 1, 2, 7 et 30 jours.
- « Chiffrer avec le PIN » demande le PIN une première fois. Une note ne peut donc pas se verrouiller sur un PIN qui n'existe pas (RG-529).
- Exporter ou dupliquer une note verrouillée demande le PIN pour cette seule action : la note reste verrouillée. Sa copie s'ouvre déverrouillée.
- Après le premier essai : une seule ligne « Chiffrer » au clic droit au lieu de deux, et le PIN toujours demandé pour le retirer (RG-522, RG-527, RG-539).
- Passer du PIN au mode sans question n'affiche pas la fenêtre des risques : ils sont les mêmes, et déjà acceptés.
- Une note qui n'a pas pu être enregistrée, ou dont le fichier a changé ailleurs, reste ouverte malgré « Verrouiller » ou le délai : son texte serait perdu. La barre du bas dit pourquoi, et elle se verrouille dès qu'elle est enregistrée si le délai est passé.

## Conséquences

- La demande de PIN passe par `UserConsentVerifier`, prévu par Microsoft pour les applis de bureau. Sa documentation annonce Windows 11 au minimum : Windows 10 est écarté.
- **Limite :** une note de 50 Mo met plus de deux secondes à s'enregistrer. L'interface n'attend pas, sauf à la fermeture de l'appli.
- **Limite :** pendant qu'une note est ouverte, son texte est en mémoire, sans protection.
- **Limite :** sur un SSD, l'ancienne version en clair d'une note peut rester un temps dans des zones que l'appli ne contrôle pas.
- **Écarté :** une clé créée par Windows Hello et protégée par le PIN. Plus solide, mais une réinitialisation ordinaire du PIN supprime cette clé, et les notes avec.
- **Écarté :** un mot de passe propre à l'appli, car il peut s'oublier.
- **Écarté :** un code ou un mot de passe de secours. Il compliquerait le format, et serait un secret de plus à ne pas perdre.
