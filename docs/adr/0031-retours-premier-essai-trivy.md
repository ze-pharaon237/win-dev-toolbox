# 0031 : retours du premier essai de Trivy

**Date :** 2026-12-29
**Complète :** la fiche [04-trivy](../cadrage/04-trivy.md) (RG-250, RG-251, RG-254, et le tableau « Erreurs et limites »).

## Pourquoi

Au premier essai sous Windows, l'appli était lancée depuis un dossier WSL (`\\wsl.localhost\…`). Les 149 Mo de la base sont arrivés, puis Trivy a échoué : une de ses bibliothèques, `go-getter`, lit mal un chemin réseau, et ne retrouve plus le fichier qu'elle vient de recevoir. L'outil conseillait à tort de vérifier le réseau.

La vraie raison était dans les messages de Trivy, mais au bout d'une ligne plus large que la fenêtre, sans barre de défilement visible.

## Décision

| N° | Règle ajoutée |
|---|---|
| **RG-295** | Si l'appli est dans un dossier réseau ou WSL, l'outil le dit dès son ouverture et n'accepte aucun fichier. Rien n'est téléchargé. Le reste de l'appli fonctionne |
| **RG-296** | Les messages de Trivy ne sont pas coupés à la ligne. Une barre de défilement est toujours visible quand ils dépassent, en largeur comme en hauteur. Sélectionner au-delà du bord fait défiler dans les deux sens, comme dans un champ de texte (RG-154) |
| **RG-297** | Si une base est arrivée en entier mais que son installation échoue, le message le dit et renvoie aux messages de Trivy, au lieu de parler du réseau |

## Conséquences

- Les fichiers à scanner peuvent toujours venir de WSL (RG-240) : ils sont copiés, et Trivy ne lit que la copie.
- **Limite :** un partage réseau qui a sa propre lettre, comme `Z:`, n'est pas reconnu. Son chemin se lit normalement, mais rien n'a été essayé.
- **Écarté :** recevoir la base dans le dossier temporaire de Windows. Ce serait écrire hors du dossier de l'appli (RG-13, RG-258).
