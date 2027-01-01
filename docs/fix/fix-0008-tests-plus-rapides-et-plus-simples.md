# fix-0008 : des tests plus rapides et plus simples

**Date :** 2026-12-31
**Concerne :** tous les tests de l'appli. Rien ne change à l'écran.
**Statut :** fait (0.32.1). Rien à essayer sous Windows.

- **Problème :** la suite de l'appli (1111 tests) prend 66 s et charge le processeur. 185 tests de plus d'une seconde font 79 % du temps cumulé. Chaque outil a aussi réécrit son propre banc d'essai.
- **Cause :**
  - les bibliothèques sont compilées sans optimisation pour les tests, alors qu'elles font le gros du travail : mise en page des textes, chiffrement ;
  - certains tests utilisent des données plus grosses que nécessaire, ou recréent l'outil des dizaines de fois ;
  - il n'y a pas de module commun pour les tests.
- **Correction :** les étapes ci-dessous. La suite passe de 66 s à 17 s environ, sur le même PC.
- **Vérifié par :** la durée de la suite. Six règles cassées exprès ont fait échouer 23 tests, dont ceux qui ont été allégés.

## Résultat

| Étape | Ce qui est fait |
|---|---|
| Bibliothèques optimisées | Niveau 1 : la suite passe de 66 s à 40,6 s. Le niveau 3 ne gagne qu'une seconde de plus, pour une première compilation plus longue (191 s au lieu de 166 s) |
| Tests allégés | De 40,6 s à 17 s environ. `EDIT_LIMIT` vaut 16 Ko dans les tests, et les tests au hasard font moins de tours |
| Banc d'essai commun | `test_bench/`, utilisé par les quatre outils. `locale_files_test.rs` remplace les cinq contrôles des textes |
| Test instable | Trouvé et corrigé, voir plus bas |

**Pas mesuré :** le temps ajouté à la CI, qui recompile tout à chaque fois. À regarder à la prochaine PR. S'il est trop long, garder le niveau 0 dans la CI seulement.

Les chemins ci-dessous sont ceux d'avant le [fix-0011](fix-0011-un-dossier-par-composant.md).

## 1. Optimiser les bibliothèques en mode test

Dans `Cargo.toml`, à la racine :

```toml
[profile.dev.package."*"]
opt-level = 1
```

Seules les bibliothèques sont concernées, pas le code de l'appli. La première compilation sera plus longue, y compris dans la CI : la mesurer aussi. Si le gain ne la compense pas, ne pas garder.

## 2. Alléger les tests les plus lents

Durées mesurées dans la suite complète, où les tests se partagent le processeur. Le premier prend 16 s quand il est seul.

| Durée | Test | Fichier | Piste |
|---|---|---|---|
| 53 s | `a_large_text_is_read_only_until_i_unlock_it` | `tools/jwt/jwt_test.rs` | Trois collages de 300 Ko, pour un seuil de 250 Ko (`EDIT_LIMIT`). Baisser le seuil dans le test, avec des textes de quelques Ko |
| 23 s | `a_big_json_has_colors_when_read_only` | `tools/jwt/jwt_layout_test.rs` | Même seuil |
| 18 s | `the_context_menu_replaces_a_read_only_text` | `tools/jwt/jwt_test.rs` | Même seuil |
| 10 à 15 s chacun | `numbers_follow_the_scrolling`, `blocks_never_overlap`, `clearing_the_page_leaves_nothing` | `tools/jwt/jwt_test.rs` | Même seuil |
| 29 s | `selecting_past_the_edge_scrolls` | `tools/jwt/jwt_test.rs` | 20 Ko et 200 images : un texte plus court suffit |
| 28 s | `any_sequence_of_actions_is_safe` | `tools/notepad/notepad_test.rs` | 500 actions sur de longues notes : réduire les deux |
| 25 s | `a_bar_button_acts_up_to_its_edge_only` | `tools/notepad/notepad_test.rs` | L'outil est créé 66 fois : le réutiliser, ou ne garder qu'un bouton de chaque sorte |
| 14 s | `each_shortcut_works_with_the_chosen_key_only` | `tools/notepad/notepad_shortcuts_test.rs` | L'outil est aussi créé 66 fois |
| 16 s chacun | `a_damaged_file_never_crashes`, `any_text_is_read_back_unchanged` | `tools/notepad/domain/note_format_test.rs` | 20 000 tours |
| 8 à 13 s chacun | `no_letter_is_lost`, `a_broken_source_is_kept_as_it_is`, `the_source_of_a_note_gives_it_back` | `tools/notepad/domain/export/markdown_file_test.rs`, `source_test.rs` | 10 000 à 40 000 tours |

