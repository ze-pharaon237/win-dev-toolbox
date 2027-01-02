# evol-0027 : choisir l'authentification Windows d'une note

**Date :** 2027-01-02
**Concerne :** les notes chiffrées du bloc-notes ([evol-0006](evol-0006-notes-chiffrees.md)). Ajoute F-100. Remplace RG-529, et précise RG-522, RG-526, RG-527 et RG-539.
**Statut :** validé le 2027-01-02, fait (0.44.0) et essayé le même jour. Aucune trace du mot de passe en mémoire, sur un PC où le PIN ne peut pas être configuré. Pas essayés : sans réseau, avec un autre compte, et la recherche dans le journal et les fichiers.

## Pourquoi

Une note verrouillée ne s'ouvre qu'avec Windows Hello : PIN, empreinte ou visage. Sur certains PC, l'administrateur désactive le PIN. Ce mode est alors inutilisable, alors que le compte a toujours un mot de passe.

## Ce qui change

| N° | Règle ajoutée ou remplacée |
|---|---|
| **F-100** | Choisir, pour chaque note, comment Windows vérifie l'identité avant de l'ouvrir |
| **RG-758** | « Chiffrer avec l'authentification Windows » propose les méthodes, à choisir pour cette note : « Windows Hello (PIN, empreinte ou visage) » et « Mot de passe Windows ». Une méthode indisponible est grisée, avec la raison : pas configurée, désactivée par l'administrateur, absente de ce PC, ou version de Windows trop ancienne. La première disponible est déjà choisie |
| **RG-759** | La méthode choisie est demandée une première fois avant de chiffrer. Si elle échoue ou est annulée, la note ne change pas. Elle est ensuite retenue avec la note, et le message de la note verrouillée la nomme |
| **RG-760** | Le mot de passe se tape dans la fenêtre de Windows, jamais dans un champ de l'appli. Cette fenêtre peut proposer d'autres méthodes permises sur le PC, comme une carte à puce : elles sont acceptées aussi |
| **RG-761** | Seul le compte Windows qui a ouvert la session est accepté. Un autre compte est refusé, même avec le bon mot de passe |
| **RG-762** | Ce que rend la fenêtre de Windows est transmis à Windows pour contrôle, puis **effacé de la mémoire aussitôt**, même après un refus ou une erreur. L'appli ne le lit pas, n'en fait aucune copie, ne l'écrit pas et ne le note pas au journal |
| **RG-763** | Un mot de passe refusé rouvre la fenêtre, trois fois au plus par demande. Ensuite, un message le dit et la note reste verrouillée |
| **RG-764** | Remplace RG-529. Si la méthode d'une note n'est plus disponible, par exemple après la désactivation du PIN ou sur un autre PC, l'appli le dit et propose l'autre. Si aucune ne l'est, la note reste verrouillée et le message dit pourquoi |
| **RG-765** | Nouveaux textes, dans le tableau ci-dessous |

Windows ne permet pas de choisir entre PIN, empreinte et visage : c'est sa propre fenêtre qui les propose. Ils forment donc une seule méthode.

| Avant | Après |
|---|---|
| Chiffrer avec le PIN de Windows | **Chiffrer avec l'authentification Windows** |
| Ne plus demander le PIN | **Retirer l'authentification Windows** |
| Redemander le PIN après | **Redemander l'authentification après** |
| Chiffrée avec le PIN | **Chiffrée, avec l'authentification Windows** |

« Retirer » reprend le mot de « Retirer le chiffrement », dans le même menu. Pour changer de méthode, il faut retirer l'authentification, puis la remettre.

## À l'écran

```
 Chiffrer cette note avec l'authentification Windows ?

 Avant d'afficher la note, Windows vérifie l'identité avec :

 (●) Windows Hello (PIN, empreinte ou visage)
 ( ) Mot de passe Windows
     Tapé dans la fenêtre de Windows

                                      [Chiffrer]   [Annuler]
```

Sur un PC où le PIN est désactivé :

```
 ( ) Windows Hello (PIN, empreinte ou visage)      (grisé)
     Désactivé par l'administrateur de ce PC
 (●) Mot de passe Windows
```

## Sécurité

