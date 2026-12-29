# Trivy

**État :** fiche validée, développement pas commencé.

Les numéros suivent ceux d'Ansible Vault et de ses ADR. Les règles communes ne sont pas répétées, seulement citées.

## But

En dev, je dois m'assurer que mes projets Node.js et Java n'utilisent pas de bibliothèque vulnérable. Les projets sont souvent dans WSL. Trois usages :

1. **Scanner un fichier** précis, par exemple un `package-lock.json`.
2. **Scanner un projet** : choisir un dossier, cocher les fichiers trouvés, et tout scanner en une fois.
3. **Suivre** : retrouver mes projets par tag, et les rescanner sans choisir de nouveau les fichiers.

**Je sais toujours ce que Trivy est en train de faire.** Un téléchargement de base ne doit jamais ressembler à un blocage.

## Fonctionnalités

| N° | Fonctionnalité | Version | Statut |
|---|---|---|---|
| **F-50** | Scanner un fichier, choisi ou déposé dans la fenêtre | Première | Prévu |
| **F-51** | Parcourir un dossier et choisir les fichiers à scanner | Première | Prévu |
| **F-52** | Étape en cours, avancement et messages de Trivy en direct | Première | Prévu |
| **F-53** | Liste des scans par projet et par tag, avec le nombre de vulnérabilités par gravité | Première | Prévu |
| **F-54** | Rescanner, mettre à jour ou supprimer un fichier, un projet ou toute la liste | Première | Prévu |
| **F-55** | Détail des vulnérabilités par bibliothèque, avec filtre par gravité et version corrigée | Première | Prévu |
| **F-56** | Export CSV, avec choix des colonnes | Première | Prévu |
| **F-57** | Liste, fichiers copiés et résultats gardés d'une ouverture à l'autre | Première | Prévu |
| **F-58** | Espace occupé : tailles, explications et nettoyage. Date et mise à jour des bases | Première | Prévu |
| **F-59** | Scanner une image Docker exportée en `.tar` | Non | Supprimée |
| **F-60** | Autres fichiers : `yarn.lock`, `pnpm-lock.yaml` | Plus tard | Prévu |
| **F-62** | Réglages de l'outil | Première | Prévu |
| **F-63** | Protection du disque : pas de scan s'il reste trop peu d'espace libre | Première | Prévu |
| **F-61** | Sélectionner à la souris n'importe quel texte du détail, et le copier | Première | Prévu |

Les notifications (F-12) et la confirmation de fermeture (RG-06, RG-53) arrivent avec cet outil ([ADR 0010](../adr/0010-sans-outil-exemple.md)).

Statuts : Prévu, En cours, Fait.

## Règles de gestion

### Choisir les fichiers

- **RG-240** : un fichier se choisit avec la fenêtre de Windows, ou se dépose dans l'outil, dossiers WSL compris (`\\wsl.localhost\…`). Il est copié dans l'appli avec son chemin d'origine, et c'est la copie qui est scannée. L'original n'est jamais modifié.
- **RG-241** : les fichiers acceptés sont `package-lock.json`, `gradle.lockfile`, `pom.xml` et `.jar`. Un autre fichier est refusé avec un message qui cite cette liste.
- **RG-282** : un `pom.xml` est copié avec ses `pom.xml` parents présents sur le PC, à la même place les uns par rapport aux autres. Sans eux, Trivy ne trouve pas toutes les versions.
- **RG-242** : un dossier, choisi ou déposé, est parcouru avec ses sous-dossiers. `node_modules`, `.git`, `.gradle`, `gradle`, `.vscode` et `src` sont ignorés.
- **RG-243** : dans un dossier `build`, seul `libs` est parcouru. Dans un dossier `target`, aucun sous-dossier ne l'est. Seuls les `.jar` produits par le projet sont donc trouvés.
- **RG-244** : un lien symbolique vers un dossier n'est pas suivi. Un dossier illisible n'arrête pas le parcours : leur nombre est affiché à la fin.
- **RG-245** : pendant le parcours, le dossier en cours est affiché, avec « Annuler ». Choisir un autre dossier abandonne le parcours précédent.
- **RG-246** : les fichiers trouvés sont listés, tous cochés, avec une case « Tout sélectionner ». « Scanner » est désactivé si rien n'est coché.
- **RG-247** : un tag facultatif s'applique aux fichiers choisis : lettres sans accent, chiffres, `.`, `_` et `-`. Vide, il vaut `latest`.
- **RG-248** : le nom du projet est formé des deux derniers dossiers du module, par exemple `common.common-test`. Pour un `.jar`, le module est le dossier qui contient `build/libs` ou `target`. Le nom est affiché avant le scan.

