# evol-0020 : zoomer dans la note, et dans toute l'appli

**Date :** 2027-01-01
**Concerne :** le bloc-notes, la zone d'écriture : F-93, nouvelle. La page Réglages : F-95, nouvelle.
**Statut :** fait (0.40.0), validé et essayé sous Windows le 2027-01-01.

## Pourquoi

Je veux lire ou écrire plus grand, ou voir plus de texte à la fois, sans régler la taille de chaque style.

Aujourd'hui, `Ctrl` + `+` et `Ctrl` + `-` agrandissent toute l'appli, menus compris. Rien ne le dit dans l'appli, et ce n'est pas retenu.

## Ce qui change

| N° | Règle ajoutée |
|---|---|
| **F-93** | Zoomer dans la note, sans changer le reste de l'appli |
| **RG-685** | `Ctrl` + molette sur la note change son zoom, de 50 à 250 %, par pas de 10. Quand le clavier est dans la note, `Ctrl` + `+`, `Ctrl` + `-` et `Ctrl` + `0` font de même, et `0` revient à 100 %. Ailleurs, ces touches agrandissent toute l'appli, comme aujourd'hui |
| **RG-686** | Tout le contenu de la page suit : texte, titres, code, cases, flèches et numéros de ligne. Au-dessus de 100 %, les retraits et les marges de gauche et de droite grandissent moins que le texte, pour lui laisser la place : à 200 %, ils ne prennent que 30 % de plus. Le bloc agrandi et le code source aussi. La barre du haut, la liste des notes et la barre du bas ne changent pas |
| **RG-687** | Le zoom est le même pour toutes les notes, et il est retenu à la réouverture |
| **RG-688** | La barre du bas affiche le zoom s'il n'est pas à 100 %. Un clic dessus revient à 100 % |
| **RG-689** | Zoomer garde à l'écran l'endroit que je lis : ce qui est sous la souris avec la molette, sinon la ligne du curseur si elle est affichée, sinon le haut de la page. La note, son fichier et ses exports ne changent pas |
| **F-95** | Régler le zoom de toute l'appli |
| **RG-693** | Réglages > Apparence a une ligne « Zoom de l'appli » : un bouton pour réduire, le zoom en cours, un bouton pour agrandir, et « Par défaut », qui revient à 100 %. Il va de 50 à 200 %, par pas de 10, avec les raccourcis aussi : egui allait jusqu'à 500 %, et l'appli s'arrêtait. L'aide de la ligne donne les raccourcis : `Ctrl` + `+`, `Ctrl` + `-` et `Ctrl` + `0` |
| **RG-694** | Les boutons et les raccourcis changent la même valeur. Elle est retenue à la réouverture |

## Livraisons

1. **Le visuel :** le zoom à la molette et au clavier, sur toute la page (RG-685, RG-686, RG-688), et la ligne des réglages (RG-693). Avec le visuel d'[evol-0019](evol-0019-styles-du-bloc-notes.md). À essayer avant la suite.
2. **Le reste :** le zoom de l'appli retenu (RG-694), la position gardée, les cas particuliers et les tests.

## Critères d'acceptation

- [x] À 50, 100 et 250 %, le curseur, la sélection, les cases et les boutons sont au bon endroit (RG-686).
- [ ] À 100 %, la note s'affiche exactement comme avant.
- [x] `Ctrl` + molette ne fait pas défiler la note, et la molette seule ne zoome pas, sur un bloc de code aussi (RG-685).
- [x] Clavier dans la note, seule la page change. Clavier ailleurs, toute l'appli change (RG-685).
- [x] Une fenêtre trop petite pour la note n'arrête pas l'appli, à tous les zooms.
- [x] Le zoom est là après une réouverture, et une valeur abîmée dans les réglages revient à 100 % (RG-687).
- [x] La ligne lue reste à l'écran, dans une grande note aussi, et zoomer n'y bloque pas la fenêtre (RG-689).
- [x] Les boutons des réglages et les raccourcis donnent le même zoom, affiché aussitôt, et s'arrêtent à 50 et à 200 % (RG-693, RG-694).
- [x] Après une réouverture à un autre zoom, l'appli retrouve ce zoom, et la fenêtre sa taille et sa place (RG-694).
- [ ] À la main : lire et écrire à 80 et à 130 %, sur de vraies notes.

## Conséquences

- Les deux zooms s'additionnent : celui de toute l'appli continue d'agrandir aussi la note.
- Aucune nouvelle dépendance. Le format des notes ne change pas.