- **Le fichier est aussi bien protégé qu'avant.** Il reste chiffré par le compte Windows (DPAPI). L'authentification ne sert qu'à vérifier l'identité avant l'affichage.
- **Windows Hello est la méthode la plus sûre :** l'appli ne reçoit qu'une réponse, jamais le PIN ni l'empreinte.
- **Avec le mot de passe, l'appli reçoit un instant un bloc de données qui le contient.** C'est le fonctionnement de cette fenêtre de Windows pour toute application de bureau : elle demande, mais ne contrôle pas. L'appli transmet ce bloc à Windows sans le lire, puis l'efface (RG-762).
- **Ce que l'appli ne maîtrise pas :** les copies que Windows garde dans ses propres programmes, avant et après. Elles existent déjà à chaque ouverture de session. L'essai de la livraison 0 cherche un faux mot de passe dans toute la mémoire de l'appli, juste après le contrôle. S'il y reste, la méthode n'est pas ajoutée sans un nouvel accord.
- **Blocage du compte :** un mauvais mot de passe peut compter comme un échec de connexion. Sur un PC d'entreprise, plusieurs échecs peuvent bloquer le compte, d'où la limite de RG-763.

## Comment

- La fenêtre vient de `CredUIPromptForWindowsCredentialsW`, et le contrôle de `LsaLogonUser`. L'appli compare ensuite le compte vérifié à celui de la session. Chrome utilise la même méthode.
- L'option qui rend le mot de passe en clair (`CREDUIWIN_GENERIC`) n'est jamais utilisée.
- Ces appels sont dans `windows-sys`, déjà utilisée : aucune nouvelle dépendance, seulement des parties à activer. Ils demandent du code `unsafe`, à garder dans `system/`.
- La méthode est écrite dans le fichier : `windows-pin` reste Windows Hello, et le mot de passe a un nouveau nom. Les notes déjà écrites s'ouvrent comme avant.
- Un ADR complétera l'[ADR 0053](../adr/0053-format-des-notes-chiffrees.md) après l'essai de la livraison 0, car le format et la sécurité changent.

## Critères d'acceptation

- [x] Chaque méthode, choisie, retenue avec la note et redemandée à l'ouverture suivante (RG-758, RG-759).
- [x] Méthode grisée avec chaque raison, et l'autre déjà choisie (RG-758).
- [ ] Mot de passe bon, mauvais trois fois, annulé, puis bon mais d'un autre compte (RG-761, RG-763).
- [ ] Un faux mot de passe repère est absent du journal, de tous les fichiers et de toute la mémoire de l'appli, après un contrôle accepté, refusé, puis annulé (RG-762).
- [x] Ouvrir, exporter, dupliquer, retirer l'authentification et retirer le chiffrement, avec chaque méthode (RG-527).
- [x] Méthode devenue indisponible : l'autre est proposée, et la note s'ouvre (RG-764).
- [x] Méthode changée à la main dans le fichier : une authentification est toujours demandée (RG-528).
- [x] Une note verrouillée avec la version précédente s'ouvre. Une version plus ancienne de l'appli ne modifie pas une note protégée par mot de passe.
- [x] Textes relus dans les deux langues, sans rien de coupé à 900 × 600 (RG-765).
- [x] À la main : un PC où le PIN est désactivé.

## Livraisons

| Livraison | Contenu | Statut |
|---|---|---|
| **0** | Essai jetable : afficher la fenêtre du mot de passe et contrôler la réponse, sur un PC personnel puis sur un PC où le PIN est désactivé, avec et sans réseau. ADR | Fait, sauf sans réseau |
| **1** | RG-758 à RG-765 | Fait |

## À vérifier pendant la livraison 0

- Reste-t-il une trace du mot de passe dans la mémoire de l'appli, une fois le bloc effacé ?
- Le contrôle marche-t-il avec chaque type de compte : local, Microsoft, et d'entreprise (domaine ou Entra ID) ?
- Marche-t-il sans réseau, par exemple hors du VPN ?
- Que répond Windows pour un compte sans mot de passe ?

Si un type de compte ne marche pas, la fiche est revue avant la livraison 1.

## Conséquences

- L'authentification devient possible avant Windows 11, avec le mot de passe.
- **Écarté :** un mot de passe propre à l'appli. Il peut s'oublier, et l'evol-0006 l'a déjà écarté.
- **Écarté :** un seul réglage pour toutes les notes. Chaque note a sa méthode.
