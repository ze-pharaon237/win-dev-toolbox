# 0006 : zone de notification et démarrage avec Windows, plus tard

**Date :** 2026-12-27
**Complète :** la fiche [01-fondations](../cadrage/01-fondations.md), qui met le lancement au démarrage hors périmètre, et les contraintes de [projet.md](../projet.md), qui l'excluent.

## Décision

Deux fonctionnalités sont prévues pour plus tard, hors des sept livraisons des fondations. Chaque option se règle dans la page Réglages.

| N° | Fonctionnalité | Options | Statut |
|---|---|---|---|
| **F-21** | Icône dans la zone de notification, à côté de l'horloge | Afficher l'icône. Fermer la fenêtre laisse l'appli tourner. Réduire la fenêtre la cache dans cette zone | Annulé |
| **F-22** | Démarrage avec Windows | Lancer l'appli à l'ouverture de session. La lancer cachée, sans ouvrir de fenêtre | Annulé |

## À trancher au cadrage

- **RG-06** : fermer la fenêtre arrête tout. Avec F-21, seul « Quitter », sur l'icône, le ferait.
- **RG-13** : l'appli n'écrit jamais hors de son dossier. F-22 demande une valeur dans le registre de l'utilisateur, sans droits administrateur. Il faudra une exception, et la retirer à la désinstallation (RG-47).
- **Contraintes du projet** : « aucun lancement au démarrage de Windows » deviendrait « aucun, sauf si je l'active ».
- Les valeurs par défaut, le menu de l'icône, et la RAM et le CPU de l'appli cachée.

## Conséquence

Aucun code avant ce cadrage. D'ici là, les règles actuelles s'appliquent.
