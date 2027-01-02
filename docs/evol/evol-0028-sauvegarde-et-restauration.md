# evol-0028 : sauvegarder et restaurer les données de l'appli

**Date :** 2027-01-02
**Concerne :** les Réglages et toutes les données de l'appli. Ajoute F-101 et F-102. Remplace la place de « Réinitialiser… » (RG-753) et complète le menu de RG-742.
**Statut :** validé le 2027-01-02, fait (0.44.0) et essayé le même jour.

## Pourquoi

Avant de réinstaller Windows ou de changer de PC, il faut copier le dossier de l'appli à la main, et savoir quoi y prendre. Et cette copie ne suffit pas : les notes chiffrées y deviennent illisibles, car leur clé reste dans l'ancien Windows.

## Ce qui change

| N° | Règle ajoutée ou remplacée |
|---|---|
| **F-101** | Sauvegarder les données de l'appli dans un seul fichier, `.ngbbackup` |
| **F-102** | Restaurer une sauvegarde |

### Dans les Réglages

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-766** | Le menu a une nouvelle rubrique, « Données » : Apparence, Journal, Données, À propos, puis les outils. Elle contient « Sauvegarder… », « Restaurer… » et « Réinitialiser… », qui quitte « À propos » |

### Sauvegarder

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-767** | La sauvegarde contient `settings.toml`, `themes/` et `session/` : réglages, thèmes, notes, corbeille, et pages et analyses gardées. L'appli enregistre d'abord ce qui attend de l'être |
| **RG-768** | Elle ne contient ni les programmes, ni `.cache/` (bases de Trivy, téléchargements, pages non gardées), ni le journal. Un fichier `.md` ou `.txt` ouvert sur place n'y est pas non plus : seul son emplacement est retenu |
| **RG-769** | Un mot de passe peut protéger la sauvegarde. Il est tapé deux fois. L'appli ne l'écrit nulle part, et l'efface de sa mémoire dès que la sauvegarde est finie, refusée ou annulée. S'il est oublié, la sauvegarde est perdue : la fenêtre le dit |
| **RG-770** | S'il existe des notes chiffrées ou des mots de passe Ansible Vault gardés chiffrés, le mot de passe devient **obligatoire**. La fenêtre demande ce qu'ils deviendront après la restauration : « Garder le chiffrement » (par défaut) ou « Déchiffrer », qui en fait des notes ordinaires. Dans les deux cas, ils peuvent être restaurés sur un autre PC |
| **RG-771** | Inclure des notes protégées par l'authentification Windows la demande une fois, pour toutes. Refusée ou annulée, rien n'est créé |
| **RG-772** | L'emplacement est choisi dans la fenêtre de Windows. Le nom proposé contient la date. Un fichier incomplet est supprimé en cas d'erreur ou d'annulation |

### Restaurer

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-773** | La sauvegarde est entièrement contrôlée avant tout changement. Elle est refusée, avec la raison, si elle est abîmée, si le mot de passe est faux, si ce n'est pas une sauvegarde de l'appli, si elle vient d'une version plus récente, ou si un de ses fichiers sortirait du dossier de l'appli |
| **RG-774** | Une confirmation donne sa date, sa version et son nombre de notes. Elle dit que **toutes les données actuelles seront remplacées**, et propose de les sauvegarder d'abord. « Annuler » est le choix par défaut |
| **RG-775** | L'appli redémarre pour finir. Les anciennes données ne sont supprimées qu'une fois les nouvelles en place. En cas d'échec, elles sont remises, et un message le dit |
| **RG-776** | Avec « Garder le chiffrement » (RG-770), ce qui était chiffré l'est de nouveau, avec le compte Windows de ce PC, sans jamais être écrit en clair sur le disque. Chaque note garde son mode. Si sa méthode d'authentification n'existe pas sur ce PC, l'autre est proposée (RG-764) |

## À l'écran

```
 SAUVEGARDE
 ┌──────────────────────────────────────────────────────────────┐
 │ Sauvegarder les données                         Sauvegarder… │
 │ Réglages, thèmes, notes et contenus gardés, dans un fichier  │
 │ ──────────────────────────────────────────────────────────── │
 │ Restaurer une sauvegarde                          Restaurer… │
 │ Remplace toutes les données actuelles                        │
 └──────────────────────────────────────────────────────────────┘

 RÉINITIALISATION
 ┌──────────────────────────────────────────────────────────────┐
 │ Réinitialiser les réglages                    Réinitialiser… │
 └──────────────────────────────────────────────────────────────┘
```

