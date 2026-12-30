# Bloc-notes

**État :** fiche validée, livraisons 1 à 4 faites, avec F-78 (ADR 0044). Essais à la main faits, sauf la journée de travail avec le journal. Q6 réglée par la validation : `Alt`, `Ctrl` ou désactivés, sans `Maj` ni `Tab`.

Les numéros suivent ceux des fiches précédentes et de leurs ADR. Les règles communes ne sont pas répétées, seulement citées.

## But

Écrire vite et retrouver plus tard : mémos, listes de tâches, commandes, extraits de code et de logs. Trois usages :

1. **Le journal du jour** : un clic sur « Aujourd'hui », et j'écris.
2. **La note qui dure** : commandes utiles, idées, liste de tâches.
3. **Le collage** : garder un log ou un morceau de code, lisible et facile à recopier.

## Fonctionnalités

| N° | Fonctionnalité | Version | Statut |
|---|---|---|---|
| **F-64** | Éditeur de texte continu : sélection à la souris d'un bout à l'autre, annuler et rétablir | Première | Fait |
| **F-65** | Mise en forme au mot près, partout : texte, titre d'accordéon, tâche | Première | Fait |
| **F-66** | Accordéons, tâches et puces, imbriqués les uns dans les autres | Première | Fait |
| **F-67** | Bouton « Aujourd'hui » | Première | Fait |
| **F-68** | Blocs de code colorés et blocs de texte brut, avec « Copier » et « Agrandir » | Première | Fait |
| **F-69** | Liens | Première | Fait |
| **F-70** | Liste de toutes les notes à gauche, onglets des notes ouvertes, épingles | Première | Fait |
| **F-71** | Enregistrement automatique et reprise à l'ouverture suivante | Première | Fait |
| **F-72** | Corbeille | Première | Fait |
| **F-73** | Recherche dans la note, et dans toutes les notes | Première | Fait |
| **F-74** | Export en `.md`, `.txt` ou `.json` | Première | Fait |
| **F-75** | Réglages de l'outil | Première | Fait |
| **F-79** | Raccourcis clavier, affichés quand `Alt` est maintenue | Première | Fait |
| **F-80** | Vue des tâches de la note, avec accès direct à leur emplacement | Première | Fait |
| **F-76** | Déplacer une ligne ou un accordéon, supprimer un accordéon en un clic | Première | Fait |
| **F-81** | Coller en texte brut | Première | Fait |
| **F-77** | Copier vers Teams ou Word avec la mise en forme | Plus tard | Prévu |
| **F-78** | Ouvrir un fichier `.md` ou `.txt` existant | Plus tard | Fait |
| **F-82** | Coller comme Markdown, ou comme bloc de code | Plus tard | Prévu |

Statuts : Prévu, En cours, Fait.

## Règles de gestion

### Écrire

- **RG-323** : une note est un seul texte continu, fait de lignes. Une ligne est un texte, un titre d'accordéon, une tâche, une puce ou une ligne de bloc de code. Il n'y a pas de champ séparé par bloc.
- **RG-324** : la souris sélectionne n'importe quelle partie de la note, d'une ligne à l'autre, quels que soient leur type et leur niveau. Un double-clic sélectionne un mot, un triple-clic une ligne. `Maj` + flèches et `Ctrl` + `A` marchent aussi.
- **RG-325** : `Ctrl` + `Z` et `Ctrl` + `Y` annulent et rétablissent toute modification : texte, mise en forme, cases, niveaux, suppression d'un accordéon. Des caractères tapés à la suite comptent pour une seule action.
- **RG-326** : l'historique d'annulation d'une note est gardé tant que son onglet est ouvert, dans la limite de 10 Mo. Les actions les plus anciennes sont retirées d'abord.
- **RG-327** : copier donne du texte simple. Si la sélection couvre plusieurs lignes, les tâches commencent par `- [ ] ` ou `- [x] `, les puces par `- `, et le retrait est gardé. Collé dans le bloc-notes, le même contenu retrouve sa mise en forme.
- **RG-328** : un texte collé venu d'ailleurs reste du texte simple. Il n'est jamais transformé en tâches ou en accordéons. Collé dans un bloc de code, il y reste en entier.
- **RG-393** : `Ctrl` + `Maj` + `V`, ou « Coller en texte brut » au clic droit, colle sans aucune mise en forme, même un contenu copié dans le bloc-notes. Les tâches et les puces deviennent alors du texte.

### Mettre en forme

