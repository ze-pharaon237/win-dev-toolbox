# evol-0006 : chiffrer une note

**Date :** 2026-12-30
**Concerne :** le bloc-notes. Ajoute **F-85**, que la fiche plaçait hors périmètre. Précise RG-352, RG-355, RG-361, RG-365, RG-366 et RG-458.
**Statut :** proposé.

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

## Ce qui rend le fichier illisible

Dans les deux modes, le chiffrement est celui de Windows, lié à mon compte (DPAPI). Il sert déjà au mot de passe d'Ansible Vault (RG-237). L'appli n'écrit aucun chiffrement elle-même.

```text
mot de passe Windows ──protège──▶ clé maîtresse ──donne──▶ clé de la note ──chiffre──▶ fichier .note
   (jamais vu par l'appli)     (au hasard, gardée par Windows)   (une par enregistrement)
```

- **La clé n'est pas dans le dossier de l'appli.** Windows garde la clé maîtresse dans mon profil, elle-même chiffrée à partir de mon mot de passe. Copier le dossier de l'appli ne donne donc que des octets illisibles.
- **L'algorithme** est AES, avec une clé de 256 bits, d'après des analyses publiques de Windows. Microsoft ne le fixe pas dans sa documentation.
- **Un fichier modifié est refusé** : une empreinte protégée par la clé est contrôlée au déchiffrement.
- **Le PIN n'est pas la clé.** C'est une vérification demandée à Windows avant d'afficher la note. Le fichier est aussi bien chiffré dans les deux modes.

La garantie s'arrête là où commence ma session : un programme lancé avec mon compte peut demander à Windows de déchiffrer, comme l'appli.

## Ce qui change

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-522** | Le clic droit sur une note, dans la liste ou sur son onglet, propose « Chiffrer » et « Chiffrer avec le PIN de Windows ». Sur une note chiffrée : changer de mode, ou « Retirer le chiffrement ». Une icône montre le mode dans la liste et sur l'onglet |
| **RG-523** | Tout le contenu de la note est chiffré. Son nom reste lisible, et la première demande de chiffrement le dit |
| **RG-524** | Le contenu n'est écrit en clair nulle part : ni copie de secours, ni corbeille, ni fichier temporaire, ni journal. Chiffrer une note remplace aussi ses copies en clair. Une note dupliquée garde le mode de l'originale |
| **RG-525** | Si Windows refuse de chiffrer, rien n'est écrit et un message le dit. La note n'est jamais enregistrée en clair à la place |
| **RG-526** | Une note avec PIN s'ouvre verrouillée, y compris au lancement de l'appli : seuls son nom et « Déverrouiller » s'affichent. Elle reste ouverte jusqu'à la fermeture de son onglet ou de l'appli, ou jusqu'à « Verrouiller » au clic droit |
| **RG-527** | Le PIN est demandé aussi pour exporter, dupliquer, changer de mode ou retirer le chiffrement d'une note verrouillée. Une vérification refusée ou annulée ne change rien |
| **RG-528** | Le mode est aussi écrit dans la partie chiffrée, et c'est lui qui compte : modifier le fichier à la main ne retire pas le PIN |
| **RG-529** | Si aucun PIN n'est configuré dans Windows, « Chiffrer avec le PIN » est grisé et dit pourquoi. Une note qui le demande déjà reste verrouillée, avec la même explication |
| **RG-530** | « Chercher partout » lit les notes chiffrées. D'une note verrouillée, il ne lit que le nom |
| **RG-531** | Le texte copié depuis une note chiffrée n'entre pas dans l'historique de Windows, comme RG-198 |
| **RG-532** | L'export d'une note chiffrée est en clair, et la fenêtre d'export le dit |
| **RG-533** | Une note que Windows ne peut plus déchiffrer reste dans la liste, avec la raison. Son fichier n'est ni modifié ni supprimé |

Un fichier `.md` ou `.txt` modifié sur place ne se chiffre pas : d'autres programmes doivent le lire.

## Récupération

Un PIN oublié se change dans Windows, sans rien perdre : il n'est pas la clé. Le vrai risque est de perdre mon compte Windows. Sans méthode de récupération, une note devient alors **définitivement illisible** :

