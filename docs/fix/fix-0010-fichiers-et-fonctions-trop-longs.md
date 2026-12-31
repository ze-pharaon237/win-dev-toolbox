# fix-0010 : des fichiers et des fonctions trop longs

**Date :** 2026-12-31
**Concerne :** le bloc-notes, et une fonction de JWT. Rien ne change à l'écran, ni dans les fichiers des notes.
**Statut :** fait (0.32.1), essayé sous Windows.

- **Problème :** certaines parties sont devenues difficiles à lire et à modifier : un fichier de 816 lignes, deux fonctions de plus de 130 lignes, une structure de 62 champs.
- **Cause :** les évolutions ont ajouté du code au même endroit, sans le découper.
- **Correction :** les trois points ci-dessous. Le code est déplacé et regroupé, son effet ne change pas.
- **Vérifié par :** les tests actuels. Seuls les noms des champs y ont changé, pas ce qu'ils attendent.

Les chemins partent de `crates/app/src/tools/`. Ce sont ceux d'avant le [fix-0011](fix-0011-un-dossier-par-composant.md).

## 1. `notepad/domain/note_format.rs`

Il lit et écrit le fichier d'une note. Il devient un dossier :

| Fichier | Contenu |
|---|---|
| `note_format/mod.rs` | `Note`, `FormatError`, les marques du format (`HEADER`, `DETAILS`, `TASK`…), et ce que le reste de l'outil appelle : `read`, `write`, `read_source`, `write_source`, `read_name` |
| `note_format/reader.rs` | `Reader`, `Fence`, `ReadLine` et les fonctions `read_…` |
| `note_format/writer.rs` | Les fonctions `write_…`, `must_escape`, `close_accordion`, `fence_of` |
| `note_format/tags.rs`, `encrypted.rs` | Inchangés |

Les marques communes restent dans `mod.rs` : un `common.rs` ne semble pas nécessaire, et son nom serait vague. Les tests restent ensemble dans `note_format_test.rs`, car ils écrivent puis relisent.

`line_buttons.rs` (563 lignes) reste tel quel.

## 2. Les fonctions `act`

**`notepad/ui/actions.rs`, 137 lignes.** Elle parcourt les actions deux fois : d'abord celles qui ne touchent pas la note, puis les autres. La deuxième fois, elle doit relister celles déjà traitées. Une action ajoutée et mal rangée serait ignorée sans erreur.

Prévu : ranger les actions par sorte, pour que chacune ne soit traitée qu'à un seul endroit.

| Sorte | Exemples |
|---|---|
| Mise en forme de la note | `Toggle`, `Put`, `ChooseColor`, `ToggleKind` |
| Jours du journal | `OpenToday`, `OpenDay`, `PickDay` |
| Changement de vue | `ShowTasks`, `ShowNote`, `GoToTask` |
| Message venu de la note | `CodeCopied`, `LinkCopied`, `JsonIncorrect` |
| Fichier et outil | `Save`, `KeepMine`, `TakeFile`, `Export`, `Search` |

`act` ne fait plus que choisir la bonne fonction. Le compilateur vérifie qu'aucune action n'est oubliée.

**`jwt/ui/actions.rs`, 134 lignes.** Elle ne parcourt les actions qu'une fois : elle est longue, mais simple. Le gain est plus petit. Prévu : seulement sortir les cas longs (`Token`, `Original`, `Restore`) dans des fonctions à leur nom.

## 3. `NotepadTool`

Dans `notepad/mod.rs`. Les champs qui servent ensemble vont dans une structure, avec leurs fonctions :

| Groupe | Champs | Fichiers qui s'en servent le plus |
|---|---|---|
| Export | `pick`, `export`, `exporting`, `exported`, `has_failed_export` | `ui/export_dialog.rs` |
| Ouverture et dépôt | `pick_opened`, `opening`, `to_open`, `import_problem`, `drop_refusal` | `ui/open_dialog.rs`, `dropped_file.rs` |
| Chiffrement et PIN | `ask_pin`, `pin`, `pin_problem`, `has_pin`, `locking`, `is_encryption_refused`, `copy_private` | `ui/encryption.rs`, `pin_request.rs` |
| Recherche | `searcher`, `everywhere_searcher`, `everywhere`, `wanted_search` | `ui/search_bar.rs`, `search_everywhere.rs` |
| Panneau et onglets | `panel`, `is_panel_hidden`, `is_trash_shown`, `revealed_tab`, `renaming` | `ui/notes_panel.rs`, `note_tabs.rs` |
| Notes en mémoire | `list`, `note`, `others`, `resting`, `reading`, `unreadable`, `removing`, `leaving` | `ui/loading.rs`, `removing.rs`, `saving.rs` |

Les cinq premiers groupes sont faits : `Exports`, `Opens`, `Encryption`, `Searches` et `PanelState`. `NotepadTool` passe de 62 à 40 champs.

Le dernier n'est pas fait. Ces champs sont utilisés ensemble dans presque tout l'outil : une structure de plus allongerait chaque ligne sans rien séparer.
