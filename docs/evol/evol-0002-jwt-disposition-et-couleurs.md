# evol-0002 : JWT, token en haut, et couleurs

**Date :** 2026-12-30
**Concerne :** le JWT. Remplace la disposition de l'[ADR 0023](../adr/0023-etats-au-dessus-des-blocs.md) : RG-166, et la partie de RG-165 et RG-168 qui aligne Token et En-tête.
**Statut :** fait (0.27.0), visuel essayé sous Windows.

## Pourquoi

Le contenu est ce que je lis et modifie le plus, mais il partage sa colonne avec l'en-tête. Le token, lui, occupe une grande zone presque toujours vide. Et rien ne distingue ses trois parties, ni les clés et les valeurs du JSON.

## Ce qui change

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-501** | De haut en bas : la barre des états, le token sur toute la largeur, puis deux colonnes. À gauche, le contenu. À droite, l'en-tête puis la signature. Le panneau des pages ne bouge pas |
| **RG-502** | Le champ du token montre une ligne quand il est vide, puis grandit avec le texte jusqu'à trois lignes. Au-delà, il défile. Un message du token s'ajoute à cette hauteur, il ne cache pas le texte. Sa hauteur ne se règle pas : pour en voir plus, il s'agrandit (RG-544) |
| **RG-503** | Les autres séparations se tirent encore, et leurs places sont retenues (RG-138). Le contenu a la plus grande colonne au départ. À droite, le secret tient par défaut sur une ligne et l'en-tête prend le reste, comme le token dans RG-166 |
| **RG-504** | Dans le token, l'en-tête, le contenu et la signature ont chacun leur couleur, et les points sont plus pâles. Le titre de chaque bloc reprend la couleur de sa partie. Un token incomplet a les couleurs des parties déjà là. Un token à cinq parties (RG-101) ou un texte sans point reste sans couleur. Orange, cyan et violet, comme sur ma maquette. Le secret et la clé restent sans couleur |
| **RG-505** | Le JSON de l'en-tête et du contenu est coloré comme un bloc JSON du bloc-notes (RG-343). Un JSON incorrect reste affiché en entier, au pire mal coloré. Un contenu qui n'est pas du JSON n'a pas de couleur |
| **RG-506** | Les couleurs ne changent ni le texte, ni la copie, ni la signature. La frappe ne les attend jamais, comme dans RG-437 : dans un long JSON, elles peuvent arriver un instant après, et une ligne de plus de 16 Ko n'en a pas. Un JSON modifiable de plus de 250 Ko n'en a pas non plus, ni un JSON en lecture seule de plus de 1 Mo |
| **RG-543** | La touche Tab suit l'écran : token, contenu, en-tête, puis signature |
| **RG-544** | « Agrandir », dans les boutons du token, lui donne toute la place des quatre blocs. Il reste modifiable, et la barre des états reste visible. « Réduire » ou `Échap` revient aux blocs |
| **RG-545** | « Mettre en forme » est aussi sur la ligne de titre de l'en-tête. Des deux côtés, il met en forme l'en-tête et le contenu (RG-114) |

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

Une différence reste : le champ du JWT est celui d'egui, qui remet en page **tout** le texte à chaque frappe. C'est déjà le cas aujourd'hui, et la raison de la limite de 250 Ko (RG-125). Mesuré le 2026-12-31 sous Linux, avec l'exe d'essai moins optimisé que celui livré. Durée d'une image après une lettre, puis de l'ouverture :

| Contenu modifiable | Lettre, sans couleurs | Lettre, avec couleurs | Ouverture, avec couleurs |
|---|---|---|---|
| 1 Ko | 0,1 ms | 0,2 ms | 6 ms |
| 50 Ko | 4 ms | 7 ms | 60 ms |
| 250 Ko | 25 ms | 35 ms | 0,6 s |
| 1 Mo | 116 ms | 154 ms | 9 s |

D'où les limites de RG-506. La première est celle de RG-125.

## Critères d'acceptation

- [x] Token vide, d'une, de trois, puis de dix lignes : hauteur attendue, puis défilement (RG-502).
- [x] Token agrandi, modifié, puis réduit au bouton et avec `Échap` : le texte est gardé (RG-544).
- [x] « Mettre en forme » depuis l'en-tête (RG-545).
- [x] Un message sous un token de trois lignes : les trois lignes restent visibles (RG-502).
- [x] La touche Tab passe par les blocs dans l'ordre de l'écran (RG-543).
- [x] À la taille minimale, panneau ouvert, les quatre blocs sont utilisables (RG-501, RG-503).
- [x] Couleurs d'un token à trois parties, non signé, à cinq parties, illisible, modifiable et en lecture seule (RG-504).
- [x] JSON correct, puis coupé n'importe où : aucun caractère perdu. Texte copié et token signé identiques à ceux d'avant (RG-505, RG-506).
- [x] Contraste des couleurs dans les deux thèmes (RG-40).
- [x] Frappe mesurée avant et après, avec un contenu de 1 Ko, 50 Ko et 250 Ko (RG-506).
- [x] À la main : **mon essai décide si l'évolution est gardée.**

## Livraisons

Comme pour l'evol-0001 : le visuel d'abord, pour l'essayer vite.

| Livraison | Contenu | Statut |
|---|---|---|
| **1** | Le visuel seulement : la disposition, les couleurs du token et celles du JSON | Fait, essayé sous Windows |
| **2** | Une fois le visuel validé : gros textes, lecture seule, mesures, tailles retenues, clavier, tests, et code remis au propre | Fait |

## Conséquences

- La lecture des couleurs (`code_colors.rs`) quitte le bloc-notes pour la partie commune, `core/` : un outil n'utilise pas le code d'un autre (RG-20). Rien ne change à l'écran dans le bloc-notes.
- Trois couleurs s'ajoutent aux deux thèmes, pour les parties du token.
- Les tailles de blocs déjà retenues sont oubliées, car elles décrivent l'ancienne disposition. Celle du panneau des pages est gardée.
- Aucune nouvelle dépendance.
