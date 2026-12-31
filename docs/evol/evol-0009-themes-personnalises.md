# evol-0009 : thèmes personnalisés et nouveau thème sombre

**Date :** 2026-12-31
**Concerne :** les fondations (F-08, F-18), la rubrique Apparence et les réglages de chaque outil. Précise RG-38 à RG-40. Remplace « Thèmes ajoutés par fichier » de F-18 : un thème se crée dans l'appli.
**Statut :** fait (0.34.0), validé le 2026-12-31 et essayé sous Windows. Reste à voir : le message à la fin d'un export.

## Pourquoi

Le thème sombre est un peu bleuté et pas assez proche du noir. Et chacun doit pouvoir choisir ses couleurs, sans modifier le code.

## Le thème sombre

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-594** | Un troisième thème natif, « Sombre 2 », vient de mon thème personnalisé : le même que Sombre, en plus proche du noir. Sombre ne change pas. Pour respecter RG-40, le texte sur accent est blanc (`#ffffff`), et les trois parties du token du JWT ont les couleurs de Sombre |

## Choisir et gérer un thème

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-595** | Il y a deux sortes de thèmes. Les thèmes natifs, Clair, Sombre et Sombre 2, ne se modifient pas et ne se suppriment pas. Les thèmes personnalisés sont les miens. Un thème personnalisé est désigné par le nom de son fichier, jamais par son nom affiché : deux thèmes du même nom restent distincts. Le nom du fichier est au survol |
| **RG-596** | Apparence montre les thèmes natifs, puis les personnalisés par ordre alphabétique, puis « + ». Au-dessus de la liste : « Importer », « Exporter » et « Actualiser ». Une icône distingue les deux sortes de thèmes : un soleil ou une lune pour un natif, une palette pour un personnalisé |
| **RG-597** | « + » demande un nom, copie le thème actif, natif ou non, et active la copie. Un nom est obligatoire, et doit être différent de ceux de la liste, thèmes natifs compris. Le fichier prend ce nom, suivi d'un numéro s'il existe déjà |
| **RG-598** | Un clic sur un thème l'active tout de suite. Un thème personnalisé est un seul bouton avec un menu, comme dans le bloc-notes (RG-588) : « Renommer » et « Supprimer ». Il n'y a pas de « Modifier » : les couleurs du thème actif sont déjà affichées (RG-601). « Renommer » ne change que le nom affiché : le fichier garde le sien, qui désigne le thème (RG-595) |
| **RG-599** | « Supprimer » demande une confirmation. Il est grisé sur le thème actif, et le survol dit pourquoi : il faut d'abord en choisir un autre |
| **RG-600** | « Exporter » enregistre le thème actif dans un fichier `.toml`, à l'endroit que je choisis. Il est grisé pour un thème natif. Le fichier contient toutes les couleurs, dans le même format que les thèmes natifs : il peut donc le devenir sans être réécrit. Pour être compris sans l'appli, il est commenté dans la langue de l'appli : la rubrique des Réglages au-dessus de chaque section, puis le nom et le rôle de chaque couleur sur sa ligne. Un message en bas à droite, qui s'efface tout seul, annonce la fin de l'export avec le nom du fichier |

## Importer un thème

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-612** | « Importer » ouvre un fichier `.toml` que je choisis et le contrôle en entier avant de créer quoi que ce soit. À la moindre erreur, rien n'est importé : format TOML invalide, version différente (RG-615), base inconnue, clé inconnue, en double ou absente, couleur qui n'est pas `#rrggbb`, fichier trop gros pour être un thème |
| **RG-613** | L'échec est expliqué par un message, avec la ligne de l'erreur quand elle existe. Une clé absente n'a pas de ligne : le message donne son nom. Le contenu du fichier n'est jamais cité, ni à l'écran ni dans le journal : une clé inconnue est désignée par sa ligne |
| **RG-614** | Si le fichier est valide, l'appli demande le nom, comme pour « + », avec celui du fichier déjà écrit. S'il est déjà pris, il faut le changer : un thème existant n'est jamais remplacé. Le thème importé devient actif. Le fichier d'origine n'est pas modifié |
| **RG-615** | Un thème porte la version de son format, le champ `schema` déjà présent dans les thèmes natifs. Elle augmente chaque fois qu'une couleur est ajoutée, retirée ou renommée. À l'import, elle est contrôlée en premier. Plus ancienne que celle de l'appli : « version obsolète ». Plus récente : « version incompatible, l'appli doit être mise à jour ». Les deux numéros sont donnés, et le reste du fichier n'est pas contrôlé |

