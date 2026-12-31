# fix-0016 : la taille d'un JSON collé

**Date :** 2026-12-31
**Concerne :** le JWT, blocs « En-tête » et « Contenu » (RG-125).
**Statut :** fait (0.36.0), essayé sous Windows.

- **Problème :** un JSON de 1 008 Ko collé dans « Contenu » était annoncé à 1,4 Mo.
- **Cause :** un JSON collé est mis en forme (RG-113), et l'avertissement ne donnait que la taille du résultat, retours à la ligne et retraits compris.
- **Correction :** l'avertissement donne les deux : « Ce texte fait 1008 Ko, et 1,4 Mo une fois mis en forme. » La première est la taille du JSON sans mise en forme, celle qu'il a dans le token. Un texte qui n'est pas du JSON n'a qu'une taille. La limite de RG-100 n'était pas concernée : elle porte sur le texte collé, avant sa mise en forme.
- **Vérifié par :** `a_large_text_gives_its_size_before_formatting` et `formatting_keeps_every_value_as_written`. Puis mon essai.
