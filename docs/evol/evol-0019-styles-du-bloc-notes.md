# evol-0019 : style par défaut des accordéons et des citations, et aspect des titres

**Date :** 2027-01-01
**Concerne :** le bloc-notes et la page Réglages : F-92 et F-94, nouvelles. Remplace RG-519 et RG-589.
**Statut :** fait (0.40.0), validé et essayé sous Windows le 2027-01-01.

## Pourquoi

Un accordéon ou une citation ne se distingue pas assez du texte. Il faut remettre en forme chaque titre à la main.

Le style choisi dans les réglages n'est qu'un point de départ : il est écrit dans la note, comme si je l'avais mis avec les boutons. Je peux donc le changer ensuite, même sur un seul mot.

Un titre n'a pas non plus l'aspect d'un titre Markdown : il est plus grand, mais ni en gras ni souligné d'une barre.

La taille des titres, de « Normal » et de « Petit » ne se règle pas.

## Ce qui change

### Accordéons et citations

| N° | Règle ajoutée ou remplacée |
|---|---|
| **F-92** | Choisir le style des nouveaux accordéons et des nouvelles citations |
| **RG-677** | Réglages > Bloc-notes a un bloc « Styles par défaut », avec trois lignes : « Accordéon », « Accordéon du jour » et « Citation ». Chacune a une taille, de `H1` à `H6`, « Normal » ou « Petit », et quatre cases : gras, italique, souligné, barré. Le nom de la ligne s'affiche avec son style : c'est l'aperçu. Une phrase dit que les notes déjà écrites ne changent pas, et que seuls les prochains accordéons et les prochaines citations prennent ce style |
| **RG-678** | Au départ, rien n'est coché. La taille est « Normal », et `H3` pour l'accordéon du jour : une nouvelle ligne a le même aspect qu'aujourd'hui |
| **RG-679** | Un titre d'accordéon ou une citation que je crée prend ce style : avec le bouton, avec `>> ` ou `> `, avec « Aujourd'hui », ou avec `Entrée` dans une citation. Si la ligne a déjà du texte, le style s'y ajoute : rien n'est enlevé, et une taille déjà choisie reste |
| **RG-680** | Ce style est une mise en forme ordinaire. Les boutons de la barre le montrent, l'enlèvent ou le changent, sur toute la ligne ou sur un mot. `Ctrl` + `Z` annule la création en une fois |
| **RG-681** | Un titre ou une citation encore vide garde ce style, même si j'y reviens plus tard pour écrire |
| **RG-682** | Changer le réglage ne change pas les notes déjà écrites. Un texte collé, une note ouverte ou un code source modifié ne prennent pas ce style |
| **RG-683** | Dans un `.md` modifié sur place, ce style n'est pas appliqué : l'appli n'ajoute pas de marques dans un fichier qui sert ailleurs |
| **RG-684** | Le titre d'un accordéon du jour déjà écrit sans taille devient un vrai `H3` à la lecture de la note : il garde son aspect. Le fichier change à la première modification de la note (RG-381). Choisir « Normal » sur ce titre marche enfin |

### Titres

| N° | Règle ajoutée ou remplacée |
|---|---|
| **F-94** | Choisir l'aspect des titres |
| **RG-690** | Réglages > Bloc-notes a un bloc « Titres », avec une ligne par titre, de `H1` à `H6`, et deux cases : « Gras » et « Barre dessous ». Au départ, comme un rendu Markdown courant : tous en gras, et une barre sous `H1` et `H2` |
| **RG-691** | C'est un aspect à l'écran : il vaut aussi pour les notes déjà écrites et les `.md`, et ne change ni le fichier, ni les exports, ni la copie. Le gras d'un titre ne s'enlève donc pas sur un seul mot. Remplace RG-519 |
| **RG-692** | Un titre est une ligne de texte entièrement dans une taille de `H1` à `H6` (RG-538). Une taille posée sur une partie de la ligne, un accordéon, une citation, une tâche ou une puce n'est pas un titre : ni gras ajouté, ni barre |

## À l'écran

```
Styles par défaut
 Accordéon             [ H4      ▾ ]  ☑ Gras  ☐ Italique  ☑ Souligné  ☐ Barré
 Accordéon du jour     [ H3      ▾ ]  ☐ Gras  ☐ Italique  ☐ Souligné  ☐ Barré
 Citation              [ Normal  ▾ ]  ☐ Gras  ☑ Italique  ☐ Souligné  ☐ Barré

Titres
 H1                    ☑ Gras  ☑ Barre dessous
 H2                    ☑ Gras  ☑ Barre dessous
 H3                    ☑ Gras  ☐ Barre dessous
 …
```

Avec « Souligné » coché, un nouvel accordéon « Courses » s'écrit ainsi dans la note :

```
<details open><summary><u>Courses</u></summary>
```

## Livraisons

1. **Le visuel :** les deux blocs des réglages, le style pris à la création (RG-677 à RG-680) et l'aspect des titres (RG-690 à RG-692). Avec le visuel d'[evol-0020](evol-0020-zoom-de-la-note.md). À essayer avant la suite.
2. **Le reste :** la ligne vide, le `.md` sur place, les anciens accordéons du jour, les cas particuliers et les tests (RG-681 à RG-684).

## Critères d'acceptation

- [x] Sans rien régler, un nouvel accordéon, un accordéon du jour et une citation ont le même aspect qu'avant (RG-678).
- [x] Chaque façon de créer prend le style, sur une ligne vide et sur une ligne déjà écrite et mise en forme (RG-679).
- [x] Enlever le souligné d'un seul mot du titre marche, et reste après une réouverture (RG-680).
- [x] Un seul `Ctrl` + `Z` annule la création et son style (RG-680).
- [x] Un titre laissé vide, puis rempli après une réouverture, a le style (RG-681).
- [x] Changer le réglage, coller du Markdown ou ouvrir une note ne change aucun texte existant (RG-682).
- [x] Un `.md` modifié sur place ne reçoit aucune marque en plus (RG-683).
- [x] Une note d'avant cette évolution garde l'aspect de ses accordéons du jour, chiffrée ou non (RG-684).
- [x] Cocher ou décocher « Gras » et « Barre dessous » change tous les titres de ce niveau, dans une note déjà ouverte aussi, sans la marquer comme modifiée (RG-690, RG-691).
- [x] Un mot en `H1` dans une phrase, et un accordéon en `H1`, n'ont ni barre ni gras ajouté (RG-692).
- [x] Une valeur abîmée dans `settings.toml` reprend celle de départ, sans perdre les autres réglages.
- [ ] À la main : régler mes styles et écrire une journée de notes, dans un thème clair et un thème sombre.

## Conséquences

- Les titres des notes existantes passent en gras, et `H1` et `H2` ont une barre. Cela se décoche dans les réglages.
- Un changement de réglage ne se voit que sur les prochains accordéons et les prochaines citations.
- Le format des notes passe à une nouvelle version, pour RG-684. Une version précédente de l'appli n'ouvrira pas une note enregistrée avec celle-ci.
- Une note dont le code source a une erreur, ou un titre daté écrit à la main dans le source sans taille, garde « Normal » : RG-684 ne touche pas un texte gardé tel quel.
- Dans un export `.md`, le souligné, le gras, l'italique et le barré sont gardés. La taille est perdue, comme aujourd'hui.
- Aucune nouvelle dépendance.