### Scanner

- **RG-249** : un seul fichier est scanné à la fois, jamais plusieurs en même temps, pour limiter la RAM. Une série avance fichier par fichier, avec son rang (« 3 sur 12 »). L'échec d'un fichier n'empêche pas les suivants.
- **RG-250** : l'étape en cours est écrite en toutes lettres, avec le temps écoulé : téléchargement de la base de vulnérabilités, téléchargement de la base Java, analyse. Un téléchargement affiche les Mo reçus, le total et le pourcentage.
- **RG-251** : un volet « Messages de Trivy », fermé au départ, montre ses messages en direct. Il garde les 1 000 dernières lignes, en mémoire seulement. Elles ne vont jamais dans le journal, car elles contiennent des chemins (RG-43).
- **RG-252** : la base Java n'est téléchargée que si un `.jar` est à scanner.
- **RG-253** : avant le premier téléchargement de chaque base, l'outil demande mon accord et annonce trois tailles : à télécharger, sur le disque une fois installée, et au plus haut pendant l'installation. Par exemple : « 149 Mo à télécharger, 2 Go sur le disque ». Ces tailles sont approximatives, car les bases grossissent avec le temps, et le message le dit. Les mises à jour suivantes se font au moment d'un scan, sans question, sauf si le réglage est « À la main » (RG-290).
- **RG-254** : si une base périmée ne peut pas être mise à jour, le scan continue avec elle, et un avertissement donne sa date. Sans aucune base, le scan échoue et le message le dit.
- **RG-255** : « Aucune vulnérabilité » ne s'affiche que si Trivy a bien analysé le fichier. S'il répond sans avoir rien analysé (fichier abîmé, ou sans aucune bibliothèque), l'état est « Rien à analyser », jamais « Aucune vulnérabilité ».
- **RG-283** : si Trivy n'a pas pu trouver la version ou les dépendances d'une bibliothèque, le résultat est marqué « Incomplet », avec le nombre de bibliothèques concernées. Il n'est alors jamais affiché « Aucune vulnérabilité ».
- **RG-256** : « Annuler » arrête Trivy et les fichiers en attente. Les résultats déjà obtenus restent, et le fichier interrompu garde son résultat précédent.
- **RG-257** : Trivy tourne en priorité basse et sans fenêtre de console. Il s'arrête toujours avec l'appli, même si elle plante.
- **RG-258** : Trivy n'écrit rien hors du dossier de l'appli (RG-13). Ses bases et ses fichiers temporaires sont dans `.cache/trivy/`. Ce qui reste d'un téléchargement interrompu est supprimé après l'annulation, ou au lancement suivant.
- **RG-259** : Trivy n'utilise le réseau que pour télécharger ses bases, et pour les `pom.xml` (RG-285). Sa télémétrie et sa recherche de nouvelle version sont coupées.
- **RG-285** : pour un `pom.xml`, Trivy demande les dépendances aux dépôts Maven publics. Il leur envoie le nom et la version des bibliothèques, y compris celles qui sont internes à un projet. Avant une série qui en contient un, l'outil l'explique et propose « Autoriser » ou « Scanner sans réseau ». La case « Ne plus afficher » retient ce choix, modifiable dans les réglages. Sans réseau, le résultat est « Incomplet » (RG-283).
- **RG-260** : Trivy ignore les réglages extérieurs à l'appli : variables `TRIVY_*`, `trivy.yaml` et `.trivyignore`. Un même fichier donne donc le même résultat partout. Seul le proxy du PC est repris.
- **RG-261** : `trivy.exe` est livré avec l'appli. Sa version et son empreinte sont écrites dans le dépôt, et `make build` échoue si le fichier téléchargé est différent. Il ne se met jamais à jour seul.

### Liste des scans

