# evol-0023 : des barres du haut plus simples, et une liste de Trivy moins dense

**Date :** 2027-01-01
**Concerne :** le JWT, Ansible Vault, Trivy et le bloc-notes : F-98, nouvelle. Remplace RG-500 et RG-501 pour la barre des états du JWT, RG-547, RG-556, et le trait de RG-548. Précise RG-137, RG-511, RG-516, RG-544, RG-562, RG-570, RG-655 et RG-664.
**Statut :** validé le 2027-01-01. Fait (0.41.0) : livraison 1 essayée le 2027-01-01, livraison 2 le 2027-01-02. Suit l'[evol-0021](evol-0021-composants-de-saisie.md). Maquette essayée, liste de Trivy en groupes espacés. À ma demande, le visuel des barres du haut d'Ansible Vault et de Trivy est fait avec la livraison 1 de l'evol-0021 (RG-719, RG-722, RG-723, RG-728, RG-734 à RG-736).

## Pourquoi

- **JWT :** la barre des états prend une ligne entière pour peu de choses.
- **Ansible Vault :** « Valeur YAML » semble posé là par hasard, et le nom a une ligne et un cadre pour lui seul.
- **Trivy :** la barre du haut aligne huit cadres. Dans la liste, chaque ligne a quatre boutons encadrés, chaque groupe a un fond gris, et la gravité est écrite deux fois : en toutes lettres, puis en nombres. L'ensemble est trop chargé.

## JWT

| N° | Règle ajoutée ou remplacée |
|---|---|
| **F-98** | Des barres du haut plus simples, et moins de traits dans les outils |
| **RG-715** | La barre des états disparaît. Le bouton du panneau, les états, les anciens tokens et « Effacer » sont sur la ligne de titre du token |
| **RG-716** | De gauche à droite : le bouton du panneau, « Token », la signature, la validité, puis les anciens tokens avec leur nombre, les boutons du token, et « Effacer », séparé des autres par un trait. Si la place manque, les états sont coupés par « … », et entiers au survol. Aucun bouton ne disparaît |
| **RG-717** | Pendant l'ouverture d'une page, cette ligne est là, avec « Ouverture… ». Un token agrandi garde ses états, car ils sont sur sa ligne de titre |
| **RG-718** | Dans la signature, tout est sur la ligne de titre : « Signature », « Texte » et « Base64 » en choix groupés (RG-698), et non plus sous le champ, puis à droite l'algorithme, l'œil, « Coller » et « Copier ». Le champ du secret ou de la clé n'a aucun bouton dedans, et prend toute la largeur. Si la place manque, « Texte » et « Base64 » à gauche, et les trois boutons à droite, passent ensemble sur une seconde ligne, sous le titre. Avec une clé, il n'y a pas de « Texte » ni de « Base64 » |
| **RG-738** | Le token a un numéro de ligne, même vide, pour montrer qu'on peut y écrire. Ajouté à ma demande après l'essai du visuel. C'est le seul champ d'une ligne qui en a un : ni le secret, ni un mot de passe, ni un nom |

```text
┌──────────────────────────────────────────────────────────────────────────┐
│ ▯ Token  ✔ Signature valide  ⏱ 48 min    ⟲2▾ Orig Bear Coll Cop Cad ⤢ │ ⌫ │
│ 1  eyJhbGci….eyJzdWIi….c2ln                                              │
└──────────────────────────────────────────────────────────────────────────┘
                 ┌─────────────────────────────────────────────────────────┐
                 │ Signature [Texte|Base64]         HS256 ▾  œil Coll Cop  │
                 │ ▒▒••••▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒ │
                 │ ⚠ Secret court : 4 octets…                              │
                 └─────────────────────────────────────────────────────────┘

Colonne étroite :                  ┌───────────────────────────────────────┐
                                   │ Signature                     HS256 ▾ │
                                   │ [Texte|Base64]           œil Coll Cop │
                                   │ ▒▒••••▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒ │
                                   └───────────────────────────────────────┘
```

## Ansible Vault

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-719** | La barre du haut est une barre de saisie (RG-699) : l'état, le mot de passe avec son œil, le vault ID s'il existe, puis « Effacer ». Le champ du mot de passe prend la place qui reste. |
| **RG-734** | Deux états peuvent être affichés ensemble, comme « Nouveau mot de passe » et « Vault ID ignoré en 1.1 ». Si tout ne tient pas, la barre passe à deux lignes : les états, puis le mot de passe et « Effacer ». Un état n'est coupé par « … » que s'il dépasse une ligne entière. Les messages du mot de passe sont en dessous, dans la barre |
| **RG-735** | Avec plusieurs vault ID, la barre a une ligne pour l'état et « Effacer », puis un champ par vault ID. Ils sont côte à côte, trois par ligne, ou deux dans une fenêtre étroite. Au-delà de trois lignes, ils défilent |
| **RG-736** | Chaque champ contient le vault ID et son nombre de valeurs, le mot de passe, une icône d'état et l'œil. L'icône dit si ce mot de passe ouvre toutes ses valeurs, une partie, aucune, ou s'il manque, avec le détail au survol. Un mot de passe qui n'ouvre rien a aussi son message sous les champs |
| **RG-737** | Avec plusieurs valeurs, « Liste » et « YAML » sont des choix groupés sur la ligne de titre de « Clair » |
| **RG-720** | « Brut » et « YAML » sont des choix groupés, juste après le titre « Chiffré ». Ils sont grisés dans les mêmes cas qu'avant. Remplace RG-547 |
| **RG-721** | Le nom de la valeur est sur la ligne de titre de « Chiffré », après « YAML », et seulement avec lui. Il n'a plus sa ligne ni son trait. Si la place manque, c'est lui qui rétrécit. Ses messages restent sous le vault |

