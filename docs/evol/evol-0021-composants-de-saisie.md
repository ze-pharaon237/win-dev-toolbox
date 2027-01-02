# evol-0021 : des composants de saisie plus soignés

**Date :** 2027-01-01
**Concerne :** toute l'appli, outils et Réglages : F-96, nouvelle. Complète l'[ADR 0014](../adr/0014-reglages-des-outils.md) et RG-693. Remplace, dans RG-497, le cadre des petits champs, et dans RG-498, l'aspect des boutons.
**Statut :** validé le 2027-01-01. Maquette essayée, style des icônes choisi. Livraison 1 faite (0.41.0), essayée le 2027-01-01. Livraisons 2 et 3 faites (0.42.0), essayées le 2027-01-02. RG-739 et RG-740 ajoutées le 2027-01-02, à la demande de l'utilisateur.

## Pourquoi

Les boutons, les menus déroulants et les cases à cocher sont ceux d'egui, presque sans changement : l'appli paraît trop basique. Dans les Réglages, presque tout est une rangée de boutons séparés, même pour un simple oui ou non.

Dans les outils, c'est l'inverse : il y a trop de traits. La carte a une bordure, le champ dedans aussi, chaque bouton aussi, et un trait les sépare. Dans une petite zone, comme la signature du JWT, on ne voit plus que les cadres.

## Ce qui change

| N° | Règle ajoutée ou remplacée |
|---|---|
| **F-96** | Des composants de saisie soignés, les mêmes dans toute l'appli |
| **RG-695** | **Interrupteur.** Un réglage qui n'a que deux réponses, oui ou non, activé ou désactivé, a un interrupteur à la place de ses deux boutons. Le nom et l'aide restent à gauche, l'interrupteur est à droite. Son rond glisse d'un côté à l'autre. Si le changement demande une confirmation, il ne bouge qu'une fois la réponse donnée |
| **RG-696** | **Sélecteur de nombre.** `−`, la valeur et `+` sont dans un seul cadre, avec l'unité. Garder un bouton appuyé continue de changer la valeur. Un clic sur la valeur permet de la taper : `Entrée` ou un clic ailleurs valide, `Échap` annule. Un nombre hors limites prend la limite la plus proche, et un texte qui n'est pas un nombre ne change rien. À une limite, le bouton est grisé |
| **RG-697** | Le sélecteur de nombre sert à la durée du journal, de 1 à 365 jours, à l'espace libre demandé par Trivy, de 5 à 100 Go, et au zoom de l'appli, de 50 à 200 % par pas de 10, qui garde « Par défaut ». Un réglage dont les valeurs sont très inégales, ou qui a un choix « sans limite », garde sa liste de choix |
| **RG-698** | **Choix groupés.** De deux à cinq réponses, autres que oui ou non, sont dans un seul cadre, et celle qui est choisie est mise en valeur. Au-delà de cinq, c'est un menu déroulant, comme aujourd'hui (ADR 0014) |
| **RG-699** | **Barre de saisie.** Un champ sur une ligne et ses boutons sont dans un seul cadre, séparés par un trait fin, avec une icône au début si elle aide. La bordure change quand le champ a le clavier. Si la place manque, les boutons passent en icônes, avec leur nom au survol |
| **RG-700** | **Boutons, menus déroulants, cases à cocher et boutons radio** sont redessinés avec les mêmes coins et le même effet au survol. Dans un groupe de boutons, l'action principale est remplie avec la couleur d'accent, une seule à la fois |
| **RG-701** | Ces composants prennent les couleurs déjà présentes dans le thème. Aucune couleur n'est ajoutée à la liste des thèmes personnalisés |
| **RG-702** | Un état ne se voit jamais seulement à sa couleur : la position du rond, une coche ou un cadre le montrent aussi. Le contraste des textes respecte RG-40 |
| **RG-703** | Tout marche au clavier, avec le composant actif bien visible, et un lecteur d'écran lit le nom, le rôle et l'état |
| **RG-704** | Une animation dure moins d'un quart de seconde, puis l'appli ne redessine plus rien : 0 % de processeur au repos |
| **RG-739** | **La souris est une main sur tout ce qui se clique**, et l'élément réagit au survol. Un élément désactivé garde la flèche. Vaut aussi pour tout nouveau composant |
| **RG-740** | **La recherche dans la note flotte** dans son coin en haut à droite, comme sur la maquette. Son fond est un peu transparent, pas son texte ni ses boutons. La note ne bouge pas quand elle s'ouvre ou se ferme. En allant à un résultat, la note défile pour qu'il ne soit pas dessous, sauf tout au début, où elle ne peut plus défiler. Remplace, dans RG-426, la barre sous les boutons |

### Communs à tous les outils

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-712** | **Une seule bordure : celle de la carte ou de la barre.** Dedans, un champ se distingue par son fond, celui de la page, et sa bordure n'apparaît que s'il a le clavier. Un bouton qui n'a qu'une icône n'a ni fond ni bordure, sauf sous la souris ou s'il est actif. Le trait sous le titre d'un bloc disparaît : un espace suffit |
| **RG-713** | **Parmi les boutons, le rouge est réservé à ce qui supprime ou efface.** Un tel bouton a une icône et un texte rouges. Dans la question qui confirme, il est rempli en rouge. Dans une liste, où la corbeille se répète à chaque ligne, elle est grise et devient rouge sous la souris |
| **RG-714** | **Une icône a une couleur seulement si elle a un sens.** Un cadenas fermé est plein et de la couleur des avertissements. Ouvert, il n'a que son contour, en gris. Un état a une icône pleine, de sa couleur. Les autres icônes sont grises, et prennent la couleur du texte sous la souris. Pas d'emojis en plus de ceux du bloc-notes (RG-593) |