- **RG-262** : la liste est regroupée par projet, repliable et triée par nom. Dans un projet, `latest` vient en premier, puis les tags du plus récent au plus ancien (`1.10` avant `1.9`).
- **RG-263** : chaque ligne donne le tag, le fichier, le nombre de vulnérabilités par gravité, le nombre de corrigeables et la date du scan. Le chemin complet s'affiche au survol. Un projet est marqué de la couleur de sa pire gravité, avec le nom de celle-ci.
- **RG-264** : deux dossiers différents qui donnent le même nom restent deux projets. Leur chemin est alors affiché à côté du nom.
- **RG-265** : scanner de nouveau le même fichier avec le même tag remplace sa copie et son résultat. Avec un autre tag, une ligne s'ajoute.
- **RG-266** : chaque ligne a deux actions. « Rescanner » scanne de nouveau la copie gardée, pour chercher de nouvelles vulnérabilités dans la même version. « Mettre à jour » reprend le fichier à son chemin d'origine, remplace la copie, puis la scanne.
- **RG-267** : si le fichier d'origine a été déplacé ou supprimé, « Mettre à jour » affiche « Fichier introuvable ». « Rescanner » fonctionne toujours.
- **RG-288** : une copie et un résultat ne sont remplacés qu'une fois le nouveau scan réussi. Après un échec ou une annulation, les deux anciens restent, avec leur date.
- **RG-268** : « Rescanner », « Mettre à jour » et « Supprimer » existent pour une ligne, un projet et toute la liste. Supprimer un projet ou toute la liste demande confirmation. La copie et le résultat sont supprimés, jamais le fichier d'origine.
- **RG-269** : une vulnérabilité présente plusieurs fois dans un fichier (même identifiant, même bibliothèque, même version) est comptée une seule fois.

### Détail et export

- **RG-270** : un clic sur une ligne ouvre le détail, regroupé par bibliothèque et repliable, la plus grave en premier. `Échap` le ferme.
- **RG-284** : un seul résultat est ouvert à la fois. En ouvrir un autre, ou fermer le détail, libère le précédent de la mémoire.
- **RG-271** : pour chaque vulnérabilité, la version proposée est la plus petite version corrigée supérieure à celle installée. Pour la bibliothèque, c'est celle qui corrige toutes les vulnérabilités corrigeables. Le nombre de vulnérabilités sans correctif est indiqué.
- **RG-272** : un clic sur une gravité l'affiche ou la masque. Les compteurs des bibliothèques suivent le filtre.
- **RG-273** : une vulnérabilité se déplie : description, versions corrigées, source et dates. Son identifiant a l'aspect d'un lien. Un clic copie l'adresse de sa fiche, et un message « Lien copié » s'affiche quelques secondes, sans aller dans la cloche. L'appli n'ouvre pas le navigateur (RG-12). Les textes de Trivy sont en anglais et ne sont pas traduits.
- **RG-281** : tout texte du détail se sélectionne en glissant la souris, d'une ligne à l'autre, et se copie avec `Ctrl` + `C` ou le clic droit. Glisser ne replie rien et ne copie pas de lien : seul un clic simple le fait.
- **RG-274** : l'export contient les vulnérabilités visibles avec le filtre, dans l'ordre affiché. Les colonnes et le séparateur (virgule ou point-virgule) se choisissent et sont retenus.
- **RG-275** : le CSV s'ouvre correctement dans Excel : UTF-8 avec BOM, accents compris. Une valeur qui commence par `=`, `+`, `-` ou `@` est précédée d'une apostrophe, pour ne pas devenir une formule.
- **RG-276** : je choisis l'emplacement de chaque export. Un export raté affiche un message et ne laisse pas de fichier incomplet.

### Contenu gardé et notifications

- **RG-277** : tout est gardé à la fermeture (RG-28) : liste, chemins, tags, fichiers copiés, résultats complets, dernier dossier choisi, projets repliés. Le réglage « Tout effacer » les supprime (RG-30), mais pas les bases, qui ne contiennent rien de personnel.
- **RG-278** : un résultat gardé devenu illisible ne bloque pas les autres. Sa ligne reste, avec l'état « À rescanner ».
- **RG-279** : une série de fichiers donne une seule notification, à la fin. Si l'outil est déjà affiché, elle devient lue quand la fenêtre revient au premier plan.
- **RG-280** : le groupe « Trivy » des réglages montre aussi la version de Trivy, la date de chaque base avec « Mettre à jour », et l'espace occupé (RG-286). Les actions sur les bases et le nettoyage sont désactivés pendant un scan. La date de la base est aussi visible dans l'outil.
- **RG-290** : les réglages de l'outil sont ceux du tableau « Réglages ». Un changement vaut dès le scan suivant, sans toucher aux résultats déjà obtenus.

### Espace occupé

- **RG-286** : l'espace total occupé est toujours visible dans l'outil. Un clic l'explique, poste par poste, avec la taille réelle et une phrase sur sa raison. Le même détail est dans les réglages.