- **RG-329** : gras, italique, barré, code dans le texte, couleur, surlignage et taille s'appliquent exactement aux caractères sélectionnés. Sans sélection, ils valent pour ce que je tape ensuite.
- **RG-390** : taper du Markdown met en forme dès que la marque est fermée, et les marques disparaissent : `**gras**`, `*italique*`, `~~barré~~`, `` `code` `` et `[texte](https://…)`. En début de ligne, `# ` donne la taille « titre » et `## ` la taille « grand ». `Ctrl` + `Z` juste après rend les caractères tapés.
- **RG-391** : une marque ne compte que collée au mot, et précédée d'un espace, d'une ponctuation ou du début de ligne. `2 * 3 * 4`, `a*b*c` et `rm *.log *.txt` restent donc intacts. `#3` aussi, car il faut un espace après le `#`. Rien n'est converti dans un bloc de code ni au collage (RG-328).
- **RG-394** : un `\` tapé juste avant une marque l'empêche d'agir, puis disparaît : `\# 3` donne `# 3`, `\**mot**` donne `**mot**`. Cela vaut aussi pour RG-336. Partout ailleurs, `\` reste un caractère normal, comme dans `C:\temp`.
- **RG-395** : un réglage désactive la mise en forme pendant la frappe (RG-336 et RG-390). Tout reste alors tel que je le tape, et les boutons et raccourcis continuent de marcher.
- **RG-330** : la mise en forme marche de la même façon dans un texte, un titre d'accordéon, une tâche et une puce. Elle ne s'applique pas dans un bloc de code.
- **RG-331** : il y a quatre tailles (petit, normal, grand, titre), cinq couleurs (rouge, orange, vert, bleu, gris) et quatre surlignages (jaune, vert, bleu, rouge). La note retient le nom de la couleur, et chaque thème donne sa valeur (RG-39, RG-40).
- **RG-332** : les boutons montrent la mise en forme de l'endroit où est le curseur. Raccourcis : RG-370.

### Accordéons, tâches et puces

- **RG-333** : un accordéon, une tâche, une puce, un texte ou un bloc de code peut être placé dans un accordéon, sous une tâche ou sous une puce, jusqu'à 10 niveaux.
- **RG-334** : `Tab` descend les lignes sélectionnées d'un niveau et `Maj` + `Tab` les remonte. Dans un bloc de code, `Tab` ajoute un retrait dans le code.
- **RG-335** : `Entrée` crée une ligne du même type. Sur une tâche ou une puce vide, elle revient à un texte. Après le titre d'un accordéon ouvert, elle crée un texte à l'intérieur ; s'il est replié, un texte juste en dessous, au même niveau.
- **RG-336** : au début d'une ligne, `[] ` crée une tâche, `- ` une puce, `> ` un accordéon et ` ``` ` un bloc de code. `Ctrl` + `Z` juste après rend les caractères tapés.
- **RG-337** : replier un accordéon cache tout son contenu et affiche son nombre de lignes. L'état est retenu avec la note.
- **RG-392** : tout ce qui se clique dans la note et sa barre a une zone d'au moins 28 pixels de haut et 24 de large, même si le dessin est plus petit. La flèche d'un accordéon prend toute la marge gauche de son titre, soit 30 pixels sur 36, et s'éclaire au survol. La case d'une tâche a une zone de 28 pixels sur 28.
- **RG-338** : copier ou supprimer une sélection qui couvre un accordéon replié prend aussi son contenu caché. Effacer un caractère au bord d'un accordéon replié l'ouvre, au lieu de modifier un texte invisible.
- **RG-339** : cocher une tâche la grise et la barre, sans changer sa mise en forme ni l'état de ses sous-tâches.
- **RG-382** : « Accordéon » crée le nouveau par rapport au curseur, au même niveau : à la place d'une ligne vide, sous une ligne de texte, ou sous l'accordéon entier si le curseur est sur son titre. Son titre est vide, avec « Titre » en gris, et reçoit le curseur. Il n'a pas de date.
- **RG-383** : un clic dans l'espace vide sous la note place le curseur sur une ligne vide, à la fin et au premier niveau. Elle est créée s'il n'y en a pas. C'est ainsi que j'écris ou que je crée un accordéon après le dernier.
- **RG-384** : au survol du titre d'un accordéon, trois boutons apparaissent à droite : monter, descendre, supprimer. Ils agissent sur l'accordéon entier, replié ou non.
- **RG-385** : monter ou descendre échange l'accordéon avec l'élément voisin du même niveau. Il ne sort pas de l'accordéon qui le contient : au premier ou au dernier rang, le bouton est grisé. `Alt` + `↑` et `Alt` + `↓` font de même pour la ligne ou l'accordéon du curseur, autant de fois que je veux. Pour aller ailleurs, couper et coller garde tout (RG-327).
- **RG-396** : l'élément déplacé reste l'élément courant : il est encadré, le curseur et la sélection le suivent, et la note défile pour le garder à l'écran. Avec les boutons du survol, le curseur se place dans son titre. Tant que la souris n'a pas bougé, un nouveau clic déplace encore le même accordéon, même si un autre est passé dessous. Au premier ou dernier rang, ce clic ne fait rien.
- **RG-386** : supprimer un accordéon se fait sans confirmation. Un message propose « Annuler » pendant quelques secondes, et `Ctrl` + `Z` marche aussi (RG-325).

### Voir seulement les tâches

- **RG-373** : un bouton, à droite des onglets, donne le nombre de tâches non terminées de la note affichée. Un clic remplace la note par la liste de ses tâches, celles des accordéons repliés comprises, dans l'ordre de la note.
- **RG-374** : la liste montre d'abord les tâches non terminées. « Toutes » ajoute les autres. Une tâche non terminée est montrée même si sa tâche parente est cochée. Au-dessus de chaque groupe, une ligne dit où il se trouve : accordéons, puis tâche parente.
- **RG-375** : un clic sur une tâche revient à la note, ouvre les accordéons repliés qui la contiennent, l'amène à l'écran et y place le curseur. `Échap` revient à la note là où elle était.
- **RG-376** : la case se coche aussi depuis la liste, et `Ctrl` + `Z` l'annule. Une tâche cochée y reste visible, grisée, jusqu'à ce que je quitte la vue.

