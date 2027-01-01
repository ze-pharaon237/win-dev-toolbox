# fix-0011 : un dossier par composant

**Date :** 2026-12-31
**Concerne :** le rangement du code de l'appli. Rien ne change à l'écran.
**Statut :** fait (0.32.1), essayé sous Windows.

- **Problème :** des dossiers contiennent des dizaines de fichiers au même niveau, avec leurs tests au milieu. On ne voit pas ce qui va ensemble.
- **Cause :** chaque élément affiché a son fichier, mais un dossier n'est créé que lorsqu'il est découpé.
- **Correction :** un dossier par composant, comme en React : son code, ses parties et ses tests au même endroit.
- **Vérifié par :** la suite complète, et une comparaison du code avant et après : seuls les chemins, la visibilité de certaines fonctions et la mise en page ont changé.

| Dossier, dans `crates/app/src/` | Fichiers Rust au même niveau |
|---|---|
| `tools/notepad/domain/` | 53 |
| `tools/trivy/domain/` | 51 |
| `tools/notepad/ui/` | 40 |
| `ui/components/` | 36 |
| `tools/jwt/domain/` | 35 |

## La règle

Elle est dans l'[ADR 0054](../adr/0054-un-dossier-par-composant.md). Le tableau « Trouver un élément de l'interface » du `README.md` dit où est chaque élément.

## Les familles

| Où, dans `crates/app/src/` | Dossiers |
|---|---|
| `ui/components/` | `title_bar/`, `notifications/`, `settings/`, `dialogs/`, `messages/`, `buttons/`, `selection/` |
| `tools/jwt/domain/` | `signing/`, `token/`, `pages/` |
| `tools/jwt/ui/` | `blocks/`, `dates/`, `pages/` |
| `tools/ansible_vault/domain/` | `vault/`, `yaml/`, `keeping/` |
| `tools/ansible_vault/ui/` | `encrypted_block/`, `clear_block/`, `status_bar/` |
| `tools/trivy/domain/` | `files/`, `scan/`, `results/`, `scan_list/`, `bases/` |
| `tools/trivy/ui/` | `files/`, `project_list/`, `result_block/`, `space_panel/`, `settings_group/` |
| `tools/notepad/domain/` | `text/`, `editing/`, `markdown/`, `notes/` |
| `tools/notepad/ui/` | `notes/`, `encryption/`, `formatting_bar/`, `search/`, `files/`, `views/` |

## Contrôle étendu

`the_logic_does_not_use_egui` ne lisait que le `domain/` de JWT, sans ses sous-dossiers. Il est maintenant dans `source_rules_test.rs` et lit celui des quatre outils (RG-19).
