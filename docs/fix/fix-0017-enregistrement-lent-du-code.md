# fix-0017 : l'enregistrement lent d'un grand bloc de code

**Date :** 2027-01-01
**Concerne :** le bloc-notes, l'enregistrement d'une note (RG-356, RG-419).
**Statut :** fait (0.36.0), essayé sous Windows.

- **Problème :** après avoir fermé une note avec un JSON de 5 Mo dans un bloc de code, un cœur du processeur restait occupé plusieurs secondes, et la RAM ne redescendait qu'ensuite. La même chose arrivait à chaque enregistrement de cette note.
- **Cause :** pour écrire chaque ligne de code, l'appli cherchait la fin du bloc en relisant toutes les lignes suivantes. Un bloc deux fois plus long demandait donc quatre fois plus de temps : 12 s pour 150 000 lignes. La note fermée reste en mémoire jusqu'à la fin de l'enregistrement, ce qui est voulu (RG-419).
- **Correction :** la fin du bloc est cherchée une seule fois. Le fichier écrit est identique.
- **Vérifié par :** `a_huge_code_block_is_written_quickly`, et les tests existants de l'écriture et de la relecture. Si l'enregistrement échoue, `an_unsaved_note_never_closes` vérifie déjà que la note revient à l'écran. Puis mon essai.
