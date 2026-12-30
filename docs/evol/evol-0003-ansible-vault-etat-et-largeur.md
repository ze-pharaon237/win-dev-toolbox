# evol-0003 : Ansible Vault, état pendant la saisie, vault sans retour à la ligne, et couleurs

**Date :** 2026-12-30
**Concerne :** Ansible Vault. Remplace l'état « Pas à jour » de RG-201, et précise RG-225.
**Statut :** proposé. À faire après l'[evol-0002](evol-0002-jwt-disposition-et-couleurs.md), qui rend communes les couleurs du bloc-notes.

## Pourquoi

Pendant que je tape, l'état passe à « Pas à jour », en orange, comme si quelque chose n'allait pas. L'appli attend seulement la fin de la saisie. Et un vault trop large pour son bloc passe à la ligne en escalier : il devient difficile à lire. Enfin, rien ne distingue un nom, une valeur et un vault dans un YAML.

## Ce qui change

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-507** | Pendant la saisie et le calcul qui la suit, l'état est « Saisie en cours… », dans une couleur neutre. Au-delà d'une seconde de calcul, il devient « Calcul en cours… » |
| **RG-508** | « Pas à jour », en orange, est réservé à ce qui demande une action de ma part : nom ou étiquette avec un caractère interdit, vault collé dans « Clair », calcul annulé ou arrêté par une erreur |
| **RG-509** | Dans « Chiffré », une ligne n'est jamais coupée. Si elle dépasse, le champ défile en largeur |
| **RG-510** | La colonne « Chiffré » ne se réduit pas en dessous de la largeur d'un vault, tant que « Clair » garde sa largeur minimale. Si la fenêtre est trop étroite pour les deux, RG-509 s'applique |
| **RG-511** | L'état, « Effacer », le mot de passe et le vault ID sont dans une même barre, au-dessus des deux cartes |
| **RG-541** | Dans « Chiffré », un YAML est coloré comme un bloc YAML du bloc-notes (RG-343). La première ligne d'un vault, `$ANSIBLE_VAULT;…`, a sa propre couleur, et ses lignes de chiffres sont plus pâles |
| **RG-542** | Dans « Clair », la vue « YAML » a les couleurs d'un bloc YAML. Comme dans RG-506, les couleurs ne changent ni le texte, ni la copie, ni le chiffrement, et la frappe ne les attend jamais. Un vault seul déchiffré a les mêmes couleurs si son texte est un YAML. Un simple mot de passe reste sans couleur |
| **RG-546** | Dans la vue en liste, les noms ont une couleur et les valeurs une autre, toujours les mêmes. Une valeur ouverte sous la liste garde la couleur des valeurs |

Un vault YAML a 90 caractères par ligne avec son retrait, soit environ 700 px. La fenêtre peut descendre à 900 px : le défilement en largeur reste donc nécessaire.

« Chiffré » reste à gauche et « Clair » à droite.

## Critères d'acceptation

- [ ] Chaque état pendant la frappe, un calcul ralenti exprès, une annulation, puis chaque blocage de RG-508 (RG-507, RG-508).
- [ ] Vault brut et valeur YAML dans une fenêtre large : aucun défilement en largeur (RG-510). À 900 px : défilement, et aucune ligne coupée (RG-509).
- [ ] Même contrôle en lecture seule, au-delà de 250 Ko (RG-509).
- [ ] Une ligne très longue, dans un YAML entier, se lit jusqu'au bout. Sélectionner au-delà du bord fait défiler (RG-509).
- [ ] Une largeur retenue plus petite que la nouvelle limite est corrigée à l'ouverture (RG-510).
- [ ] À la main : essai avec un vault seul, puis un YAML de plusieurs valeurs (RG-511).
- [ ] Couleurs d'un vault brut, d'une valeur YAML et d'un YAML entier, modifiables puis en lecture seule. Texte copié et vault produit identiques à ceux d'avant (RG-541, RG-542).
- [ ] Contraste des couleurs dans les deux thèmes (RG-40).

## Conséquences

- « Copier » reste désactivé tant que le vault ne correspond pas à la saisie (RG-186, RG-221) : seul le nom de l'état change.
- Le défilement en largeur s'ajoute au champ de texte commun, comme une option. Les autres champs ne changent pas.
