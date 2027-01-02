# evol-0025 : mises à jour au choix, et réinitialisation des réglages

**Date :** 2027-01-02
**Concerne :** la rubrique « À propos » des Réglages : F-16, et F-99, nouvelle. Remplace RG-49 et RG-50, et complète RG-54 et RG-742.
**Statut :** validé le 2027-01-02, fait (0.43.0) et essayé le même jour, sauf une vraie mise à jour : elle attend une version publiée plus récente que la 0.43.0. Une seule livraison, avec les retouches d'[evol-0022](evol-0022-onglets-dans-les-reglages.md).

## Pourquoi

L'appli peut rester ouverte plusieurs jours : une recherche au seul démarrage arrive alors trop tard. Et quand une version est annoncée, il faut encore attendre son téléchargement.

Il n'y a pas non plus de moyen simple de revenir aux réglages de départ. Supprimer `settings.toml` à la main est possible, mais il faut le savoir.

## Ce qui change

### Les mises à jour

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-748** | Remplace RG-49. La recherche automatique se fait à chaque démarrage, puis à la fréquence choisie tant que l'appli est ouverte, même réduite : au démarrage seulement, toutes les heures, toutes les 6 heures, ou une fois par jour (par défaut). Elle reste désactivée par défaut, et ses deux réglages sont alors grisés |
| **RG-749** | Remplace RG-50. Quand une version est trouvée, l'appli prévient seulement (par défaut), ou la télécharge puis prévient. Dans les deux cas, rien n'est installé sans un clic |
| **RG-750** | Une version téléchargée attend un clic sur « Installer », qui ne la télécharge pas une seconde fois. Sinon, le bouton est « Télécharger et installer ». « Annuler », à la question de fermeture (RG-53), garde le fichier prêt |
| **RG-751** | Une version déjà trouvée arrête les recherches automatiques jusqu'au prochain démarrage : un message masqué ne revient pas. Une recherche faite à intervalle qui échoue ne montre pas de message, elle est notée au journal et dans « À propos ». Au démarrage, RG-54 ne change pas |
| **RG-752** | « À propos » donne aussi l'heure de la dernière recherche |

### La réinitialisation

| N° | Règle ajoutée ou remplacée |
|---|---|
| **F-99** | Réinitialiser tous les réglages |
| **RG-753** | En bas de « À propos », « Réinitialiser… » demande une confirmation. Tous les réglages de l'appli et des outils reprennent alors leur valeur par défaut, tout de suite. La langue et le thème redeviennent ceux de Windows |
| **RG-754** | Rien n'est supprimé : ni note, ni contenu conservé, ni journal, ni thème personnalisé. La durée du journal et celle de la corbeille ne sont donc pas raccourcies si elles étaient plus longues que par défaut. La place de la fenêtre et la date de la dernière recherche ne changent pas non plus |

## À l'écran

```
 MISES À JOUR
 Aucune version plus récente
 Dernière recherche : 02/01/2027 03:21
 [Rechercher maintenant]
 ( ●)  Recherche automatique
       Demande à GitHub la dernière version publiée…
       ┌────────────────────────────────────────────────────────┐
       │ Fréquence                 Une fois par jour ▾  Par défaut │
       │ ────────────────────────────────────────────────────── │
       │ Nouvelle version          Prévenir seulement ▾ Par défaut │
       └────────────────────────────────────────────────────────┘

 RÉINITIALISATION
 ┌──────────────────────────────────────────────────────────────┐
 │ Réinitialiser les réglages                    Réinitialiser… │
 └──────────────────────────────────────────────────────────────┘
```

## Critères d'acceptation

- [x] Recherche à chaque démarrage, puis après l'intervalle choisi, et jamais si elle est désactivée (RG-748).
- [x] « Prévenir seulement » ne télécharge rien. « Télécharger, puis prévenir » télécharge sans installer (RG-749).
- [x] Une version téléchargée s'installe sans second téléchargement, même après « Annuler » (RG-750).
- [x] Une version trouvée n'est cherchée ni annoncée deux fois, et un échec à intervalle ne montre pas de message (RG-751).
- [x] L'heure de la dernière recherche est affichée. Un ancien fichier, sans l'heure, se lit encore (RG-752).
- [x] Après confirmation, tous les réglages sont ceux de départ, et le restent à l'ouverture suivante. « Annuler » ne change rien (RG-753).
- [x] Une durée plus longue que par défaut, un thème personnalisé et un contenu conservé restent (RG-754).
- [x] À 900 × 600, dans les deux langues, rien n'est coupé ni superposé.
- [ ] À la main : une vraie mise à jour, téléchargée d'abord, puis installée d'un clic.

## Conséquences

- L'appli n'utilise toujours pas le réseau : c'est `updater.exe`, qui ne change pas (RG-12). Entre deux recherches, rien ne tourne.
- Un fichier téléchargé mais pas installé est effacé au démarrage suivant, comme avant, puis téléchargé de nouveau.
- `settings.toml` a trois nouveaux noms : `last_update_time`, `update_interval` et `on_update`.
- La réinitialisation a les mêmes effets qu'un changement à la main. Une note ou un fichier qui attend « Enregistrer » est par exemple enregistré, si l'enregistrement automatique revient (RG-450).
- Aucune nouvelle dépendance.