### Aujourd'hui

- **RG-340** : « Aujourd'hui » crée en haut de la note affichée un accordéon titré avec la date du jour, dans la langue de l'interface, et y place le curseur. S'il existe déjà, il est ouvert et le curseur va à la fin.
- **RG-341** : l'accordéon du jour est reconnu par sa date, pas par son titre. Je peux donc renommer ou mettre en forme ce titre.

- **RG-380** : la flèche à côté d'« Aujourd'hui » fait la même chose pour hier, demain ou une date choisie. L'accordéon se place parmi ceux qui ont une date, du plus récent au plus ancien. Les autres accordéons ne bougent pas.

### Raccourcis clavier

Dans cette fiche, `Alt` désigne la touche par défaut. Elle se change (RG-397, RG-398).
- **RG-370** : chaque bouton de la barre a un raccourci `Alt` + une lettre, listé dans « Écran ». L'info-bulle du bouton le donne. `Ctrl` ne sert qu'aux gestes habituels d'un texte : `A`, `C`, `X`, `V`, `Z` et `Y`. Ses autres lettres restent libres.
- **RG-371** : maintenir `Alt` un tiers de seconde affiche la lettre de chaque bouton, comme dans Word. Le raccourci marche aussi sans attendre qu'elles s'affichent. Relâcher `Alt` ou quitter la fenêtre cache les lettres.
- **RG-387** : un bouton avec une flèche a deux actions. Le bouton refait le dernier choix, la flèche ouvre le menu : `Alt` + la lettre pour l'un, `Alt` + `Maj` + la même lettre pour l'autre. Cela vaut pour la couleur, le surlignage et le bloc de code. « Aujourd'hui » suit les mêmes raccourcis, mais le bouton ouvre toujours la date du jour. « Taille » n'a que son menu, ouvert par `Alt` + `M`.
- **RG-388** : le bouton montre la dernière couleur, le dernier surlignage ou le dernier langage choisi, retenu à la fermeture. Au départ : rouge, jaune et texte brut. Sur un texte qui a déjà cette couleur ou ce surlignage, il l'enlève.
- **RG-389** : un menu ouvert reçoit le clavier, le choix actuel déjà marqué. `↑` et `↓` parcourent, `Entrée` choisit, `Échap` ferme sans rien changer. Le curseur et la sélection se retrouvent ensuite exactement où ils étaient. Tant que le menu est ouvert, `Alt` + `↑` ou `↓` y circule aussi, sans déplacer de ligne.
- **RG-397** : la touche des raccourcis se choisit : `Alt` (par défaut) ou `Ctrl`. Les lettres ne changent pas : avec `Ctrl`, « Aujourd'hui » devient `Ctrl` + `J` et son menu `Ctrl` + `Maj` + `J`. Les lettres affichées et les info-bulles suivent ce choix. « Désactivés » retire ces raccourcis et l'affichage des lettres.
- **RG-398** : la touche qui déplace un élément avec `↑` et `↓` se choisit à part : `Alt` (par défaut), `Ctrl` ou « Désactivé ». Les boutons du survol restent disponibles.
- **RG-372** : `Alt Gr`, `Alt` + `Tab`, `Alt` + `F4` et `Alt` + chiffres gardent leur rôle dans Windows et n'affichent rien. `{`, `[`, `|`, `\`, `@` et `#` se tapent donc normalement sur un clavier français.

### Blocs de code

- **RG-342** : un bloc a un langage : texte brut, Java, JavaScript, Shell, JSON ou YAML. Changer de langage ne change que les couleurs. « Texte brut » remplace les « données brutes » de la démo.
- **RG-343** : la coloration distingue mots-clés, textes, nombres, commentaires et clés. Elle suit la frappe. Un code incorrect reste affiché en entier, au pire mal coloré.
- **RG-344** : un bloc de plus de 20 lignes n'en montre que 20, avec « Afficher les N lignes ». La sélection et la recherche l'ouvrent si besoin.
- **RG-345** : « Agrandir » affiche le bloc dans tout l'espace de l'outil. Il y reste modifiable, et `Échap` ou « Réduire » ramène au même endroit de la note.
- **RG-346** : « Copier » copie le code tel quel, sans retrait ajouté.
- **RG-347** : une ligne trop longue passe à la ligne à l'affichage, sans changer le texte.

- **RG-378** : un langage inconnu, écrit à la main dans le fichier, est gardé et affiché sans couleurs.
- **RG-379** : la coloration est calculée à l'affichage. Elle ne modifie jamais le code et n'est jamais écrite dans le fichier.

### Liens

- **RG-348** : une adresse `http://` ou `https://` écrite dans un texte est reconnue seule. `Alt` + `K` met aussi une adresse sur les mots sélectionnés.
- **RG-349** : un clic sur un lien le copie et affiche « Lien copié », comme dans Trivy (RG-273) : l'appli n'ouvre pas le navigateur (RG-12). L'adresse s'affiche au survol. Sélectionner le texte du lien ne le copie pas.