## Modifier les couleurs

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-601** | Les couleurs sont affichées tant qu'un thème personnalisé est actif. Avec un thème natif, les Réglages gardent leur aspect actuel |
| **RG-602** | Apparence montre alors les couleurs générales et la coloration du code. Une ligne indique que les couleurs propres à un outil sont dans sa rubrique |
| **RG-603** | La rubrique de chaque outil a un bloc de plus, avec ses propres couleurs. Un outil sans couleur propre n'a pas ce bloc |
| **RG-604** | Une ligne par couleur : son nom, à quoi elle sert, son code `#rrggbb`, qui peut être saisi ou copié, un carré qui ouvre le choix de la couleur, et une icône d'horloge qui ouvre son historique (RG-606) |
| **RG-605** | Une couleur s'applique à toute l'appli pendant que je la choisis. Elle est enregistrée dès que je la relâche |
| **RG-606** | Chaque couleur de chaque thème a son historique : ses valeurs depuis l'ouverture de l'appli, celle de départ comprise, la plus récente en haut. Une valeur y entre quand la couleur est enregistrée, pas pendant que je la choisis. Un clic sur une valeur la remet. Une valeur déjà présente remonte en haut, sans doublon. Il garde 30 valeurs, puis la plus ancienne disparaît. Il reste en mémoire : fermer l'appli l'efface |
| **RG-607** | Si un texte se lit mal sur son fond (contraste inférieur à 4,5, comme RG-40), un avertissement s'affiche sous la ligne de ce texte, avec les noms des fonds concernés. Seuls comptent les fonds où ce texte peut apparaître. Rien n'est bloqué |

```text
Thème                  [Importer] [Exporter] [Actualiser]
[☀ Clair] [☾ Sombre] [☾ Sombre 2] [🎨 Nuit ▾] [+]
──────────────────────────────────────────────────────────
  Les couleurs propres à un outil sont dans sa rubrique, à gauche.
Couleurs de « Nuit »
  Fond               #0d0d0d  [■][◷]
  Texte              #2a2a2a  [■][◷]
                     ⚠ Peu lisible sur : Fond   ┌─────────────┐
  Texte secondaire   #a6a6a6  [■][◷]            │ ■ #2a2a2a ✓ │
  …                                             │ ■ #d0d0d0   │
                                                │ ■ #e6e6e6   │
                                                └─────────────┘
```

## Où est chaque couleur

| Rubrique | Couleurs |
|---|---|
| Apparence | Les 12 couleurs générales, et la coloration du code (JWT, Ansible Vault et bloc-notes) |
| JWT | Les trois parties du token |
| Ansible Vault | La première ligne d'un vault |
| Trivy | Les gravités, la version corrigée, son fond, et le surlignage de la recherche |
| Bloc-notes | Les couleurs de texte, les surlignages, le cadre du code et les accordéons |

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-608** | Une couleur propre à un outil n'est utilisée par aucun autre. Trivy reçoit donc trois couleurs à lui, à la place de celles du bloc-notes. Dans Clair et Sombre, rien ne change à l'écran |
| **RG-616** | Les accordéons du bloc-notes ont leurs propres couleurs : un fond, un second fond pour un accordéon dans un autre, et un cadre. Au départ, ce sont celles du fond, de la surface et de la bordure |

## Enregistrement et problèmes

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-609** | Un thème personnalisé est un fichier dans `session/themes/`. Dans ce dossier, une couleur absente prend celle du thème natif de même base : une nouvelle version de l'appli ne casse pas les thèmes existants, et les met à sa version au prochain enregistrement. Une version plus récente que celle de l'appli compte comme illisible (RG-610). L'import est plus strict (RG-612) |
| **RG-610** | Au démarrage ou après « Actualiser », si le thème actif est absent ou illisible, l'appli prend le thème de Windows, clair ou sombre, et l'annonce dans le bandeau. Un fichier illisible n'est ni proposé dans la liste, ni modifié, ni supprimé : son nom est donné sous la liste |
| **RG-611** | Si le dossier de l'appli n'est pas modifiable (RG-41), « + » et « Importer » sont grisés. Le nom d'un thème n'est jamais écrit dans le journal |
| **RG-617** | « Actualiser » relit les fichiers du dossier : un fichier ajouté apparaît, un fichier modifié à la main s'applique tout de suite, un fichier retiré disparaît. L'historique des couleurs reste |