Le hasard de ces tests part toujours du même nombre (`core/random_test.rs`) : chaque lancement refait donc exactement les mêmes tours. En réduire le nombre enlève peu, mais les cas tirés en dernier ne sont plus vus.

Règles pour alléger :

- Presque aucun test n'est en double : on allège, on ne supprime pas en masse.
- `both_locale_files_are_complete` existe cinq fois (les quatre `texts_test.rs` et `core/i18n_test.rs`) : garder un seul contrôle, qui parcourt tous les fichiers de textes.
- Un test de calcul reste dans `domain/`. Un test qui crée tout l'outil ne vérifie que ce qui se voit à l'écran.
- Aucune règle `RG-` ne perd son dernier test.

## 3. Un banc d'essai commun

Un dossier `crates/app/src/test_bench/`, compilé seulement pour les tests. `test_helper` ne convient pas : le projet évite les noms vagues.

| Contenu | Repris de |
|---|---|
| Un builder : taille de la fenêtre, langue, dossier, durée d'une image, puis `build(outil)` | Le début des quatre `Bench` |
| Les gestes communs : `click`, `click_at`, `paste`, `focus`, `area`, `shows`, `settle` | `jwt_test.rs`, `ansible_vault_test.rs`, `trivy_test.rs`, `notepad_test.rs` |
| `FakeDrop`, le faux fichier déposé | `trivy_test.rs` et `notepad_drop_test.rs`, à l'identique |
| `TestFolder`, le dossier temporaire | `system/folder_test.rs` |
| `Random` et `PIECES` | `core/random_test.rs` |

Chaque outil garde un petit `Bench` pour ses propres gestes, posé sur le banc commun. Le banc commun ne connaît aucun outil.

Les `Bench` de `domain/` (`session_test.rs`, `series_test.rs`, `kept_scans_test.rs`) n'affichent rien : ils ne changent pas.

## 4. Un test instable

Le 2026-12-31, un test de l'appli a échoué une fois pendant `make check`, puis toute la suite est passée deux fois sans rien changer. Son nom n'est pas connu : le hook de commit ne montre que la fin de la sortie.

- **Lesquels :** `an_update_asks_the_same_question` et `a_failed_search_is_announced`. Les deux attendent la réponse d'un thread.
- **Cause :** dans les tests de l'appli, `run()` échoue après 4 images de suite. Sur un PC chargé, la réponse arrive au milieu et en ajoute deux.
- **Correction :** la limite est de 20 images dans `app_test.rs`, comme dans le banc d'essai des outils.
- **Vérifié par :** les mêmes tests, répétés 50 secondes sur 4 processeurs surchargés. Avant, 55 séries en échec. Après, aucune.

## Points d'attention

- `scripts/check.sh` exclut des tests de la CI par leur chemin (`--skip tools::jwt::jwt_test::`…), et `scripts/check-privacy.sh` en lance un par le sien. Un module renommé doit y être corrigé, sinon la CI lancerait des tests prévus pour rester locaux.
- `source_rules_test.rs` ignore seulement les fichiers en `_test.rs` : garder cette fin de nom dans `test_bench/`, ou adapter le contrôle.
