# 0041 : précisions de la livraison 4 du bloc-notes

**Date :** 2026-12-30
**Complète :** la fiche [05-bloc-notes](../cadrage/05-bloc-notes.md) (RG-328, RG-342, RG-344, RG-348, RG-349, RG-363 à RG-369, RG-387, RG-388, RG-390), l'[ADR 0037](0037-precisions-livraison-1-bloc-notes.md) et l'[ADR 0038](0038-precisions-livraison-2-bloc-notes.md).

## Pourquoi

La fiche ne dit pas comment saisir, changer ou enlever l'adresse d'un lien. L'ADR 0037 a laissé ouvert ce que devient le souligné dans un `.md`. Le Markdown n'a que six niveaux de titre, pour dix niveaux ici, et rien n'y marque la fin d'un accordéon. Quelques gestes de la recherche et des réglages manquent aussi.

## Décision

La livraison 4 reste en un seul morceau.

| N° | Règle ajoutée |
|---|---|
| **RG-422** | « Lien » ouvre une bulle avec l'adresse. Sans sélection, elle demande aussi le texte à afficher : vide, c'est l'adresse. Avec le curseur dans un lien, elle le modifie ou l'enlève. `Entrée` valide, `Échap` ferme sans rien changer. Le bouton est grisé dans un bloc de code |
| **RG-423** | Une adresse commence par `http://` ou `https://`, sans espace. Elle devient un lien quand je tape une espace ou `Entrée` juste après, ou quand je la colle. `Ctrl` + `Z` ne retire alors que le lien. Seule cette adresse change, pas le reste de la note. Le point, la virgule ou la parenthèse qui la suit n'en fait pas partie. Pas de lien dans du code, au collage en texte brut, ni quand RG-395 est désactivé. Si je modifie ensuite l'adresse, son lien suit. Ce que je tape au milieu d'un lien en fait partie, pas ce que je tape à son bout |
| **RG-424** | Aucune marque n'est convertie à l'intérieur d'une adresse que je tape |
| **RG-425** | Le bouton « Bloc de code » reprend le dernier langage choisi. Sa flèche change celui du bloc où est le curseur, ou crée un bloc. Un clic sur le langage, dans l'en-tête d'un bloc, ouvre le même menu. ` ``` ` crée toujours un bloc de texte brut |
| **RG-426** | « Chercher » ouvre une barre sous les boutons, avec le texte sélectionné s'il tient sur une ligne. `Entrée` va au résultat suivant, `Maj` + `Entrée` au précédent, `Échap` ferme. Les résultats visibles sont tous marqués. Au-delà de 10 000, le nombre affiché est « 10 000+ » |
| **RG-427** | « Chercher partout » montre d'abord les notes dont le nom correspond, puis celles dont le texte correspond, avec leur nombre de résultats. Ouvrir une de ces dernières ouvre aussi la barre de RG-426, au premier résultat. `Échap` vide le champ |
| **RG-428** | Dans un `.md`, les couleurs, le surlignage et les tailles sont perdus, et la fenêtre d'export le dit. Le souligné est gardé (RG-439). Un accordéon devient un titre, de `#` à `######` selon le nombre d'accordéons qui le contiennent, puis une ligne en gras au-delà. Un trait `---` marque sa fin si autre chose qu'un accordéon le suit |
| **RG-429** | Le `.txt` perd aussi l'adresse des liens. Le `.json` a la forme décrite plus bas |
| **RG-430** | La taille maximale ne refuse qu'un collage : la frappe n'est jamais bloquée. Un collage dans un bloc agrandi compte toute la note |
| **RG-431** | Une corbeille gardée « Toujours » n'efface rien. Une durée plus courte s'applique au contrôle suivant : à l'ouverture de l'outil ou de la corbeille |
| **RG-432** | Un clic droit sur un lien propose aussi « Copier l'adresse » et « Copier le texte ». Si son texte est l'adresse, seulement la première |
| **RG-433** | Un long bloc de code ouvert pour le curseur (RG-344) se referme dès que la sélection n'y est plus. Ouvert avec son bouton, il le reste |
| **RG-434** | Un réglage donne le nombre de lignes affichées d'un long bloc : 10, 20, 50 ou toutes. 20 au départ |
| **RG-435** | La bulle « ? » garde sa place d'une page à l'autre. Dans une petite fenêtre, elle défile |
| **RG-449** | Dans une liste déroulante ouverte, une lettre ou un chiffre mène au premier choix qui commence par lui, puis au suivant si je le retape. `Entrée` le choisit. Valable dans toute l'appli : menus du bloc-notes, algorithmes de JWT et réglages |

### Le fichier `.json`

```json
{
  "format": "ngblays-note-export",
  "version": 1,
  "name": "Journal",
  "lines": [
    { "type": "accordion", "level": 0, "open": true, "date": "2026-12-23", "parts": [{ "text": "Mercredi" }] },
    { "type": "task", "level": 1, "done": false, "parts": [{ "text": "Voir " }, { "text": "le suivi", "bold": true, "link": "https://exemple.test" }] },
    { "type": "code", "level": 1, "language": "java", "code": "return 1;" }
  ]
}
```

`type` vaut `text`, `accordion`, `task`, `bullet`, `quote` ou `code`. Un bloc de code est un seul élément. Une mise en forme absente n'est pas écrite : `bold`, `italic`, `underline`, `strike`, `code`, `color`, `highlight`, `size` et `link`.

## Conséquences

- Le format `.note` passe en version 2 ([ADR 0043](0043-markdown-d-abord.md)).
- Dans un `.md`, une ligne suivie d'une autre finit par deux espaces, sinon les lecteurs les mettent bout à bout. Un retrait en début de ligne devient des espaces insécables, sinon il ferait un bloc de code.
- **Limite :** un gras qui commence ou finit au milieu d'un mot, contre une ponctuation, peut s'afficher avec ses `**` dans certains lecteurs. C'est une règle du Markdown.
- **Limite :** dans un `.md`, une adresse dont j'ai retiré le lien en redevient un : la plupart des lecteurs le font d'eux-mêmes.
- **Limite :** « Chercher partout » relit les notes sur le disque à chaque recherche. Son résultat ne suit pas ce que je tape ensuite dans une note.
- L'écriture d'un export passe de Trivy à `system/safe_file.rs` : deux outils s'en servent.