| Poste | Taille aux essais | Explication affichée |
|---|---|---|
| Base de vulnérabilités | 2 Go | « Toutes les vulnérabilités connues, pour tous les langages, dont Node.js et Java. Nécessaire à chaque scan. Téléchargée compressée, elle prend plus de place une fois installée. » |
| Base Java | 1,6 Go | « Sert à reconnaître les bibliothèques contenues dans les `.jar`. Téléchargée seulement si tu scannes un `.jar`. » |
| Fichiers copiés | Selon les scans, liste dépliable (RG-294) | « Une copie de chaque fichier scanné, pour le rescanner plus tard. Les `.jar` sont les plus lourds. » |
| Résultats | Selon les scans, liste dépliable (RG-294) | « Le détail des vulnérabilités de chaque fichier. » |

- **RG-287** : chaque poste a son bouton de nettoyage, avec confirmation et la place libérée. Supprimer une base la fera télécharger de nouveau au prochain scan. Supprimer une copie garde son résultat : « Rescanner » est alors désactivé, « Mettre à jour » reste possible. Supprimer un résultat retire sa ligne de la liste, copie comprise.
- **RG-294** : « Fichiers copiés » et « Résultats » se déplient en liste, du plus lourd au plus léger : projet, tag, fichier et taille. Chaque élément se supprime seul, sans ouvrir de dossier.
- **RG-293** : un bouton « Ouvrir l'emplacement » ouvre dans l'Explorateur le dossier de chaque base, des fichiers copiés ou des résultats.
- **RG-289** : la liste montre aussi la taille occupée par chaque projet, pour repérer ce qui est à nettoyer.

### Espace libre sur le disque

- **RG-291** : un scan ou un téléchargement n'est lancé que s'il laisse au moins 5 Go libres sur le disque de l'appli, une fois comptée la place prise par l'opération, fichiers temporaires compris. Le contrôle est refait avant chaque fichier d'une série.
- **RG-292** : si l'espace manque, le message donne la place libre, la place nécessaire et ouvre le détail de l'espace occupé. Les fichiers restants ne sont pas scannés. Consulter, exporter et nettoyer restent possibles.

### Réglages

| Réglage | Choix | Par défaut |
|---|---|---|
| Espace libre à préserver (RG-291) | 5, 10 ou 20 Go | 5 Go |
| Mise à jour des bases | Au moment d'un scan si elles sont périmées, ou à la main | Au moment d'un scan |
| Dépôts Maven pour les `pom.xml` (RG-285) | Demander, autoriser, ne jamais contacter | Demander |
| Dépendances de développement d'un `package-lock.json` | Incluses, ignorées | Incluses |
| Notifications (RG-67) | Oui, non | Oui |

Avec « À la main », un scan avec une base périmée affiche sa date en avertissement (RG-254). Les colonnes et le séparateur du CSV se choisissent au moment de l'export (RG-274).

## Écrans

**Liste, pendant un scan**

```text
┌──────────────────────────────────────────────────────────────────────────────┐
│ [Fichier…] [Dossier…]  Tag [latest   ]    Base du 29/12/2026 · Espace 3,7 Go ▾│
├──────────────────────────────────────────────────────────────────────────────┤
│ ◌ 3 sur 12 · Téléchargement de la base Java · 0:14               [Annuler]   │
│   ███████░░░░░░░░░░░  412 Mo sur 976 Mo (42 %)                               │
│ ▸ Messages de Trivy                                                          │
├──────────────────────────────────────────────────────────────────────────────┤
│                    [Tout rescanner] [Tout mettre à jour] [Tout supprimer]    │
│ Tag      Fichier             Crit  Haute  Moy.  Basse  Inc.  Corrig.         │
│ ▾ common.common-test   Critique · 48 Mo                  [Rescan] [MàJ] [🗑] │
│   latest gradle.lockfile       1      3     4      –     –   8/8             │
│   1.0    test.jar              2      3     4      1     –   9/10            │
│ ▾ demo.front           Aucune vulnérabilité · 1 Mo       [Rescan] [MàJ] [🗑] │
│   latest package-lock.json     –      –     –      –     –   –               │
└──────────────────────────────────────────────────────────────────────────────┘
```

Chaque ligne a les mêmes trois boutons que son projet.

**Après le choix d'un dossier**

```text
│ [☑] Tout sélectionner                         [Scanner 2 fichiers]      │
│ [☑] common/common-test/gradle.lockfile      → common.common-test:latest │
│ [☑] common/common-test/build/libs/test.jar  → common.common-test:latest │
│ [☐] front/package-lock.json                 → demo.front:latest         │
│ 1 dossier illisible ignoré                                              │
```