## À l'écran

```
Tenir un journal                                                  ( ●)
Si désactivé, rien n'est enregistré…

Durée de conservation                                [ −   30   + ] jours
Les fichiers plus anciens sont supprimés

Niveau              [ Erreurs | Avertissements | ▌Informations▐ | Débogage ]
Chaque niveau comprend les plus graves

[ ⌕  Rechercher…                                    │ 3 / 12 │ ↑ │ ↓ │ ✕ ]
```

## Où

| Écran | Aujourd'hui | Après |
|---|---|---|
| Réglages, toutes les rubriques | Deux boutons Oui / Non ou Activé / Désactivé | Interrupteur |
| Réglages > Journal, Trivy et Apparence | Durée, espace libre et zoom en boutons | Sélecteur de nombre |
| Réglages > Trivy, dépendances | Incluses / Ignorées | Interrupteur, avec un nom qui commence par « Inclure » |
| Réglages, autres choix | Rangée de boutons séparés | Choix groupés |
| Bloc-notes, recherche dans la note et dans toutes les notes | Champ et boutons séparés | Barre de saisie |
| Trivy, recherche dans un résultat | Champ de recherche | Barre de saisie |
| Blocs du JWT et d'Ansible Vault | Un cadre par champ et par bouton | Une seule bordure, et les nouveaux cadenas |
| Exports, ouverture d'un fichier, fichiers à scanner | Cases à cocher et boutons radio d'egui | Redessinés |
| Fenêtres de question | Boutons tous du même aspect | Action principale remplie, en rouge si elle supprime |

## Hors périmètre

- Les grands champs de texte.
- Le reste du bloc-notes : sa barre, ses emojis, sa vue des tâches et sa zone d'écriture ne changent pas. Seules ses fenêtres de question et d'export prennent les composants communs.
- Les onglets des Réglages : [evol-0022](evol-0022-onglets-dans-les-reglages.md).
- La disposition des outils, avec leurs barres du haut et la liste de Trivy : [evol-0023](evol-0023-disposition-des-outils.md).
- Des numéros de ligne dans un champ d'une seule ligne : ils feraient croire qu'il peut en avoir plusieurs.

## Livraisons

Chacune commence par le visuel seul, à essayer avant le comportement et les tests.

1. **Commun à tous les outils :** une seule bordure, boutons, rouge, icônes, menus déroulants, cases à cocher et boutons radio (RG-700, RG-712 à RG-714).
2. **Réglages :** interrupteur, sélecteur de nombre et choix groupés (RG-695 à RG-698).
3. **Recherches :** la barre de saisie (RG-699).

RG-701 à RG-704 valent pour les trois.

## Critères d'acceptation

- [x] Plus aucun réglage à deux boutons Oui / Non ou Activé / Désactivé (RG-695).
- [x] L'historique du JWT demande toujours sa confirmation, et l'interrupteur ne bouge pas si je refuse (RG-695).
- [x] Le sélecteur s'arrête à ses limites, avec les boutons et au clavier. `Échap` et un texte incorrect ne changent rien (RG-696).
- [x] Une valeur déjà choisie dans `settings.toml` est gardée, même si elle n'était pas proposée avant (RG-697).
- [ ] Aucun composant ne mélange deux styles dans un même écran (RG-698 à RG-700).
- [ ] Dans un bloc, aucun champ ni bouton n'a de bordure sans le clavier ni la souris, et un champ vide se voit quand même (RG-712).
- [ ] Chaque action qui supprime ou efface est en rouge, et aucune autre (RG-713).
- [ ] Un cadenas ouvert et un cadenas fermé se distinguent du premier coup d'œil, dans les trois thèmes (RG-714).
- [ ] À la taille minimale de la fenêtre, dans les deux langues, rien n'est coupé ni superposé (RG-699).
- [ ] Un thème personnalisé déjà créé se relit sans changement, et les composants suivent ses couleurs (RG-701).
- [ ] Les composants se distinguent et se lisent dans les trois thèmes de l'appli (RG-702).
- [ ] Chaque composant s'utilise sans la souris (RG-703).
- [x] La souris est une main sur chaque élément des Réglages, de l'accueil et des outils (RG-739).
- [x] La recherche dans la note ne déplace pas la note, et ne cache pas le résultat atteint (RG-740).
- [ ] Le processeur revient à 0 % après une animation (RG-704).
- [ ] À la main : une journée d'utilisation, dans un thème clair et un thème sombre.

## Conséquences

- Le format de `settings.toml` ne change pas.
- Les composants vont dans `ui/components/`. Un nouvel outil les reprend sans rien redessiner.
- Les tests qui cliquent sur « Oui », « Non », « Activé » ou « Désactivé » sont à adapter.
- Les icônes pleines sont une seconde police de la bibliothèque déjà utilisée : environ 0,45 Mo de plus dans l'exe.
- Aucune nouvelle dépendance.
