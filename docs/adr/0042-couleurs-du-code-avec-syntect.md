# 0042 : les couleurs du code avec syntect

**Date :** 2026-12-30
**Change :** la fiche [05-bloc-notes](../cadrage/05-bloc-notes.md) (RG-342, RG-379) et l'[ADR 0041](0041-precisions-livraison-4-bloc-notes.md) (RG-425).

## Pourquoi

Les cinq langages de la fiche étaient lus par du code de l'appli, avec une liste de mots pour chacun. Chaque langage de plus demandait une liste et des tests, pour peu de couleurs différentes.

## Décision

La bibliothèque `syntect` lit le code, avec les grammaires de Sublime Text qu'elle contient. Les couleurs restent celles du thème de l'appli.

| N° | Règle ajoutée |
|---|---|
| **RG-436** | Le menu propose 24 langages et le texte brut : Batch, C, C++, C#, CSS, Diff, Go, Groovy, HTML, Java, JavaScript, JSON, Makefile, Markdown, PHP, Properties, Python, Ruby, Rust, Shell, SQL, TypeScript, XML et YAML. Il défile, à la souris et au clavier |
| **RG-437** | Une ligne de code de plus de 16 Ko s'affiche sans couleurs. Dans un long bloc, les couleurs peuvent arriver un instant après le texte : la frappe n'attend jamais |

Un état est gardé pour chaque ligne : une frappe ne relit que la ligne changée, et les suivantes seulement si leur sens change. Au plus 4 ms de lecture par image.

## Mesures

Essai séparé, sous Linux, le 2026-12-30.

| | `onig` | `fancy-regex` |
|---|---|---|
| RAM après huit langages | + 5,6 Mo | + 54 Mo |
| Vitesse | référence | 2 fois plus lent |
| Une frappe | 0,3 ms au plus | |
| Fichier Java de 1 Mo, entier | 0,6 s et + 20 Mo de RAM | |
| `exe` Windows | + 1,1 Mo environ | |

## Dépendance

- `syntect` 5.3, avec `default-features = false`. Neuf paquets s'ajoutent à `Cargo.lock`.
- `onig` contient du code en C, Oniguruma, compilé dans l'exe. Aucune DLL de plus.
- **Limite :** le dépôt d'Oniguruma est archivé depuis avril 2025. Une faille n'y serait plus corrigée. Il ne lit ici que le code que je colle moi-même. Le moteur en Rust, `fancy-regex`, se choisit en changeant une ligne de `Cargo.toml`. `onig` est gardé : le bloc-notes n'accède jamais au réseau.

## Conséquences

- TypeScript emploie la grammaire de JavaScript : les types n'ont pas de couleur à eux.
- TOML, Dockerfile et PowerShell manquent. Un langage inconnu est gardé et affiché sans couleurs (RG-378).