**Espace occupé**

```text
│ Espace occupé : 13,7 Go · 42 Go libres sur le disque                    │
│   Base de vulnérabilités      2,0 Go     [Ouvrir l'emplacement] [Nettoyer]│
│   Base Java                   1,6 Go     [Ouvrir l'emplacement] [Nettoyer]│
│ ▾ Fichiers copiés            10,0 Go     [Ouvrir l'emplacement] [Nettoyer]│
│     demo.api:1.0      api.jar               9,0 Go                 [🗑]  │
│     demo.outil:latest outil.jar             9 Mo                   [🗑]  │
│ ▸ Résultats                  12 Mo       [Ouvrir l'emplacement] [Nettoyer]│
```

**Détail**

```text
│ common.common-test:latest · gradle.lockfile                    [Échap ✕]│
│ [Critique 1] [Haute 3] [Moyenne 4] [Basse 0]  [Tout replier] [Exporter…]│
│ ▾ Critique  log4j-core  2.14.1 → version corrigée · 8 vulnérabilités    │
│     CVE-2021-44228  Titre de la vulnérabilité      → version corrigée   │
```

Page vide : « Choisis un fichier ou un dossier à scanner, ou dépose-le ici. »

| État d'une ligne | Quand | Couleur |
|---|---|---|
| Nombre par gravité | Vulnérabilités trouvées | Celle de chaque gravité |
| Aucune vulnérabilité | Fichier analysé, rien trouvé (RG-255) | Vert |
| Rien à analyser | Trivy n'a rien reconnu (RG-255) | Orange |
| Incomplet | Une version ou une dépendance n'a pas été trouvée (RG-283). Affiché en plus des nombres | Orange |
| En attente, en cours | Série en cours | Bleu |
| Annulé | Seulement si le fichier n'avait pas de résultat | Gris |
| Échec, fichier introuvable, à rescanner | La raison est donnée | Rouge |

Colonnes de l'export, cochées au départ : identifiant, gravité, bibliothèque, version installée, version proposée, titre, lien. Les autres : toutes les versions corrigées, statut, description, score et vecteur CVSS v3, source de la gravité, CWE, dates de publication et de modification, chemin de la bibliothèque, références.

## Données

| Donnée | En mémoire | Sur le disque |
|---|---|---|
| Liste, chemins, tags, compteurs | Oui | `session/`, en clair |
| Copie d'un fichier scanné | Non | `session/`, telle quelle |
| Résultat complet d'un fichier | Seulement celui qui est affiché (RG-284) | `session/`, en clair |
| Messages de Trivy | 1 000 lignes, jusqu'à la fermeture | Jamais |
| Bases de Trivy | Non | `.cache/trivy/`, environ 3,5 Go avec la base Java |
| Réglages, colonnes et séparateur de l'export | Oui | `settings.toml` |

- Aucun mot de passe ni clé dans cet outil.
- Le journal note chaque scan avec sa durée et son état final, sans chemin ni nom de projet (RG-43).
- **Limite :** la fenêtre de choix de Windows retient elle-même les derniers dossiers ouverts. L'appli ne le contrôle pas.

## Erreurs et limites

Les messages suivent RG-15 et RG-16.

| Cas | Comportement |
|---|---|
| `trivy.exe` absent, ou bloqué par l'antivirus | Message qui le nomme. L'appli et les résultats gardés restent utilisables |
| Pas de réseau, ou serveur bloqué | RG-254 |
| Moins de 5 Go libres, avant ou à cause de l'opération | RG-291, RG-292 |
| Disque rempli par un autre programme pendant un téléchargement | Message, et les restes sont supprimés (RG-258) |
| Dossier de l'appli non modifiable (RG-41) | Scan impossible : Trivy a besoin de ses bases. Le message le dit |
| Disque plein pendant une copie | Message, et le fichier n'est pas scanné. L'ancienne copie reste (RG-288) |
| Dépôts Maven inaccessibles | Résultat « Incomplet » (RG-283) |
| Aucun fichier trouvé dans un dossier | Message qui rappelle les fichiers cherchés |
| WSL arrêté, ou dossier inaccessible | « Dossier inaccessible », avec le chemin affiché dans l'outil seulement |
| Fermeture ou mise à jour pendant un scan | Confirmation (RG-06, RG-53) |

## Performance

Le budget de [projet.md](../projet.md) s'applique à l'appli. Trivy est mesuré à part.

