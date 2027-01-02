# 0056 : contrôler le mot de passe Windows

**Date :** 2027-01-02
**Complète :** l'[ADR 0053](0053-format-des-notes-chiffrees.md) et l'[evol-0027](../evol/evol-0027-authentification-windows.md) (F-100).
**Statut :** accepté, après l'essai de la livraison 0 sous Windows : aucune trace du mot de passe dans la mémoire de l'appli.

## Pourquoi

Une note verrouillée ne s'ouvre qu'avec Windows Hello. Un administrateur peut désactiver le PIN, mais le compte garde son mot de passe.

## Décision

- **Demander :** `CredUIPromptForWindowsCredentialsW`, avec le seul compte de la session. C'est la fenêtre de Windows, pas un champ de l'appli. `CREDUIWIN_GENERIC`, qui rendrait le mot de passe en clair, n'est jamais utilisé.
- **Contrôler :** le bloc rendu va tel quel à `LsaLogonUser`. L'appli compare ensuite l'identifiant du compte contrôlé à celui de son propre processus (RG-761).
- **Effacer :** un type Rust possède ce bloc. Il l'efface avec `zeroize` puis le rend à Windows dès qu'il est libéré, donc aussi après un refus ou une erreur (RG-762).
- **Trois essais au plus**, et l'arrêt immédiat si le compte est bloqué (RG-763).
- **Le fichier :** un nouveau mode, `encrypted: windows-password`. `windows-pin` reste Windows Hello. La version du format ne change pas : une appli plus ancienne refuse un mode qu'elle ne connaît pas, sans modifier la note.
- **Le mode de la partie chiffrée compte** dès qu'il demande une authentification, même si l'en-tête en nomme une autre (RG-528).

## Conséquences

- Aucune bibliothèque de plus dans l'exe : `windows-sys` et `zeroize` y étaient déjà.
- L'appli reçoit un instant un bloc qui contient le mot de passe. Avec Windows Hello, elle ne reçoit qu'une réponse : c'est donc la méthode proposée en premier.
- L'exe utilise `credui.dll` et `secur32.dll`, fournies avec tous les Windows : elles sont ajoutées aux DLL permises (RG-21).
- **Constaté à l'essai :** sur un PC qui a un PIN, la fenêtre du mot de passe propose d'abord le PIN. C'est Windows qui choisit, et RG-760 l'accepte. Sans PIN, elle demande le mot de passe.
- **Limite :** l'appli ne maîtrise pas les copies que Windows garde dans ses propres programmes.
- **Écarté :** `LogonUserW`, qui demande le mot de passe en clair.
