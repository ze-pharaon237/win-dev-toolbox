# 0054 : un dossier par composant

**Date :** 2026-12-31
**Complète :** le [fix-0011](../fix/fix-0011-un-dossier-par-composant.md).
**Statut :** accepté.

## Pourquoi

Des dossiers contenaient jusqu'à 53 fichiers au même niveau, avec leurs tests au milieu. On ne voyait pas ce qui va ensemble.

## Décision

Dans `ui/components/`, `ui/pages/` et `tools/<outil>/` :

1. Un élément qui a des tests ou des parties a son dossier. Son fichier principal est `mod.rs`, comme `index.ts` en React.
2. Un élément d'un seul fichier, sans test, reste un simple fichier.
3. Les éléments qui vont ensemble partagent un dossier de famille. Si l'un d'eux contient les autres, il donne son nom au dossier et il est son `mod.rs` : `title_bar/mod.rs`, `title_bar/window_buttons.rs`. Sinon, `mod.rs` ne fait que déclarer la famille : `dialogs/`.
4. Une partie d'un élément garde son test à côté d'elle, sans autre dossier : `text_field/paste.rs` et `text_field/paste_test.rs`.
5. Les tests d'un outil entier sont dans `tools/<outil>/tests/`.
6. `x.rs` à côté d'un dossier `x/` n'est plus utilisé, dans tout le projet.

```text
ui/components/
  card.rs               un seul fichier, sans test
  dialogs/              une famille
    mod.rs
    close_dialog.rs
    dialog/             un élément avec son test
      mod.rs
      dialog_test.rs
  text_field/           un élément et ses parties
    mod.rs
    text_field_test.rs
    paste.rs
    paste_test.rs
```

## Conséquences

- `core/` et `system/` restent à plat : peu de fichiers, et ce ne sont pas des composants. Seul `core/i18n/` suit la règle 6.
- Les tests d'un outil gardent leur nom complet (`tools::jwt::jwt_test::…`) : `scripts/check.sh` et `scripts/check-privacy.sh` ne changent pas.
- Ce qui n'était visible que du dossier parent (`pub(super)`) l'est parfois de tout le `ui/` ou de tout le `domain/` de l'outil, jamais plus loin.
- **Inconvénient :** plusieurs onglets de l'éditeur s'appellent `mod.rs`. VS Code affiche le nom du dossier à côté.