## Hors périmètre

- Garder l'historique des couleurs après la fermeture de l'appli.
- Changer les polices, les tailles ou les espacements.

## Critères d'acceptation

- [x] Contraste de Sombre 2 (RG-40, RG-582, RG-594).
- [x] Deux thèmes du même nom affiché : chacun s'active et se modifie sans toucher à l'autre (RG-595).
- [x] Fichier ajouté, modifié, abîmé puis retiré à la main : « Actualiser » en tient compte (RG-610, RG-617).
- [x] Accordéons imbriqués avec leurs deux fonds. Sans changement, le même aspect qu'avant (RG-616).
- [x] Créer un thème depuis Clair, Sombre et un thème personnalisé : mêmes couleurs que l'original, qui ne change pas ensuite (RG-595, RG-597).
- [x] Nom vide, déjà pris, ou celui d'un thème natif : refusé avec une explication (RG-597).
- [x] Le thème actif ne peut pas être supprimé. Un autre l'est après confirmation (RG-599).
- [x] Un thème exporté est accepté à la place d'un thème natif, sans modification (RG-600).
- [x] Un thème exporté puis importé donne les mêmes couleurs (RG-600, RG-612).
- [x] Un commentaire sur chaque couleur exportée, dans les deux langues (RG-600).
- [x] Un message annonce la fin d'un export, avec le nom du fichier (RG-600).
- [x] Import refusé pour chaque erreur de RG-612, avec la bonne ligne, sans rien créer ni citer le fichier (RG-612, RG-613).
- [x] Import d'une version plus ancienne, plus récente ou absente : le bon message (RG-615).
- [x] Import avec un nom déjà pris : l'autre thème ne change pas (RG-614).
- [x] Couleurs visibles avec un thème personnalisé, absentes avec Clair et Sombre, dans Apparence et dans les outils (RG-601 à RG-603).
- [x] Historique : valeur remise, sans doublon, 30 valeurs au plus, séparé par couleur et par thème, vide après un redémarrage (RG-606).
- [x] Texte blanc sur fond blanc : avertissement, sans blocage (RG-607).
- [x] Changer un surlignage du bloc-notes ne change pas Trivy, et inversement (RG-608).
- [x] Couleurs retrouvées après un redémarrage (RG-605, RG-609).
- [x] Thème actif supprimé du dossier, abîmé, ou avec une couleur en moins (RG-609, RG-610).
- [x] Aspect dans les deux langues, à la taille minimale et au clavier.
- [x] À la main : mon essai valide Sombre 2.

## Livraisons

Comme pour les évolutions précédentes : le visuel d'abord, pour l'essayer vite.

| Livraison | Contenu | Statut |
|---|---|---|
| **1** | Le visuel : liste des thèmes avec leurs icônes, « + », choix des couleurs dans Apparence et dans chaque outil, avec l'aperçu immédiat et l'historique. Le thème est déjà enregistré et peut être exporté, pour ne pas perdre les couleurs trouvées à l'essai | Fait |
| **2** | Une fois le visuel validé : Sombre 2, importer, renommer, supprimer, avertissement de contraste, thème absent ou illisible, cas particuliers, tests, et code remis au propre | Fait |

## Conséquences

- Un thème exporté par une version plus ancienne de l'appli est refusé à l'import si le format a changé depuis (RG-615). Celui qui est déjà dans l'appli continue de marcher (RG-609).
- Le format reste à la version 1 malgré les couleurs ajoutées pour Trivy : aucun thème n'a encore pu sortir de l'appli.
- Aucune nouvelle dépendance : egui a déjà un sélecteur de couleur, et la fenêtre d'export de Windows est déjà utilisée.
- Les couleurs ne sont plus fixées à la compilation : le code qui les lit change dans tous les outils, mais seul `theme.rs` les manipule encore (RG-39).
- `settings.toml` retient le thème actif. Pour Sombre 2 comme pour un thème personnalisé, il garde aussi sa base : une version plus ancienne de l'appli affiche alors Clair ou Sombre. Le choix Clair ou Sombre d'une version précédente est repris.
- Trivy ajoute trois couleurs aux thèmes natifs, et les accordéons aussi.
