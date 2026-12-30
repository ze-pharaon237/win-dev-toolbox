# evol-0002 : JWT, token en haut, et couleurs

**Date :** 2026-12-30
**Concerne :** le JWT. Remplace la disposition de l'[ADR 0023](../adr/0023-etats-au-dessus-des-blocs.md) : RG-166, et la partie de RG-165 et RG-168 qui aligne Token et En-tête.
**Statut :** proposé. À faire après l'[evol-0001](evol-0001-blocs-en-cartes.md).

## Pourquoi

Le contenu est ce que je lis et modifie le plus, mais il partage sa colonne avec l'en-tête. Le token, lui, occupe une grande zone presque toujours vide. Et rien ne distingue ses trois parties, ni les clés et les valeurs du JSON.

## Ce qui change

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-501** | De haut en bas : la barre des états, le token sur toute la largeur, puis deux colonnes. À gauche, le contenu. À droite, l'en-tête puis la signature. Le panneau des pages ne bouge pas |
| **RG-502** | Le champ du token montre une ligne quand il est vide, puis grandit avec le texte jusqu'à trois lignes. Au-delà, il défile. Tirer la séparation fixe une autre hauteur, et un double-clic revient à la hauteur automatique |
| **RG-503** | Toutes les séparations se tirent encore, et leurs places sont retenues (RG-138). Le contenu a la plus grande colonne au départ |
| **RG-504** | Dans le token, l'en-tête, le contenu et la signature ont chacun leur couleur, et les points sont plus pâles. Le titre de chaque bloc reprend la couleur de sa partie. Un token à cinq parties (RG-101) ou un texte sans point reste sans couleur |
| **RG-505** | Le JSON de l'en-tête et du contenu est coloré comme un bloc JSON du bloc-notes (RG-343). Un JSON incorrect reste affiché en entier, au pire mal coloré. Un contenu qui n'est pas du JSON n'a pas de couleur |
| **RG-506** | Les couleurs ne changent ni le texte, ni la copie, ni la signature. La frappe ne les attend jamais, comme dans RG-437 |

```text
┌──────────────╥─────────────────────────────────────────────────────────────┐
│ [«] [+ Nouv.]║ ✔ Signature valide  ⏱ 48 min            [Anciens ▾] [Effacer]│
│              ║ Token                          [Orig.][Bearer][Coll.][Cop.] │
│▌📌 API cmd   ║ eyJhbGci….eyJzdWIi….c2ln                                    │
│   HS256      ║═══════════════════════════════════╦═════════════════════════│
│ 📌 Rôle      ║ Contenu  [Dates][{}][Coll.][Cop.] ║ En-tête   [Coll.][Cop.] │
│   expiré     ║ {                                 ║ { "alg": "HS256" }      │
│              ║   "sub": "test",                  ║═════════════════════════│
│              ║   "exp": 1798458480  (12:48)      ║ Signature    [HS256 ▾]  │
│              ║ }                                 ║ ••••••••••••       [👁] │
└──────────────╨───────────────────────────────────╨─────────────────────────┘
```

## Performance

Le bloc-notes ne ralentit pas, car il retient l'état de chaque ligne et ne relit que celles qui changent : 0,3 ms au plus par frappe ([ADR 0042](../adr/0042-couleurs-du-code-avec-syntect.md)). La même méthode est reprise ici.

Une différence reste : le champ du JWT est celui d'egui, qui remet en page **tout** le texte à chaque frappe. C'est déjà le cas aujourd'hui, et la raison de la limite de 250 Ko (RG-125). Il faut donc vérifier que les couleurs n'alourdissent pas cette mise en page.

## Critères d'acceptation

- [ ] Token vide, d'une, de trois, puis de dix lignes : hauteur attendue, puis défilement. Hauteur fixée, puis automatique après un double-clic (RG-502).
- [ ] À la taille minimale, panneau ouvert, les quatre blocs sont utilisables (RG-501, RG-503).
- [ ] Couleurs d'un token à trois parties, non signé, à cinq parties, illisible, modifiable et en lecture seule (RG-504).
- [ ] JSON correct, puis coupé n'importe où : aucun caractère perdu. Texte copié et token signé identiques à ceux d'avant (RG-505, RG-506).
- [ ] Contraste des couleurs dans les deux thèmes (RG-40).
- [ ] Frappe mesurée avant et après, avec un contenu de 1 Ko, 50 Ko et 250 Ko (RG-506).
- [ ] À la main : **mon essai décide si l'évolution est gardée.**

## Livraisons

| Livraison | Contenu | Statut |
|---|---|---|
| **1** | Disposition (RG-501 à RG-503) | Prévu |
| **2** | Couleurs du token et du JSON (RG-504 à RG-506) | Prévu |

## Conséquences

- La lecture des couleurs (`code_colors.rs`) quitte le bloc-notes pour la partie commune : un outil n'utilise pas le code d'un autre (RG-20). Rien ne change à l'écran dans le bloc-notes.
- Trois couleurs s'ajoutent aux deux thèmes, pour les parties du token.
- Les tailles de blocs déjà retenues sont oubliées : elles décrivent l'ancienne disposition.