- sur un autre PC, ou après une réinstallation de Windows ;
- en général, si un administrateur réinitialise le mot de passe de mon compte. Le changer moi-même ne pose pas de problème.

**Une méthode de récupération est donc obligatoire avant de livrer le mode avec PIN.** Elle est à choisir pendant la livraison 0 :

| Piste | Pour | Contre |
|---|---|---|
| **Code de secours**, créé par l'appli et montré une fois | Impossible à deviner. Rien à inventer | À ranger ailleurs. Perdu, il ne sert plus |
| **Mot de passe de secours**, choisi par moi | Facile à retenir. Rien à ranger | S'oublie, et se devine s'il est trop simple |
| **Rappel seul** : retirer le chiffrement avant de changer de PC | Rien à construire | Ne sauve rien si le PC tombe en panne |

Les deux premières pistes demandent un format à deux accès. Chaque note a sa propre clé, tirée au hasard, et cette clé est rangée deux fois dans le fichier : protégée par Windows, puis par le secours. Il faut une bibliothèque reconnue pour chiffrer avec cette clé, au lieu de DPAPI directement. Le format est donc à fixer **avant la livraison 1**, même si le secours arrive plus tard.

Le secours doit ouvrir aussi une note avec PIN : il remplace alors la vérification de Windows.

## Critères d'acceptation

- [ ] Un texte repère, dans chaque mode, est absent de tous les fichiers de l'appli : note, copie de secours, corbeille, temporaire, index et journal (RG-523, RG-524).
- [ ] Chiffrer, modifier, fermer, rouvrir, dupliquer, supprimer, restaurer, changer de mode, retirer (RG-522, RG-524).
- [ ] Refus de Windows au chiffrement, puis au déchiffrement (RG-525, RG-533).
- [ ] Vérification acceptée, refusée, annulée et indisponible, avec un faux Windows (RG-526, RG-527, RG-529).
- [ ] Mode changé à la main dans le fichier : le PIN est toujours demandé (RG-528).
- [ ] Recherche avec une note verrouillée, puis déverrouillée (RG-530).
- [ ] Notes de 1 et de 50 Mo : durée de l'enregistrement et RAM mesurées.
- [ ] À la main, sous Windows : PIN demandé devant la fenêtre de l'appli, et texte copié absent de `Win` + `V` (RG-526, RG-531).
- [ ] À la main : dossier copié sur un autre compte, note illisible (RG-533). **Mon essai décide si l'évolution est gardée.**

## Livraisons

| Livraison | Contenu | Statut |
|---|---|---|
| **0** | Essai jetable : afficher la demande de PIN depuis une appli Rust, sous Windows 10 et 11, et mesurer le chiffrement de 50 Mo. Choix de la récupération et du format, avec l'ADR | Prévu |
| **1** | Mode « Chiffrée » (RG-522 à RG-525, RG-530 à RG-533) | Prévu |
| **2** | Mode « avec le PIN » (RG-526 à RG-529) | Prévu |

La livraison 1 est utile seule : si l'essai du PIN échoue, elle reste. La récupération a ses propres règles, ajoutées ici et validées avant la livraison 1.

## Question ouverte

- **Quelle méthode de récupération ?** À étudier au moment de l'implémentation, pendant la livraison 0.

## Conséquences

- Un ADR fixe le format du fichier et la façon d'appeler Windows, après la livraison 0. La règle de sécurité de `docs/projet.md` sur le contenu en clair sera précisée.
- La demande de PIN passe par `UserConsentVerifier`, prévu par Microsoft pour les applis de bureau. Sa documentation annonce Windows 11 au minimum : Windows 10 est à vérifier. Une dépendance ou un peu de code `unsafe` sera nécessaire, à justifier dans l'ADR.
- **Limite :** pendant qu'une note est ouverte, son texte est en mémoire, sans protection.
- **Limite :** sur un SSD, l'ancienne version en clair d'une note peut rester un temps dans des zones que l'appli ne contrôle pas.
- **Écarté :** une clé créée par Windows Hello et protégée par le PIN. Plus solide, mais une réinitialisation ordinaire du PIN supprime cette clé, et les notes avec.
- **Écarté :** un mot de passe propre à l'appli comme **seul** accès, car il peut s'oublier. Il reste une piste comme secours.