**Essais du 2026-12-29**, avec Trivy 0.77.0 pour Linux, dans un conteneur jetable et avec de faux projets. À confirmer sous Windows.

| Essai | Résultat | Règle |
|---|---|---|
| Taille de `trivy.exe` | 181 Mo. 35 Mo une fois compressé en xz, format proche de celui de l'installeur | RG-261 |
| Base de vulnérabilités | 149 Mio à télécharger, 2 Go sur le disque, valable 24 h | RG-253 |
| Base Java | 976 Mio à télécharger, 1,6 Go sur le disque, valable 3 jours | RG-252, RG-253 |
| Scan d'un petit fichier, base présente | Moins de 0,1 s | |
| RAM propre à Trivy | 23 Mo pour un petit fichier | |
| Avancement du téléchargement | Lisible par un autre programme, avec Mo et pourcentage | RG-250 |
| `package-lock.json` abîmé | Trivy annonce un **succès**, sans résultat. L'erreur n'est visible qu'en mode débogage | RG-255 |
| Fichier sain, sans vulnérabilité | Le fichier figure bien dans la réponse : le cas se distingue du précédent | RG-255 |
| `package-lock.json` sans aucune bibliothèque | Même réponse qu'un fichier abîmé | RG-255 |
| `.jar` avec la commande `fs` | Rien n'est analysé. Il faut `rootfs` | RG-255 |
| Base périmée, sans réseau | Trivy échoue. Il réussit si on lui demande de garder sa base | RG-254 |
| Fichiers écrits hors du dossier prévu, pour un `package-lock.json`, un `pom.xml` et un `.jar`, téléchargement des bases compris | Aucun | RG-258 |
| Place prise au plus haut pendant l'installation d'une base | 2,2 Go pour les vulnérabilités, 3,5 Go pour la base Java, puis 1,6 Go une fois installée | RG-253, RG-291 |
| Arrêt brutal pendant un téléchargement | Environ 100 Mo de restes. Le scan suivant fonctionne, sans les supprimer | RG-258 |
| Connexions pendant un scan, base présente | Aucune pour un `package-lock.json` ou un `.jar`. Pour un `pom.xml`, les dépôts Maven publics, avec le nom des bibliothèques | RG-259, RG-285 |
| `pom.xml` sans réseau | 8 vulnérabilités au lieu de 9, sans avertissement | RG-283, RG-285 |
| `pom.xml` dont les versions sont dans le parent, copié seul | **0 vulnérabilité au lieu de 9**. Trivy donne la bibliothèque sans sa version | RG-282, RG-283 |
| Le même, copié avec son parent | 9, comme à son emplacement d'origine | RG-282 |

**Conséquence de RG-291 :** pour un premier scan de `.jar`, il faut environ 10,5 Go libres : 5,4 Go au plus haut pour les deux bases, et 5 Go préservés.

**Conséquence de RG-261 :** l'installeur passe d'environ 3 Mo à 40 Mo, et chaque mise à jour de l'appli télécharge de nouveau Trivy. La limite de 100 Mo d'`updater.exe` suffit.

egui sait sélectionner un texte à la souris d'un élément à l'autre (RG-281) : c'est prévu dans la version utilisée.

Restent à vérifier à la livraison 1 : sous Windows, la copie d'un fichier depuis `\\wsl.localhost`, un chemin avec accents, le temps de parcours d'un dossier WSL et la réaction de l'antivirus. Dans Docker, comment Trivy signale un dépôt Maven inaccessible (RG-283).

