# fix-0009 : du code répété entre les outils

**Date :** 2026-12-31
**Concerne :** les quatre outils et les composants communs. Rien ne change à l'écran, ni dans `settings.toml`.
**Statut :** fait (0.32.1), essayé sous Windows.

- **Problème :** le même code existe dans plusieurs outils. Une correction doit être faite à plusieurs endroits, avec le risque d'en oublier un.
- **Cause :** un outil n'utilise jamais le code d'un autre. Ce qui devenait commun a été recopié, au lieu d'aller dans `core/` ou `ui/components/`.
- **Correction :** les quatre points ci-dessous.
- **Vérifié par :** les tests actuels, sans changer ce qu'ils attendent, et de nouveaux tests pour les réglages, les calculs, la sélection et les textes communs. La case à cocher est vue par les tests du bloc-notes.

L'architecture reste modulaire : les outils dépendent du code commun, jamais l'inverse, et jamais l'un de l'autre.

Les chemins partent de `crates/app/src/`. Ce sont ceux d'avant le [fix-0011](fix-0011-un-dossier-par-composant.md).

## 1. Charger et comparer les réglages

`load_settings` et `changed_settings` sont presque identiques dans les quatre outils, qui gardent chacun deux copies de leurs réglages : `settings` et `known_settings`.

Prévu : un type générique `ToolSettings<T>` dans `core/`, qui garde les deux copies et sait les lire et dire si elles ont changé.

| Reste dans l'outil | Devient commun |
|---|---|
| Sa structure de réglages, ses valeurs par défaut, le nom de sa section | Lire la section, ou rendre `InvalidSettings` |
| Ce qu'il fait après la lecture : JWT et Ansible Vault remettent leurs séparations en place | Comparer avec la dernière version connue, et rendre la section si elle a changé |

- **Fichiers :** `tools/jwt/mod.rs`, `tools/ansible_vault/mod.rs`, `tools/trivy/mod.rs`, `tools/notepad/mod.rs`.
- `InvalidSettings` est dans `tools/mod.rs` : il doit passer dans `core/`, qui ne dépend pas des outils.

## 2. Une case à cocher commune

La case d'une tâche est dessinée deux fois, avec les mêmes tailles : dans la note, et dans la vue des tâches.

Prévu : `ui/components/checkbox.rs`, qui dessine la case (cochée, survolée, désactivée). La zone du clic et le nom lu par un lecteur d'écran restent chez l'appelant, car ils diffèrent.

- **Fichiers :** `tools/notepad/ui/task_view.rs` (`show_box`) et `tools/notepad/ui/note_editor/line_buttons.rs` (`Look::Checkbox`).

## 3. La sélection gardée par le clic droit

egui efface la sélection à l'ouverture du menu. Deux composants la remettent avec le même code.

Prévu : un type `KeptSelection` dans `ui/components/kept_selection.rs`, avec ce qui se passe avant le champ, après le champ, et « Tout sélectionner ».

| Fichier | Fonctions en double |
|---|---|
| `ui/components/selectable_text.rs` | `keep_before`, `keep_after`, `selected`, et « Tout sélectionner » dans `menu` |
| `ui/components/text_field/context_menu.rs` | `prepare_menu`, `keep_selection`, `selected`, `select_all` |

Le contenu des deux menus reste séparé : l'un copie seulement, l'autre coupe et colle aussi. Le menu de la note (`note_editor/context_menu.rs`) a sa propre sélection : il n'est pas concerné.

## 4. Une section commune pour les textes

43 textes étaient identiques en français et en anglais dans au moins deux fichiers. 35 sont devenus communs. Les autres n'ont pas le même sens partout, comme « Restaurer » ou « Notifications ». Une section `[common]` dans `crates/app/locales/fr.toml` et `en.toml`, lue comme `[fields]` et `[gaps]` le sont déjà. Cela aide aussi RG-536 : une action a le même nom partout.

| Textes | Aujourd'hui dans |
|---|---|
| Annuler | L'appli et les quatre outils |
| Oui, Non | Les quatre outils |
| Conserver, Ne pas conserver, Demander, Supprimer, Mettre à jour, Fermer, Sans limite, Aucun, Toutes, Masquer ce message | Trois endroits au plus |
| Enregistrer, Ne pas enregistrer, « Enregistrer les changements ? », Restaurer, Jamais, Copier, Tout sélectionner | L'appli et un outil |
| Renommer, Dupliquer, Épingler, Retirer l'épingle, Agrandir, Réduire (Échap), Ouverture… | JWT et bloc-notes |
| Calcul en cours…, calcul interrompu, texte trop long, « À la fermeture », « Délai avant mise à jour », « Taille maximale d'un texte » | JWT et Ansible Vault |

Un texte ne devient commun que s'il a le même sens partout. « Annuler » en est l'exemple : le bouton d'une question (« Cancel ») est commun, celui qui défait une action dans le bloc-notes (« Undo ») ne l'est pas. « Titre » et « Lien » restent aussi dans leur outil.

- **Fichiers :** `core/i18n.rs` et `core/i18n/`, les `texts.rs` et `locales/` de chaque outil.

## Décidé

- Les cases des fenêtres (fermeture, export CSV, fichiers à scanner, questions de Trivy) gardent le dessin d'egui.
- `OnClose`, les délais et les tailles de JWT et Ansible Vault sont communs, dans `core/calculation_settings.rs`. Leurs trois lignes de réglage sont dans `calculation_rows.rs`.
