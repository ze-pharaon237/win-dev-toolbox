# evol-0003 : Ansible Vault, état pendant la saisie, vault sans retour à la ligne, et couleurs

**Date :** 2026-12-30
**Concerne :** Ansible Vault. Remplace l'état « Pas à jour » de RG-201, et précise RG-225. Remplace aussi l'affichage du choix de RG-191, et le fait qu'il soit caché avec une liste (RG-228). Remplace enfin le champ de l'étiquette (F-42, RG-193) et précise RG-228 pour les mots de passe.
**Statut :** fait (0.28.0), essayé sous Windows.

## Pourquoi

Pendant que je tape, l'état passe à « Pas à jour », en orange, comme si quelque chose n'allait pas. L'appli attend seulement la fin de la saisie. Et un vault trop large pour son bloc passe à la ligne en escalier : il devient difficile à lire. Rien ne distingue un nom, une valeur et un vault dans un YAML. Enfin, quand « Chiffré » est vide, rien ne montre où est sa zone de texte, sous le nom.

## Ce qui change

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-507** | Pendant la saisie et le calcul qui la suit, l'état est « Saisie en cours… » (« Typing… » en anglais), dans une couleur neutre. Au-delà d'une seconde de calcul, il devient « Calcul en cours… » |
| **RG-508** | « Pas à jour », en orange, est réservé à ce qui demande une action de ma part : nom ou étiquette avec un caractère interdit, vault collé dans « Clair », calcul annulé ou arrêté par une erreur |
| **RG-509** | Dans « Chiffré », une ligne n'est jamais coupée. Si elle dépasse, le champ défile en largeur |
| **RG-510** | La colonne « Chiffré » ne se réduit pas en dessous de la largeur d'un vault, tant que « Clair » garde sa largeur minimale. Si la fenêtre est trop étroite pour les deux, RG-509 s'applique |
| **RG-511** | L'état, « Effacer », le mot de passe et le vault ID sont dans une même barre, au-dessus des deux cartes. Elle a une ligne si tout tient, sinon deux : l'état et « Effacer », puis le mot de passe. Le mot de passe est à gauche, juste après l'état : il bouge quand l'état change de longueur. Un YAML dont toutes les valeurs ont la même étiquette, ou aucune, a aussi son mot de passe en haut. Seules plusieurs étiquettes (RG-209) donnent une ligne chacune, sous l'état |
| **RG-541** | Dans « Chiffré », un YAML est coloré comme un bloc YAML du bloc-notes (RG-343). La première ligne d'un vault, `$ANSIBLE_VAULT;…`, a sa propre couleur, et ses lignes de chiffres sont plus pâles |
| **RG-542** | Dans « Clair », la vue « YAML » a les couleurs d'un bloc YAML. Comme dans RG-506, les couleurs ne changent ni le texte, ni la copie, ni le chiffrement, et la frappe ne les attend jamais. Un vault seul déchiffré a les mêmes couleurs si son texte est un YAML. Un simple mot de passe reste sans couleur |
| **RG-546** | Dans la vue en liste, les noms ont une couleur et les valeurs une autre, toujours les mêmes. Une valeur ouverte sous la liste garde la couleur des valeurs |
| **RG-547** | « Vault brut » et « Valeur YAML » deviennent un seul bouton, avec les autres boutons de « Chiffré ». Il montre la forme actuelle, et un clic passe à l'autre. Il est grisé quand le YAML contient plusieurs valeurs, ou si le vault est illisible |
| **RG-548** | « Chiffré » a des numéros de ligne, même vide, comme « Clair » (RG-155). Un trait sépare la ligne du nom du texte |
| **RG-549** | Le vault ID n'a plus de champ. C'est celui écrit dans la première ligne du vault, et il se change là, comme dans un YAML de plusieurs valeurs. Il s'affiche après le mot de passe, seulement s'il existe. Un vault créé ici n'en a pas. Modifier le texte ou le mot de passe le garde. S'il contient un caractère interdit (RG-194), le message est sous « Chiffré » |
| **RG-550** | Si un vault en version 1.1 a un vault ID, « Vault ID ignoré en 1.1 » s'affiche en orange après l'état : Ansible ne le lit qu'en 1.2. L'explication est au survol. L'appli ne change pas la version toute seule |

Un vault YAML a 90 caractères par ligne avec son retrait, soit environ 700 px. La fenêtre peut descendre à 900 px : le défilement en largeur reste donc nécessaire.

