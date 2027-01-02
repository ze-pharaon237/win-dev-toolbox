# evol-0030 : ranger les jours par date

**Date :** 2027-01-02
**Concerne :** le bloc-notes. Ajoute F-104. Complète [evol-0026](evol-0026-accordeon-du-jour-au-curseur.md).
**Statut :** validé le 2027-01-02, fait (0.44.0) et essayé le même jour. Une seule livraison.

## Pourquoi

Avec evol-0026, un jour se crée au curseur, sans tri. Dans un long journal, ou après un import, les jours peuvent se retrouver dans le désordre. Chaque accordéon du jour a pourtant sa date dans le fichier (`date=`) : l'appli peut les ranger, mais seulement à la demande.

## Ce qui change

| N° | Règle ajoutée ou remplacée |
|---|---|
| **F-104** | Ranger par date les accordéons du jour d'une note |
| **RG-784** | Un bouton avec une icône, « Ranger les jours », suit « Aujourd'hui » et sa flèche. Il ouvre une fenêtre. Il est grisé dans le code source, dans un fichier modifié sur place, et quand la note a moins de deux accordéons datés au premier niveau |
| **RG-785** | La fenêtre propose deux ordres : du plus ancien au plus récent, ou du plus récent au plus ancien. Le dernier ordre appliqué est retenu |
| **RG-786** | Elle propose la partie à ranger : toute la note (par défaut), au-dessus du curseur, en dessous du curseur, ou la sélection. L'accordéon qui contient le curseur est compris dans les deux cas. Un choix qui contient moins de deux accordéons datés est grisé, et « La sélection » n'apparaît que s'il y en a une |
| **RG-787** | Avant de valider, elle affiche le nombre d'accordéons datés dans cette partie, leur première et leur dernière date, et combien changeront de place. Ces nombres suivent les choix. Si tout est déjà dans l'ordre, elle le dit et « Ranger » est grisé |
| **RG-788** | Seuls les accordéons datés du premier niveau bougent, chacun avec tout son contenu. Ils échangent leurs places entre eux : un texte, une tâche ou un accordéon sans date reste exactement où il est. La date compte, pas le titre. Deux accordéons de la même date gardent leur ordre |
| **RG-789** | Un accordéon daté placé dans un autre ne bouge pas. S'il y en a dans la partie choisie, la fenêtre donne leur nombre |
| **RG-791** | La fenêtre liste ce qui se trouve entre les jours de la partie choisie et qui ne bougera pas : textes, tâches, accordéons sans date, blocs de code. Chaque élément du premier niveau a une ligne, avec son numéro et le début de son texte. Les lignes vides n'y sont pas. Le numéro est celui du code source, le seul que l'appli affiche. Un clic ferme la fenêtre et mène à l'élément, sans rien ranger. Une longue liste défile |
| **RG-790** | Un seul `Ctrl` + `Z` annule tout le rangement. Les accordéons repliés le restent, le curseur suit sa ligne, et la note défile pour le garder à l'écran |

## À l'écran

```
 Ranger les jours

 Ordre
 (●) Du plus ancien au plus récent
 ( ) Du plus récent au plus ancien

 Partie de la note
 (●) Toute la note
 ( ) Au-dessus du curseur
 ( ) En dessous du curseur

 12 accordéons datés, du 3 au 23 décembre 2026.
 7 changeront de place.

 Entre les jours, 2 éléments ne bougeront pas :
   Ligne 14   Penser à relire le contrat…
   Ligne 52   ▸ Idées

                                   [Ranger]   [Annuler]
```

## Exemple

Du plus ancien au plus récent, sur toute la note :

| Avant | Après |
|---|---|
| 23 décembre | 21 décembre |
| *Un texte* | *Un texte* |
| 21 décembre | 22 décembre |
| *Accordéon « Idées », sans date* | *Accordéon « Idées », sans date* |
| 22 décembre | 23 décembre |

## Critères d'acceptation

- [x] Les deux ordres, sur toute la note, au-dessus, en dessous et sur une sélection (RG-785, RG-786).
- [x] Curseur dans un accordéon daté, entre deux, au tout début et à la fin de la note (RG-786).
- [x] Nombres et dates justes pour chaque choix, et le nombre annoncé est celui des accordéons qui ont vraiment bougé (RG-787).
- [x] Jours déjà dans l'ordre : « Ranger » est grisé, avec la raison (RG-787).
- [x] Textes et accordéons sans date entre les jours : toujours à la même place. Aucune ligne perdue ni ajoutée (RG-788).
- [x] La liste donne chaque élément entre deux jours, avec le bon numéro, et rien si tout est dans les jours. Elle suit la partie choisie. Un clic mène au bon endroit (RG-791).
- [x] Titre renommé, même date deux fois, années différentes (RG-788).
- [x] Accordéon daté dans un autre : il ne bouge pas, et il est compté à part (RG-789).
- [x] Un seul `Ctrl` + `Z` rend la note d'avant, et `Ctrl` + `Y` la range de nouveau (RG-790).
- [x] `Échap` et « Annuler » ne changent rien. La fenêtre s'utilise au clavier.
- [x] À 900 × 600, dans les deux langues, la barre du haut garde tous ses boutons (RG-784).

## Conséquences

- Rien n'est rangé automatiquement : ni à la création d'un jour, ni à l'ouverture.
- Le format des notes ne change pas.
- Un texte écrit sous un jour, hors de son accordéon, ne le suit pas. Pour qu'il le suive, il doit être dans l'accordéon.
- Le [guide de saisie](../bloc-notes/saisie.md) décrit le nouveau bouton, dans le même changement que le code.
- Aucune nouvelle dépendance.