### Notes et onglets

- **RG-350** : le panneau de gauche liste toutes les notes, avec leur nom et leur date de modification. Les épinglées sont en haut, puis les autres, de la plus récente à la plus ancienne. Il se masque comme celui du JWT (RG-137, RG-165).
- **RG-351** : un clic sur une note l'ouvre dans un onglet, ou va à son onglet s'il existe. Fermer un onglet ne supprime rien : la note reste dans la liste. Les onglets se déplacent à la souris et défilent s'ils manquent de place.
- **RG-352** : « Nouvelle » crée « Note 1 », puis « Note 2 », etc. Un double-clic sur son nom, dans la liste ou l'onglet, le change (RG-169). Le clic droit propose renommer, dupliquer, épingler, exporter et supprimer.
- **RG-353** : les notes ouvertes restent en mémoire, dans la limite de 20 Mo de texte. Au-delà, celle affichée depuis le plus longtemps est enregistrée et libérée, puis relue quand j'y reviens. Seule la note affichée est mise en page.

### Garder et reprendre

- **RG-354** : une note est toujours gardée. « À la fermeture » ne s'applique pas à cet outil et aucune question n'est posée. Les notes vides jamais modifiées sont supprimées.
- **RG-355** : à l'ouverture suivante, l'outil retrouve ses onglets, leur ordre, la note affichée, sa position et ses accordéons repliés.
- **RG-356** : une note est enregistrée au plus tard deux secondes après un changement, et toujours avant d'être libérée ou à la fermeture. Au-delà de 5 Mo, ce délai passe à 30 secondes, pour ménager le disque. La barre du bas dit « Enregistré », « Enregistrement… » ou « Non enregistré », avec la raison.
- **RG-357** : une coupure pendant l'enregistrement laisse la version précédente intacte (RG-124). Si l'enregistrement échoue, la note reste en mémoire, un message le dit, et un nouvel essai a lieu au changement suivant (RG-135). Fermer l'appli demande alors confirmation.
- **RG-358** : si le fichier d'une note a changé hors de l'appli, elle n'est pas écrasée. L'outil propose « Garder ma version », qui met l'autre dans une nouvelle note, ou « Prendre le fichier ».
- **RG-359** : un fichier illisible est signalé et jamais modifié. Une balise inconnue s'affiche comme du texte et reste dans le fichier.
- **RG-377** : tout ce que je tape est relu à l'identique, même les caractères qui ont un sens dans le format : `*`, `` ` ``, `~~`, `<`, `[`, `]`, `\`, `- ` ou `[ ] ` en début de ligne. L'export `.md` les protège aussi.
- **RG-381** : une note d'un format plus ancien s'ouvre normalement. Elle passe au format actuel à son premier changement.
- **RG-360** : lire, enregistrer, chercher et exporter se font hors du fil de l'interface (RG-07).

### Corbeille

- **RG-361** : supprimer une note la met à la corbeille, sans confirmation sauf si elle est épinglée. Un message propose « Annuler » pendant quelques secondes.
- **RG-362** : la corbeille permet de restaurer une note, de l'effacer ou de tout vider. Ces deux dernières actions demandent confirmation.
- **RG-363** : une note est effacée pour de bon 30 jours après sa suppression (durée réglable). Le contrôle se fait à l'ouverture de l'outil.

### Chercher

- **RG-364** : `Alt` + `F` cherche dans la note, sans tenir compte des majuscules ni des accents, avec le nombre de résultats, le précédent et le suivant. Un résultat dans un accordéon replié l'ouvre.
- **RG-365** : « Chercher partout », dans le panneau, filtre la liste par nom puis par contenu. Une nouvelle recherche remplace celle en cours. Un clic ouvre la note au premier résultat. La corbeille n'est pas fouillée.

### Exporter

- **RG-366** : l'export porte sur la note ou la sélection, dans le format choisi, à l'emplacement que je choisis (RG-13). La fenêtre dit ce que chaque format perd.
- **RG-367** : le `.md` est du Markdown courant : accordéons en titres, cases, puces, gras, italique, barré, code et liens. Couleurs, surlignage et tailles sont perdus. Le `.txt` garde le texte, le retrait et les cases. Le `.json` garde tout.
- **RG-368** : si l'écriture échoue, un message le dit et aucun fichier incomplet ne reste.

### Réglages

- **RG-369** : la taille maximale d'une note se choisit : 1, 5, 10, 50 Mo ou sans limite (par défaut). Un collage qui la dépasse est refusé, avec un message, et la note ne change pas. Baisser la limite ne touche pas aux notes existantes.

## Écran

Maquette validée le 2026-12-30, puis complétée : vue des tâches, lettres avec `Alt`, flèche d'« Aujourd'hui », création à la fin, boutons au survol d'un accordéon. À gauche, toutes les notes. En haut, les notes ouvertes, puis les outils de mise en forme.