« Chiffré » reste à gauche et « Clair » à droite.

```text
Fenêtre large
┌──────────────────────────────────────────────────────────────────────────┐
│ ✔ Déchiffré  Mot de passe [••••••••] [👁]  Vault ID : dev      [Effacer] │
└──────────────────────────────────────────────────────────────────────────┘
┌───────────────────────────────────────────┐ ┌─────────────────────────────┐
│ Chiffré   [⇄ Valeur YAML][Coll][Cop][Cad] │ │ Clair      [Coll][Cop][Cad] │
├───────────────────────────────────────────┤ ├─────────────────────────────┤
│ Nom [test                               ] │ │ 1  utilisateur: test        │
├───────────────────────────────────────────┤ │ 2  mot: faux                │
│ 1  test: !vault |                         │ │                             │
│ 2            $ANSIBLE_VAULT;1.2;AES256;dev│ │                             │
│ 3            7741dee627a0339338a796dea031…│ │                             │
└───────────────────────────────────────────┘ └─────────────────────────────┘

Fenêtre étroite
┌──────────────────────────────────────────────────────┐
│ ✔ Déchiffré                                [Effacer] │
│ Mot de passe [••••••••] [👁]  Vault ID : dev         │
└──────────────────────────────────────────────────────┘
```

## Critères d'acceptation

- [x] Chaque état pendant la frappe, un calcul ralenti exprès, une annulation, puis chaque blocage de RG-508 (RG-507, RG-508).
- [x] Vault brut et valeur YAML dans une fenêtre large : aucun défilement en largeur (RG-510). À 900 px : défilement, et aucune ligne coupée (RG-509).
- [x] Même contrôle en lecture seule, au-delà de 250 Ko (RG-509).
- [x] Une ligne très longue, dans un YAML entier, se lit jusqu'au bout. Sélectionner au-delà du bord fait défiler (RG-509).
- [x] Une largeur retenue plus petite que la nouvelle limite est corrigée à l'ouverture (RG-510).
- [x] À la main : essai avec un vault seul, puis un YAML de plusieurs valeurs (RG-511).
- [x] Couleurs d'un vault brut, d'une valeur YAML et d'un YAML entier, modifiables puis en lecture seule. Texte copié et vault produit identiques à ceux d'avant (RG-541, RG-542).
- [x] Contraste des couleurs dans les deux thèmes (RG-40).
- [x] La barre a une ligne dans une fenêtre large et deux à 900 px, avec le mot de passe à gauche (RG-511).
- [x] YAML d'une seule étiquette, sans étiquette, puis de plusieurs : place des mots de passe, et aucun « sans vault ID » quand il est seul (RG-511, RG-549).
- [x] Étiquette changée dans « Chiffré », gardée après une modification du texte, puis interdite (RG-549).
- [x] Étiquette en 1.1, puis en 1.2, dans un vault seul et dans un YAML : avertissement seulement en 1.1 (RG-550).
- [x] Le bouton de forme change le vault dans les deux sens. Grisé avec un YAML de plusieurs valeurs, puis avec un vault illisible (RG-547).
- [x] « Chiffré » vide : le numéro 1 est visible, sous le trait (RG-548).

## Livraisons

Comme pour l'evol-0002 : le visuel d'abord, pour l'essayer vite.

| Livraison | Contenu | Statut |
|---|---|---|
| **1** | Le visuel seulement : la barre, le bouton de forme, les numéros de ligne, les couleurs, la largeur de « Chiffré » et son défilement | Fait, essayé sous Windows |
| **2** | Une fois le visuel validé : les états de RG-507 et RG-508, la lecture seule, les gros textes, les cas particuliers, le reste des tests, et le code remis au propre. S'y ajoutent mes retours sur le visuel : place du mot de passe, et vault ID sans champ (RG-511, RG-549) | Fait, essayé sous Windows |

## Conséquences

- « Copier » reste désactivé tant que le vault ne correspond pas à la saisie (RG-186, RG-221) : seul le nom de l'état change.
- Le défilement en largeur s'ajoute au champ de texte commun, comme une option. Les autres champs ne changent pas.
- Une couleur s'ajoute aux deux thèmes, pour la première ligne d'un vault.
- Dans la liste, la valeur ouverte est marquée comme dans les autres listes de l'appli : un trait à gauche, sans fond bleu, qui rendrait les couleurs illisibles.
- Aucune nouvelle dépendance.