## Comment

- Le fichier contient un en-tête (version du format, version de l'appli, date), la liste des fichiers, puis leur contenu à la suite. Il n'est pas compressé : il fait à peu près la taille des données. Il est lu et écrit par morceaux, donc même 1 Go ne remplit pas la mémoire.
- Une empreinte du tout détecte un fichier abîmé.
- Avec un mot de passe, tout est chiffré après l'en-tête, noms des fichiers compris. Les bibliothèques sont celles qui servent déjà à Ansible Vault : AES-256, HMAC-SHA-256 et PBKDF2. Le contenu est contrôlé avant d'être déchiffré.
- **Les notes chiffrées :** copiées telles quelles, elles seraient perdues sur un autre PC. L'appli les déchiffre donc en mémoire, et c'est le mot de passe de la sauvegarde qui les protège dans le fichier.
- **Le champ du mot de passe :** un champ ordinaire laisse des copies en mémoire, comme l'historique de `Ctrl` + `Z`. Il faut un champ à part, sans historique, qui n'affiche que des points et s'efface. `zeroize`, déjà utilisée par les bibliothèques de chiffrement, garantit l'effacement : elle devient une dépendance directe, sans rien ajouter à l'exe. Un mot de passe collé reste dans le presse-papiers de Windows, hors du contrôle de l'appli.
- Un ADR décrira le format de la sauvegarde.
- Le travail se fait hors de l'interface, avec sa progression et « Annuler ».

## Critères d'acceptation

- [x] Sauvegarder, réinitialiser le dossier, restaurer : réglages, thèmes, notes, corbeille et pages gardées sont identiques (RG-767, RG-776).
- [x] Un fichier repère de `.cache/`, du journal et des programmes est absent de la sauvegarde (RG-768).
- [x] Un faux mot de passe repère, tapé, est absent de tous les fichiers et de la mémoire de l'appli, une fois la sauvegarde finie (RG-769).
- [x] 1 Go de données : la RAM n'augmente que de quelques Mo.
- [x] Un texte repère d'une note chiffrée n'est lisible ni dans la sauvegarde, ni dans un fichier temporaire, ni après la restauration (RG-770, RG-776).
- [x] Avec une note chiffrée, la sauvegarde est impossible sans mot de passe. « Garder le chiffrement » et « Déchiffrer » donnent le bon mode après la restauration (RG-770).
- [x] Authentification refusée : aucun fichier créé (RG-771).
- [x] Sauvegarde abîmée, mauvais mot de passe, autre fichier, version plus récente, chemin piégé : refusés, et les données ne changent pas (RG-773).
- [x] Coupure au milieu de la restauration : au lancement suivant, les anciennes ou les nouvelles données sont là, entières (RG-775).
- [x] À 900 × 600, dans les deux langues, rien n'est coupé ni superposé (RG-766).
- [x] À la main : restaurer sur un autre PC ou un autre compte Windows, avec des notes chiffrées dans chaque mode.

## Livraisons

| Livraison | Contenu | Statut |
|---|---|---|
| **1** | Rubrique « Données » et sauvegarde (RG-766 à RG-772), ADR | Fait |
| **2** | Restauration (RG-773 à RG-776) | Fait |

À coder après evol-0027, dont RG-771 et RG-776 dépendent.

## Conséquences

- L'evol-0006 écartait toute récupération d'une note chiffrée. Une sauvegarde protégée par mot de passe en devient une. Les textes qui parlent de perte définitive (RG-539) conseilleront d'en faire une.
- Une sauvegarde sans mot de passe est lisible par tous ceux qui ont le fichier, comme le dossier de l'appli.
- **Écarté :** le `.zip`. Il demande une bibliothèque de plus, pour un fichier que seule l'appli doit lire.
- **Écarté :** fusionner la sauvegarde avec les données actuelles. Il faudrait décider quoi garder pour chaque note et chaque réglage.