```text
┌───────────────┬──────────────────────────────────────────────────────┐
│[+ Nouvelle][«]│ Journal ✕ │ Commandes ✕ │ +             [☑ 3 à faire]│
│[Chercher…    ]│[Aujourd'hui|▾] Normal▾ G I S A▾ ab▾ ⊟ ☑ ☰ {} 🔗  ⌕ ⤓ │
│▌📌 Journal    │ ▾ Mercredi 23 décembre 2026                          │
│ 📌 Commandes  │    La version 1.4.2 est prête.                       │
│   Idées       │    ☐ Vérifier la sauvegarde                          │
│               │       ☑ Base de test                                 │
│               │    ▾ Questions ouvertes                              │
│               │       • Qui prévient le support ?                    │
│ 🗑 Corbeille   │ ▸ Mardi 22 décembre 2026                    12 lignes│
│               ├──────────────────────────────────────────────────────┤
│               │ ✓ Enregistré                          588 caractères │
└───────────────┴──────────────────────────────────────────────────────┘
```

Vue des tâches :

```text
│ Tâches de « Journal »      [À faire][Toutes][Retour à la note (Échap)] │
│ Mercredi 23 décembre 2026                                              │
│   ☐ Vérifier la sauvegarde                                             │
│ Lundi 21 décembre 2026                                                 │
│   ☐ Renouveler le certificat de démo                                   │
```

| Bouton | Raccourci | Bouton | Raccourci |
|---|---|---|---|
| Aujourd'hui, et sa flèche | `Alt` + `J`, `Alt` + `Maj` + `J` | Tâche | `Alt` + `T` |
| Taille (menu) | `Alt` + `M` | Puce | `Alt` + `P` |
| Gras | `Alt` + `B` | Bloc de code, et son menu | `Alt` + `E`, `Alt` + `Maj` + `E` |
| Italique | `Alt` + `I` | Lien | `Alt` + `K` |
| Barré | `Alt` + `D` | Chercher | `Alt` + `F` |
| Couleur, et son menu | `Alt` + `L`, `Alt` + `Maj` + `L` | Exporter | `Alt` + `S` |
| Surlignage, et son menu | `Alt` + `H`, `Alt` + `Maj` + `H` | Tâches restantes | `Alt` + `R` |
| Accordéon | `Alt` + `O` | Nouvelle note | `Alt` + `N` |

Au survol d'un titre d'accordéon :

```text
│ ▸ Lundi 21 décembre 2026                           6 lignes   ↑  ↓  🗑 │
```

| État | Ce que je vois |
|---|---|
| Aucune note | « Crée une note, ou clique sur Aujourd'hui. » Ce bouton crée alors la note « Journal » |
| Note vide | « Écris ici. Tape `[] ` pour une tâche, `> ` pour un accordéon. » |
| Aucun onglet ouvert | La liste des notes, et une phrase qui invite à en ouvrir une |
| Ouverture d'une grosse note | « Ouverture… », le reste de l'appli reste utilisable |
| Vue des tâches vide | « Aucune tâche à faire dans cette note. » |
| Recherche sans résultat | « Aucune note ne contient ce texte. » |

| Réglage | Choix | Par défaut |
|---|---|---|
| Taille maximale d'une note | 1, 5, 10, 50 Mo, sans limite | Sans limite |
| Touche des raccourcis | `Alt`, `Ctrl`, désactivés | `Alt` |
| Déplacer avec `↑` et `↓` | `Alt`, `Ctrl`, désactivé | `Alt` |
| Mettre en forme en tapant du Markdown | Oui, non | Oui |
| Garder la corbeille | 7, 30, 90 jours, toujours | 30 jours |
| Emplacement des notes | Nombre, taille, « Ouvrir le dossier » | |

## Données

| Donnée | En mémoire | Sur le disque, en clair |
|---|---|---|
| Notes ouvertes | Dans la limite de RG-353 | `session/notes/` |
| Autres notes | Seulement leur ligne dans la liste | `session/notes/` |
| Historique d'annulation | Tant que l'onglet est ouvert | Jamais |
| Notes supprimées | Non | `session/notes/trash/` |
| Onglets, position, panneau | Oui | `session/notes/index.json`, refait à partir des notes s'il manque |

- Au sens de RG-28, tout le contenu des notes est déclaré gardé. Il est en clair : la protection du dossier revient à l'utilisateur.
- Les fichiers portent un numéro. Le nom de la note est écrit à l'intérieur.
- Le journal ne note que les échecs et les traitements de plus d'une seconde, sans nom ni texte (RG-43).
- La désinstallation demande déjà s'il faut supprimer le contenu gardé (RG-47). Son message doit citer les notes.

### Du fichier à l'écran

```text
session/notes/12.note  ──lecture──▶  note en mémoire  ──▶  texte mis en forme, modifiable
   Markdown étendu     ◀──écriture──                        (jamais les marques)
```

L'écran n'est pas un aperçu du Markdown : j'écris directement dans le texte mis en forme. Le Markdown étendu n'est que la façon de l'enregistrer.

### Format d'une note

Quatre formats comparés :

| Format | Lisible sans l'appli | Garde tout | Maintenance |
|---|---|---|---|
| JSON | Difficile : chaque mot mis en forme est coupé en morceaux | Oui | La plus simple : la lecture et l'écriture existent déjà |
| Markdown seul | Très bien | Non : ni couleur, ni surlignage, ni taille, ni accordéon | Moyenne : beaucoup de cas particuliers |
| HTML | Moyen | Oui | La plus lourde : il faudrait lire du HTML quelconque |
| **Markdown et quelques balises** | Bien | Oui | Moyenne : une centaine de lignes dans l'essai, à nous, donc à tester sérieusement |