**Choix de la version.** En mars 2026, une version piratée de Trivy a été publiée ([avis officiel](https://github.com/aquasecurity/trivy/security/advisories/GHSA-69fq-xp46-6x23)). D'où une version fixée, contrôlée et changée seulement à la main. La 0.77.0, du 2026-12-01, est verrouillée sur GitHub (« immutable »).

## Dépendances prévues

| Élément | Pourquoi | Livraison |
|---|---|---|
| `trivy.exe` 0.77.0 (Apache 2.0) | Le scan. Sa licence est livrée avec lui | 1 |
| `rfd`, sous Windows seulement | Fenêtres de choix de Windows. Sans elle, il faudrait du code `unsafe`. À contrôler avant l'ajout : version figée et aucune bibliothèque réseau (RG-23) | 1 |
| `windows-sys`, deux parties de plus | Arrêter Trivy avec l'appli, même en cas de plantage (RG-257), et lire l'espace libre du disque (RG-291). Un peu de code `unsafe`, isolé dans `system/` | 1 |

`serde_json` sert déjà au JWT. Le CSV est écrit sans bibliothèque.

## Critères d'acceptation

**Automatiques, dans `make check`**

Un faux Trivy, petit programme de test, rejoue des réponses enregistrées avec le vrai : `make check` ne télécharge rien.

- [ ] Fichier accepté, puis refusé avec la liste. Copie identique, chemin retenu et original inchangé (RG-240, RG-241). `pom.xml` avec deux niveaux de parents, puis avec un parent absent (RG-282).
- [ ] Faux projet avec tous les dossiers ignorés, `build/libs`, `target` et `target/classes` : seuls les bons fichiers sont trouvés (RG-242, RG-243).
- [ ] Lien symbolique en boucle et dossier illisible (RG-244). Parcours annulé, puis remplacé par un autre (RG-245).
- [ ] Cases, « Tout sélectionner » et bouton désactivé (RG-246). Tag vide, valide et interdit (RG-247). Noms pour un module, un `build/libs` et un `target` (RG-248).
- [ ] Trois fichiers, dont un en échec au milieu : les deux autres ont un résultat, et jamais deux Trivy en même temps (RG-249).
- [ ] Messages enregistrés de Trivy : étape, Mo, pourcentage et temps écoulé (RG-250). 1 500 lignes : les 1 000 dernières restent, aucune dans `logs/` (RG-251).
- [ ] Base Java demandée seulement avec un `.jar` (RG-252). Accord demandé la première fois avec les trois tailles, pas ensuite, et refus sans téléchargement (RG-253).
- [ ] Mise à jour de la base ratée, avec puis sans ancienne base (RG-254).
- [ ] Réponses enregistrées pour un fichier sain, abîmé et sans bibliothèque : « Aucune vulnérabilité » seulement pour le premier (RG-255). Bibliothèque sans version, puis dépôt Maven inaccessible : « Incomplet » (RG-283).
- [ ] Annulation au deuxième fichier sur trois : premier résultat gardé, ancien résultat du deuxième gardé, troisième non lancé (RG-256).
- [ ] Commande lancée : dossiers dans `.cache/trivy/`, télémétrie et recherche de version coupées, variables `TRIVY_*` retirées, proxy gardé (RG-258 à RG-260). `pom.xml` : « Autoriser », « Scanner sans réseau », avec et sans « Ne plus afficher » (RG-285). Restes supprimés au lancement (RG-258).
- [ ] Tri des projets et des tags, dont `1.9` et `1.10` (RG-262). Colonnes et pire gravité (RG-263). Deux dossiers de même nom (RG-264).
- [ ] Même fichier avec le même tag, puis un autre (RG-265). Original modifié : « Rescanner » donne l'ancien contenu, « Mettre à jour » le nouveau (RG-266). Original supprimé (RG-267). Échec et annulation : ancienne copie et ancien résultat gardés (RG-288).
- [ ] Suppression d'une ligne, d'un projet et de tout, avec confirmation. L'original existe toujours (RG-268).
- [ ] Vulnérabilité en double comptée une fois (RG-269).
- [ ] Ordre, repli et `Échap` (RG-270). Versions proposées avec plusieurs branches corrigées, `10.1.9` et `10.1.10`, et sans correctif (RG-271). Filtre et compteurs (RG-272). Clic sur l'identifiant : lien copié et message, rien dans la cloche (RG-273). Texte sélectionné sur deux lignes, puis copié, sans repli ni lien copié (RG-281). Ouvrir un second résultat libère le premier (RG-284).
- [ ] CSV filtré, dans l'ordre, avec les deux séparateurs (RG-274). Accents, guillemets, retour à la ligne et formule (RG-275). Écriture impossible (RG-276).
- [ ] Fermer et rouvrir : tout est là. « Tout effacer » : plus rien, sauf les bases (RG-277). Résultat abîmé (RG-278).
- [ ] Une notification pour une série, lue au retour sur la fenêtre (RG-279, RG-31 à RG-33, RG-35, RG-67).
- [ ] Réglages : version, dates, boutons désactivés pendant un scan (RG-280). Tailles égales à celles du disque, dans l'outil et par projet (RG-286, RG-289). Nettoyage de chaque poste et ce qui reste possible ensuite (RG-287). Un fichier très lourd parmi cent : premier de la liste, puis supprimé seul (RG-294).
- [ ] Chaque réglage change la commande du scan suivant, et reste après redémarrage (RG-290, RG-36).
- [ ] Espace libre simulé juste au-dessus et juste en dessous de la limite, avec et sans base à télécharger, puis qui diminue au milieu d'une série (RG-291). Message, puis consultation et nettoyage possibles (RG-292).
- [ ] Fermeture et mise à jour pendant un scan : confirmation (RG-06, RG-53).

**Automatique, dans `make build`**

- [ ] Une empreinte de `trivy.exe` changée exprès fait échouer le build (RG-261). Trivy et sa licence sont dans l'installeur et le `.zip`, et la désinstallation les retire.

**À la main, sous Windows**

- [ ] Un vrai projet dans WSL, puis un sur le disque Windows : fichier, dossier et rescan (RG-240, RG-266).
- [ ] Premier téléchargement des deux bases : je vois toujours ce qui se passe (RG-250, RG-253).
- [ ] Pendant un scan : fenêtre fluide, aucune console. Appli fermée, puis tuée dans le gestionnaire des tâches : plus de `trivy.exe` (RG-257).
- [ ] Après des scans de chaque type, rien de Trivy dans `%LOCALAPPDATA%`, `%TEMP%` ni le dossier utilisateur (RG-258). « Ouvrir l'emplacement » ouvre le bon dossier (RG-293).
- [ ] Avec les bases présentes, un scan n'ouvre aucune connexion, sauf pour un `pom.xml` accepté (RG-259, RG-285).
- [ ] CSV ouvert dans Excel (RG-275). L'icône clignote (RG-34).
- [ ] Aspect dans les deux thèmes et les deux langues, à la taille minimale et au clavier.
- [ ] RAM de l'appli avec un gros résultat ouvert, puis fermé.

## Découpage

| Livraison | Contenu | Je peux vérifier | Statut |
|---|---|---|---|
| **1** | `trivy.exe` livré, onglet Trivy, scan d'un fichier, étapes et messages, annulation, espace occupé et espace libre, réglages liés au scan, confirmation de fermeture, liste simple des vulnérabilités (F-50, F-52, F-62, F-63, et F-58 dans l'outil) | Usage 1 : scanner un fichier dans WSL et voir ce que fait Trivy | Prévu |
| **2** | Dossier, choix des fichiers, tags, liste par projet, rescan, mise à jour, suppression, contenu gardé, liste des fichiers les plus lourds (F-51, F-53, F-54, F-57) | Usages 2 et 3 : scanner un projet, fermer, rouvrir, rescanner | Prévu |
| **3** | Détail complet, sélection à la souris et export CSV (F-55, F-56, F-61) | Filtrer, trouver la version à installer, copier un texte, exporter | Prévu |
| **4** | Notifications, bases et nettoyage dans les réglages (F-12, F-58) | Travailler dans un autre outil et être prévenu à la fin. Libérer de la place | Prévu |

## Hors périmètre

- API pour d'autres programmes
- Images Docker
- Secrets, licences et erreurs de configuration, que Trivy sait aussi chercher
- Corriger un fichier ou installer une version
- Scan automatique ou planifié
- Ignorer une vulnérabilité

## Décisions prises

| Sujet | Décision |
|---|---|
| Ce qui est scanné | Des fichiers et des dossiers. Pas d'images Docker |
| `trivy.exe` | Livré avec l'appli |
| Contenu gardé à la fermeture | Tout |
| Fichiers au départ | `package-lock.json`, `gradle.lockfile`, `pom.xml` et `.jar` |
| Rescanner un tag | Chaque fichier est copié dans l'appli. « Rescanner » reprend la copie, « Mettre à jour » reprend l'original grâce à son chemin |
| Espace occupé | Montré et expliqué dans l'outil et dans les réglages, fichier par fichier, avec de quoi nettoyer et ouvrir l'emplacement |
| Espace libre | Trivy ne démarre pas s'il doit rester moins de 5 Go |
| `pom.xml` | Copié avec ses parents. L'accès aux dépôts Maven est expliqué et demandé, avec « Ne plus afficher » |
| Aspect | Maquette validée le 2026-12-29 |
| Lien d'une vulnérabilité | Aspect de lien. Un clic le copie et affiche « Lien copié » |
| RAM | Un seul scan et un seul résultat ouvert à la fois |
| Sélection à la souris | Dans la première version, car egui le permet |
| Suivi | L'étape en cours est toujours visible, téléchargement des bases compris |
| API | Aucune |

## Questions ouvertes

Aucune.

## Validation

- [x] J'ai validé la fiche.
