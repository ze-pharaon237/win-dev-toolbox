# 0039 : les textes sont lus un par un

**Date :** 2026-12-30
**Complète :** RG-60 (un texte absent ou en trop dans un fichier de langue est une erreur).

## Pourquoi

Compiler l'exe prenait 9 minutes, et un peu plus à chaque texte ajouté. Pour une structure de plusieurs centaines de champs, `#[derive(Deserialize)]` produit des fonctions énormes. Le compilateur passait jusqu'à 5 minutes à en optimiser une seule, pour les textes de Trivy, sur un seul cœur.

## Décision

Les textes de chaque outil sont déclarés avec la macro `locale_texts!` (`core/i18n/locale_file.rs`). Elle écrit la structure et une fonction `parse` qui lit chaque texte l'un après l'autre, note la première erreur et la rend à la fin.

| Essai | Compilation | Exe |
|---|---|---|
| Avant | 9 min | 12,4 Mo |
| Sans l'optimisation la plus lente (`no-vectorize-slp`) | 4 min | 12,5 Mo |
| **Textes lus un par un** | **2 min 30 s** | **10,8 Mo** |
| La même chose, répartie sur 16 cœurs (`lto = "thin"`) | 1 min 45 s | 13,7 Mo |

Les réglages de la version publiée ne changent pas : la répartition fait gagner peu, et l'exe grossit de 3 Mo.

## Conséquences

- Les fichiers de langue et la façon d'utiliser un texte ne changent pas.
- Un nouvel outil déclare ses textes avec `locale_texts!`, pas avec `#[derive(Deserialize)]`.
- Les autres structures, bien plus petites, gardent `#[derive(Deserialize)]`.