**Choix : Markdown et quelques balises**, avec un numéro de version. Il peut changer après les premiers essais : la lecture et l'écriture tiennent donc dans un seul fichier de code, et RG-381 couvre le passage d'une version à l'autre. Les mots du format sont en anglais, comme le code. Exemple :

`````text
ngblays-note: 1
name: Journal
---
<details open date=2026-12-23><summary><c:blue>Mercredi 23</c> décembre 2026</summary>
La version **1.4.2** est prête, livraison <m:yellow>jeudi matin</m>.
Voir C:\temp\notes, sauver_base.sh et [le suivi](https://exemple.test/suivi).
- [ ] Vérifier la sauvegarde
  - [x] Base de test
```java
return charger(cle, 600);
```
</details>
`````

- **Échappement :** un `\` devant un caractère annule son sens. Il n'est ajouté que si le caractère serait mal relu : `sauver_base.sh`, `C:\temp`, `~/dossier`, `a < b` et `[INFO]` restent intacts, `2 * 3` devient `2 \* 3`.
- **Blocs de code :** le code est écrit tel quel, sans échappement. S'il contient lui-même une ligne de ` ``` `, le bloc est entouré de quatre accents graves ou plus, comme en Markdown.
- **Différences avec le Markdown courant :** chaque ligne du fichier est une ligne de la note, et les balises de couleur, de surlignage et de taille sont propres à l'appli. Un autre outil lit le fichier comme du texte. L'export `.md` sert pour le reste.
- **Extension :** `.note`, pour ne pas le confondre avec un export.

## Erreurs et limites

| Cas | Comportement |
|---|---|
| Disque plein ou dossier non modifiable | « Non enregistré », note gardée en mémoire (RG-357, RG-41) |
| Fichier abîmé ou d'une version plus récente | Signalé, non modifié (RG-359) |
| Fichier changé hors de l'appli | Choix proposé (RG-358) |
| Collage trop gros | Refusé, avec la limite et où la changer (RG-369) |
| Ligne unique de plus de 10 Ko | Mise en page par tranches. À prouver à la livraison 1, voir ci-dessous |
| Police grasse de Windows absente | Le gras s'affiche en police normale et reste enregistré |

## Performance

Le budget de [projet.md](../projet.md) s'applique, et une frappe reste sous 16 ms, soit une image.

**Essai du 2026-12-29**, avec un éditeur jetable sous Linux, dans Docker. Il ne met en page que les lignes visibles. À confirmer sous Windows.

| Texte de la note | Ouverture | Frappe | `Entrée`, au pire | Défilement, au pire | RAM de l'essai |
|---|---|---|---|---|---|
| 10 Ko | 4 ms | 0,4 ms | 0,7 ms | 0,6 ms | 6 Mo |
| 1 Mo | 4 ms | 0,4 ms | 0,8 ms | 1,5 ms | 10 Mo |
| 5 Mo | 7 ms | 0,4 ms | 1,8 ms | 1,1 ms | 24 Mo |
| 20 Mo | 9 ms | 0,4 ms | 5 ms | 4 ms | 77 Mo |
| 50 Mo | 13 ms | 0,4 ms | 14 ms | 4 ms | 183 Mo |

- L'ouverture ne compte pas la lecture du fichier : 10 ms à 1 Mo, 46 ms à 5 Mo, 0,5 s à 50 Mo.
- Sélection à la souris sur quatre lignes de types et de niveaux différents, puis gras et remplacement : réussi.
- Format, essai du 2026-12-30 avec les liens, les dates et l'échappement ci-dessus : 300 000 notes tirées au hasard, pleines de caractères pièges, relues à l'identique, y compris avec les fins de ligne de Windows. 300 000 fichiers abîmés au hasard : aucun plantage. Le fichier fait environ 1,2 fois la taille du texte.
- Coloriseur : un million de lignes au hasard, en cinq langages et en texte brut, aucun caractère perdu.
- **Point faible :** une ligne unique très longue, comme un JSON sans retour à la ligne. Une frappe prend 7 ms à 10 Ko, 31 ms à 50 Ko et 164 ms à 250 Ko. D'où la mise en page par tranches, pas encore essayée. Si elle échoue, ces lignes s'ouvriront en lecture seule, comme dans le JWT (RG-125).
- **Pas essayé :** la touche `Alt` seule sous Windows, qui peut ouvrir le menu système de la fenêtre (à prouver à la livraison 2), l'annulation, les accents saisis en deux touches, la copie d'une grosse note au moment de l'enregistrer.

**Coloration du code**, avec du Java :

| | Coloriseur maison | Bibliothèque `syntect` |
|---|---|---|
| Colorer 16 Ko | 0,05 ms | 18 ms |
| Colorer 247 Ko | 0,8 ms | 220 ms |
| RAM en plus | Négligeable | 8,5 Mo |
| Exe en plus | Négligeable | 2,1 Mo |
| Langages demandés | Les cinq, écrits à la main | Les cinq, et beaucoup d'autres. Pas TypeScript |
| Précision | Mots-clés, textes, nombres, commentaires et clés | Fine |
| Développement | Environ 45 lignes dans l'essai, puis une liste de mots par langage proche | Peu de code, mais une dépendance à suivre |