```text
┌──────────────────────────────────────────────────────────────────────────┐
│ ✔ Déchiffré │ clé ••••••••••••                     œil │ Vault ID dev │ ⌫ │
└──────────────────────────────────────────────────────────────────────────┘
┌─────────────────────────────────────────────┐ ┌──────────────────────────┐
│ Chiffré [Brut|YAML] ▒Nom exemple▒ Coll Cop Cad│ │ Clair      Coll Cop Cad  │
│ 1  exemple: !vault |                        │ │ 1  utilisateur: test     │
└─────────────────────────────────────────────┘ └──────────────────────────┘
```

## Trivy

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-722** | La barre du haut est un seul cadre, avec des traits fins entre ses parties : « Fichier… » et « Dossier… », le tag, la recherche, l'espace occupé, puis les trois actions sur la liste. La recherche prend la place qui reste. Les trois actions ont leur texte si tout tient, sinon leur icône seule, avec leur nom au survol. Remplace RG-556 |
| **RG-723** | L'espace occupé n'est en orange que s'il y a quelque chose à signaler, comme aujourd'hui. Seule sa taille est écrite, et « Espace occupé » est au survol |
| **RG-724** | Une ligne commence par l'icône de son état. Le nom de la gravité n'est plus écrit : les nombres le disent déjà, et il reste au survol. Un zéro est un point pâle |
| **RG-725** | Chaque groupe a un fond, sans bordure, et un espace plus grand le sépare des autres. Son titre n'a plus de fond gris, et aucun trait ne sépare ses lignes : elles sont décalées vers la droite. La ligne sous la souris a un fond léger, à la place d'une bordure |
| **RG-726** | Les boutons d'une ligne sont en gris, sans cadre. Ils sont toujours visibles, et plus nets quand la souris est sur la ligne |
| **RG-727** | « Incomplet : 3 bibliothèques » est à droite du nom du fichier, et non plus en dessous, si la place le permet |
| **RG-728** | La barre d'un résultat ouvert suit les mêmes règles : « Retour » n'est plus qu'une flèche, le tag est un texte gris sans cadre, et « Rescanner » et « Mettre à jour » n'ont pas de bordure |

## Bloc-notes et panneau du JWT

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-729** | Le bouton qui masque le panneau de gauche est une fenêtre avec une colonne, à la place de la double flèche. Il ne change pas de place ni de dessin : il a un fond quand le panneau est affiché. Il est le même dans le JWT et le bloc-notes, et son nom est au survol. C'est le seul changement de la barre du bloc-notes, qui reste au-dessus de la liste, sur toute la largeur |

## Livraisons

Chacune commence par le visuel seul, à essayer avant le comportement et les tests.

1. **JWT et Ansible Vault**, avec le bouton du panneau, aussi dans le bloc-notes (RG-715 à RG-721, RG-729, RG-734 à RG-738).
2. **Trivy** (RG-722 à RG-728).

Les choix groupés sont un composant de l'[evol-0021](evol-0021-composants-de-saisie.md) (RG-698), prévu avec les Réglages. Ils sont créés ici s'ils n'existent pas encore.

## Critères d'acceptation

- [x] JWT : tout ce qui était dans la barre des états est sur la ligne du token, panneau ouvert ou masqué (RG-715, RG-716).
- [x] L'état le plus long, avec une expiration, ne recouvre aucun bouton à 900 × 600, dans les deux langues (RG-716).
- [x] Page en cours d'ouverture, puis token agrandi : la ligne est complète (RG-717).
- [x] Signature avec un secret, une clé, une clé résumée, puis un algorithme sans secret. Sur une ligne si la colonne est assez large, sinon sur deux, sans rien couper à 900 × 600 (RG-718).
- [x] Le token a son numéro de ligne, vide ou non, et toutes ses rangées restent visibles (RG-738).
- [x] Ansible Vault : un mot de passe, avec et sans vault ID (RG-719).
- [ ] L'état le plus long, avec l'avertissement de la 1.1 et un message du mot de passe, à 900 × 600 et dans les deux langues (RG-734).
- [x] Deux, trois, puis dix vault ID : mots de passe bons, faux et manquants, chacun avec son icône (RG-735, RG-736).
- [x] « Brut » et « YAML » changent la forme, et sont grisés avec plusieurs valeurs ou un vault illisible. Le nom apparaît et disparaît avec « YAML » (RG-720, RG-721).
- [x] Trivy : les actions de la barre sont toutes en texte, ou toutes en icônes (RG-722).
- [x] Chaque état d'une ligne se reconnaît à son icône, et son nom est au survol et lu par un lecteur d'écran (RG-724).
- [x] Groupe, projet dans un groupe, fichier seul, ligne incomplète et ligne en cours de scan : tout est aligné et lisible, recherche comprise (RG-725 à RG-727).
- [ ] La touche Tab suit l'ordre de l'écran partout (RG-543).
- [ ] À la main : mes vraies listes et mes vrais tokens, dans un thème clair et un thème sombre. **Mon essai décide si l'évolution est gardée.**

## Conséquences

- Le JWT gagne une ligne, environ 50 points de haut, pour le contenu et l'en-tête.
- Aucune action ne disparaît, et aucun fichier ne change de format.
- Les tests qui cherchent la barre des états, « Valeur YAML » ou le nom d'une gravité dans la liste sont à adapter.
- Aucune nouvelle dépendance.