**Choix : le coloriseur maison.** Difficulté faible, et rien à payer en RAM.

Le Markdown ne colore rien lui-même : il retient seulement le nom du langage, et chaque lecteur apporte son coloriseur, comme `syntect`. Le nôtre a une seule mécanique, commune à tous les langages. Un langage de plus demande une liste de mots, son signe de commentaire et un test, donc quelques lignes s'il ressemble à un langage déjà géré. XML ou HTML demanderaient un vrai ajout.

Limites connues : certaines formes rares sont mal colorées, comme les expressions régulières de JavaScript ou les textes sur plusieurs lignes en Shell.

## Dépendances prévues

Aucune nouvelle. `serde_json` sert à l'index et à l'export, `rfd` au choix de l'emplacement. La police grasse est lue dans Windows, comme Segoe UI (ADR 0005).

## Critères d'acceptation

**Automatiques, dans `make check`**

- [x] Sélection à la souris de la première à la dernière ligne, à travers tous les types et trois niveaux. Mot, ligne et tout (RG-323, RG-324).
- [x] Mille modifications au hasard, toutes annulées puis rétablies : note identique à chaque bout (RG-325). Historique borné (RG-326).
- [x] Copie d'une sélection mixte vers du texte, puis dans une note. Collage de texte qui ressemble à des tâches, puis dans un bloc de code (RG-327, RG-328).
- [x] Chaque mise en forme sur un mot, au milieu d'un mot, sur plusieurs lignes et sans sélection, dans chaque type de ligne (RG-329, RG-330). Boutons et raccourcis (RG-332).
- [x] Chaque marque Markdown tapée, puis annulée. Les exemples de RG-391, un bloc de code et un collage : rien n'est converti (RG-390, RG-391).
- [x] `\` devant chaque marque, puis dans `C:\temp`. Réglage désactivé : rien n'est converti (RG-394, RG-395). Coller en texte brut un contenu mis en forme, au clavier et au clic droit (RG-393).
- [x] Contraste de chaque couleur et de chaque surlignage dans les deux thèmes (RG-331).
- [x] Imbrication de chaque type dans chaque autre, dix niveaux, puis un onzième refusé (RG-333). `Tab`, `Maj` + `Tab` et `Entrée` dans chaque type (RG-334, RG-335). Raccourcis de début de ligne, puis annulation (RG-336).
- [x] Chaque menu au clavier : ouvrir, parcourir, choisir, fermer. Curseur et sélection identiques avant et après (RG-389). Dernier choix refait, retenu à la fermeture, puis enlevé (RG-387, RG-388).
- [x] Clic au bord de la zone de la flèche, de la case et de chaque bouton de la barre : l'action a lieu. Juste à côté, elle n'a pas lieu (RG-392).
- [x] Accordéon replié : nombre de lignes, copie, suppression, effacement au bord (RG-337, RG-338). Tâche cochée puis décochée : mise en forme retrouvée (RG-339).
- [x] « Accordéon » depuis une ligne vide, un texte, un titre ouvert et un titre replié (RG-382). Clic sous la note, qui finit par un accordéon replié, puis deux fois de suite : une seule ligne vide (RG-383).
- [x] Monter, descendre et supprimer, au bouton puis au clavier, à chaque rang, replié ou non, puis annulation (RG-384, RG-385, RG-386). Trois déplacements de suite, au clavier puis au bouton sans bouger la souris : c'est toujours le même élément, encadré et visible (RG-396).
- [x] « Aujourd'hui » deux fois, avec un titre renommé, puis après minuit, horloge remplacée (RG-340, RG-341). Hier, demain et une date, dans le bon ordre (RG-380).
- [x] Vue des tâches : nombre, ordre, accordéon replié, sous-tâche d'une tâche cochée, « Toutes », vide (RG-373, RG-374). Clic, `Échap`, case cochée puis annulée (RG-375, RG-376).
- [x] Chaque raccourci avec `Alt`, avec et sans attente. `Ctrl` avec les mêmes lettres ne fait rien (RG-370, RG-371). `Alt Gr`, `Alt` + chiffres et perte de la fenêtre : rien ne s'affiche ni ne se déclenche (RG-372). Chaque choix de touche, désactivé compris (RG-397, RG-398).
- [x] Chaque langage, avec un exemple correct et un exemple coupé n'importe où : aucun caractère perdu (RG-342, RG-343). Bloc de 20, puis 21 lignes (RG-344). Agrandir, modifier, réduire (RG-345). Copie exacte (RG-346). Ligne longue (RG-347).
- [x] Langage inconnu gardé, code et fichier inchangés par la coloration (RG-378, RG-379).
- [x] Adresse reconnue, lien sur un mot, clic, puis sélection sans copie (RG-348, RG-349).
- [x] Ordre de la liste, panneau masqué, onglets ouverts, déplacés et fermés (RG-350, RG-351). Créer, renommer, dupliquer, épingler (RG-352). Plus de 20 Mo ouverts : la plus ancienne est libérée, puis relue (RG-353).
- [x] Fermer et rouvrir avec chacun des réglages « À la fermeture » des autres outils : les notes sont là, au même endroit (RG-354, RG-355).
- [x] Délai d'enregistrement en dessous et au-dessus de 5 Mo (RG-356). Arrêt brutal pendant l'écriture, puis disque plein (RG-357). Fichier changé dehors, avec les deux réponses (RG-358). Fichier abîmé et balise inconnue (RG-359).
- [x] Notes au hasard, pleines de caractères du format, écrites puis relues à l'identique. Même contrôle avec les fins de ligne de Windows (RG-377). Note d'un format plus ancien (RG-381).
- [x] Lecture, enregistrement, recherche et export ralentis exprès : l'interface répond (RG-360).
- [x] Supprimer, annuler, restaurer, effacer, vider (RG-361, RG-362). Durée passée, horloge remplacée (RG-363).
- [x] Recherche avec accents et majuscules, dans un accordéon replié, puis dans toutes les notes. La corbeille est ignorée (RG-364, RG-365).
- [x] Les trois formats, pour la note et la sélection (RG-366, RG-367). Écriture impossible (RG-368).
- [x] Chaque limite de taille, juste en dessous et juste au-dessus (RG-369).
- [x] Un texte repère n'est jamais dans `logs/` (RG-43).

**À la main, sous Windows**

- [ ] Une journée de travail avec le journal, puis la reprise le lendemain.
- [x] Coller un log de 5 Mo : la fenêtre reste fluide. RAM avant, pendant et après.
- [x] Accents, `ê` et `ñ` compris, caractères spéciaux et emojis.
- [x] Aspect dans les deux thèmes et les deux langues, à la taille minimale et au clavier.
- [x] `Alt` + `Maj`, puis `Ctrl` + `Maj`, + une lettre, avec deux langues de clavier installées : la langue ne change pas.
- [x] `Alt` maintenue, relâchée, puis `Alt` + `Tab` : la frappe continue normalement. `{ [ | \ @ #` au clavier français.
- [x] Un export `.md` ouvert dans VS Code.

## Découpage

| Livraison | Contenu | Je peux vérifier | Statut |
|---|---|---|---|
| **1** | Une seule note : éditeur, sélection, mise en forme au mot près, au bouton ou en tapant du Markdown, annulation, coller en texte brut, format et enregistrement (F-64, F-65, F-71, F-81) | Écrire, mettre en forme, fermer, retrouver. Coller 5 Mo | Fait |
| **2** | Accordéons, avec déplacement et suppression, tâches, puces, « Aujourd'hui » et sa flèche, vue des tâches, raccourcis et leurs réglages, blocs de texte brut et « Agrandir » (F-66, F-67, F-76, F-79, F-80, F-68 sans couleurs) | Tenir mon journal | Fait |
| **3** | Liste des notes, onglets, épingles, corbeille (F-70, F-72) | Travailler avec plusieurs notes, fermer, reprendre | Fait |
| **4** | Coloration du code, liens, recherche, export, réglages (F-68, F-69, F-73, F-74, F-75) | Coller du code, retrouver une note, exporter | Fait |

## Hors périmètre

- Images et tableaux
- Aperçu Markdown à côté du texte, ou affichage du source dans l'appli
- Synchronisation, partage, rappels
- Exécuter ou vérifier du code
- Chiffrer les notes

## Décisions prises

| Sujet | Décision |
|---|---|
| Emplacement | `session/notes/`, à côté de l'exe. Pas d'autre dossier, sauf pour un export |
| Mise en forme | Au mot près, titres et tâches compris |
| Imbrication | Tout dans tout |
| Liens | Dans la première version |
| Images et tableaux | Jamais prévus |
| Notes | Liste à gauche, onglets en haut, épingles et reprise comme dans le JWT |
| Contenu gardé | En clair, jamais effacé par les réglages de fermeture |
| Taille maximale | Réglable, sans limite par défaut |
| Maquette | Validée le 2026-12-30 |
| Format | Markdown et quelques balises, extension `.note`. À revoir après les premiers essais si besoin |
| Coloration | Coloriseur maison : Java, JavaScript, Shell, JSON et YAML |
| Clic sur un lien | Il le copie, sans ouvrir le navigateur |
| Raccourcis | Tous sur `Alt` par défaut, réglables et désactivables, affichés quand la touche est maintenue. `Ctrl` reste libre, sauf pour les gestes habituels d'un texte |
| Menus | Un raccourci refait le dernier choix, un autre ouvre le menu, utilisable au clavier |
| Accordéons | Titre libre. Seuls « Aujourd'hui » et sa flèche en créent avec une date, dans la même livraison |
| Tâches | Une vue par note, avec un clic pour aller à l'emplacement |
| Nom dans le code | `notepad`, dans `tools/notepad/`. « Bloc-notes » reste le nom affiché en français |

## Questions ouvertes

| N° | Question | Proposition |
|---|---|---|
| **Q6** | Faut-il aussi `Maj` et `Tab` comme touche des raccourcis (RG-397) ? | Non. `Maj` + `J` tape un J majuscule : plus aucune majuscule ne serait possible pour ces lettres, et les menus utilisent déjà `Maj`. `Tab` change le niveau d'une ligne, et taper vite `Tab` puis une lettre lancerait une action par erreur |

## Validation

- [x] J'ai validé la fiche.
