# Fondations

**État :** fiche validée, livraisons 1 à 3 faites. Livraison 4 sans contenu et F-02 supprimée (ADR 0010). Livraison 5 faite, réduite aux tests de confidentialité et aux mesures. Livraison 6 faite (ADR 0012). Livraison 7 faite (ADR 0013), première version publiée : 0.6.0.

Les numéros `F-` et `RG-` ne changent pas d'une version à l'autre : les nouveaux sont ajoutés à la suite, d'où l'ordre irrégulier. RG-29 et RG-58 ont été supprimées et ne sont pas réutilisées.

## But

Avoir une appli presque vide mais saine : elle s'ouvre, on passe d'un outil à l'autre, elle se règle, s'installe et se met à jour, et elle respecte déjà les règles de confidentialité et de performance. Chaque outil suivant s'ajoute ensuite sans revoir la structure.

Cette étape n'apporte aucun outil utile. Elle sert à vérifier la base avant de construire dessus.

## Fonctionnalités

| N° | Fonctionnalité | Version | Statut |
|---|---|---|---|
| **F-01** | Fenêtre redimensionnable, avec un menu réductible aux icônes et l'outil choisi à droite | Première | Fait |
| **F-02** | Outil d'exemple, retiré quand le JWT est prêt | Première | Supprimée |
| **F-03** | Traitement long en arrière-plan, avec état affiché et annulation | Première | Fait |
| **F-04** | Messages d'erreur communs à tous les outils | Première | Fait |
| **F-05** | Style de base commun : espacements, boutons, champs | Première | Fait |
| **F-06** | Commandes `make check` et `make build`, dans Docker | Première | Fait |
| **F-07** | Contrôles automatiques à chaque envoi de code (GitHub Actions) | Première | Fait |
| **F-08** | Thèmes clair et sombre, sur un schéma commun | Première | Fait |
| **F-10** | Page Réglages | Première | Fait |
| **F-11** | Écran d'accueil, avec la liste des outils | Première | Fait |
| **F-12** | Notifications : fin d'un traitement lancé dans un autre outil | Première | Fait |
| **F-13** | Contenu gardé ou effacé à la fermeture, au choix | Première | Fait |
| **F-14** | Journal quotidien dans `./logs` | Première | Fait |
| **F-15** | Installeur sans droits administrateur | Première | Fait |
| **F-16** | Mise à jour depuis les réglages, avec recherche automatique au choix | Première | Fait |
| **F-17** | Tests unitaires, d'interface et de confidentialité | Première | Fait |
| **F-20** | Interface en français et en anglais | Première | Fait |
| **F-19** | Versions publiées par GitHub Actions, avec preuve d'origine | Première | Fait |
| **F-09** | Taille et position de la fenêtre mémorisées | Plus tard | Fait |
| **F-18** | Thèmes ajoutés par fichier, puis thème personnalisé dans les réglages | Plus tard | Fait |

Statuts : Prévu, En cours, Fait.

## Règles de gestion

### Fenêtre et navigation

- **RG-01** : à l'ouverture, aucun outil n'est affiché. L'accueil présente les outils et je choisis.
- **RG-02** : l'outil affiché est toujours repérable dans le menu, et pas seulement par la couleur.
- **RG-04** : la fenêtre s'ouvre en 1100 × 720, se redimensionne librement et ne descend pas sous 900 × 600. À cette taille minimale, rien n'est coupé ni superposé, menu ouvert ou réduit.
- **RG-26** : un bouton réduit le menu aux icônes, et le rouvre. Réduit, le nom de l'outil s'affiche au survol. L'état du menu est retenu d'une ouverture à l'autre.
- **RG-27** : un clic sur le logo ramène à l'accueil, sans rien perdre ni arrêter.
- **RG-05** : une seule fenêtre par dossier d'installation. Relancer l'appli depuis le même dossier ramène au premier plan celle qui est ouverte. Deux dossiers différents, par exemple prod et dev, tournent en même temps sans rien partager. Le verrou est en mémoire (mutex nommé de Windows, dont le nom dépend du dossier) : aucun fichier n'est créé.

### Fermeture et contenu gardé

- **RG-03** : changer d'outil ne perd pas ce qui est saisi. À la fermeture, le contenu est gardé ou effacé selon le réglage. Le contenu gardé est écrit en clair dans le dossier de l'appli : c'est à l'utilisateur de protéger ce dossier.
- **RG-28** : chaque outil déclare les champs qu'il garde. Un champ non déclaré n'est pas gardé. Le cas des clés et des mots de passe est décidé dans la fiche de chaque outil.
- **RG-30** : passer le réglage sur « Tout effacer » supprime tout de suite ce qui était gardé sur le disque.
- **RG-06** : si un traitement est en cours, fermer la fenêtre demande confirmation, en nommant les outils concernés. « Fermer » arrête **tout**, programmes lancés par l'appli compris. « Annuler » ne change rien. Sans traitement en cours, l'appli se ferme sans question.

### Traitements longs

- **RG-07** : un traitement qui peut dépasser 100 ms ne s'exécute jamais sur le fil de l'interface.
- **RG-08** : pendant un traitement, l'outil affiche qu'il travaille et propose « Annuler ». Le reste de l'appli reste utilisable.
- **RG-09** : un outil n'a qu'un traitement en cours à la fois, et son bouton de lancement est désactivé pendant ce temps. Plusieurs outils peuvent travailler en même temps.
- **RG-10** : après une annulation, aucun résultat n'est affiché, même s'il arrive en retard.
- **RG-11** : « terminé », « annulé » et « échoué » sont trois états différents à l'écran.

### Erreurs et notifications

- **RG-16** : une erreur prévue s'affiche dans l'outil concerné, dans la langue de l'interface : ce qui s'est passé et quoi faire.
- **RG-31** : quand un traitement se termine ou échoue alors que je suis ailleurs dans l'appli, un message apparaît quelques secondes, en bas à droite. Cliquer dessus ouvre l'outil concerné.
- **RG-32** : le message rejoint ensuite un panneau, ouvert par une cloche qui affiche le nombre de notifications non lues. Le panneau garde les 50 dernières, jusqu'à la fermeture.
- **RG-33** : dans le menu, l'icône d'un outil indique s'il travaille ou s'il a un résultat non vu, même menu réduit.
- **RG-34** : si la fenêtre est réduite ou derrière une autre, son icône clignote dans la barre des tâches. Pas de notification Windows : elle demanderait d'inscrire l'appli dans le système.
- **RG-35** : une annulation que j'ai demandée ne crée pas de notification.
- **RG-17** : si l'affichage ne peut pas démarrer (OpenGL absent, par exemple), un message Windows l'explique. L'appli ne se ferme jamais sans rien dire au démarrage.

### Réglages et thèmes

- **RG-36** : un réglage s'applique tout de suite et reste après redémarrage.
- **RG-37** : si le fichier de réglages est absent ou illisible, l'appli démarre avec les valeurs par défaut. Un fichier illisible est signalé et mis de côté, pas écrasé.
- **RG-38** : le thème se choisit entre clair et sombre. Au tout premier lancement, l'appli prend celui de Windows.
- **RG-39** : un thème est une liste de couleurs nommées par leur **rôle**. Aucune couleur n'est écrite ailleurs dans le code, outils compris.
- **RG-40** : dans chaque thème livré, le texte a un contraste d'au moins 4,5 avec son fond.

### Langues

- **RG-59** : l'interface existe en français et en anglais. Au premier lancement, elle suit la langue de Windows : français si Windows est en français, anglais dans tous les autres cas. Elle se change ensuite dans les réglages.
- **RG-60** : aucun texte affiché n'est écrit directement dans le code. Chaque langue a son fichier, intégré à l'exe, et `make check` échoue si un texte manque dans l'une des deux.
- **RG-61** : le journal est toujours en anglais, pour rester identique d'un PC à l'autre.

### Fichiers et journal

- **RG-13** : l'appli n'écrit **jamais** hors de son dossier, y compris ses fichiers temporaires et ceux des programmes qu'elle lance. Seule exception : un export dont je choisis l'emplacement. L'installeur a ses propres règles (RG-46), et les caches de Windows et du pilote graphique échappent à son contrôle.
- **RG-41** : si son dossier n'est pas modifiable, l'appli l'annonce, démarre quand même et n'enregistre rien.
- **RG-42** : le journal change de fichier chaque jour, à minuit heure locale. Les fichiers de plus de 14 jours sont supprimés (durée réglable).
- **RG-43** : le journal contient les démarrages, les arrêts, les traitements (outil, durée, état final) et les erreurs. Il ne contient jamais de texte saisi, collé ou produit.
- **RG-44** : lors d'un plantage, le journal note l'endroit du code, sans le message d'origine : en Rust, ce message peut citer le texte traité.

### Confidentialité

- **RG-12** : l'appli n'ouvre elle-même aucune connexion réseau et n'ouvre pas le navigateur. Il y a deux exceptions, toutes deux dans un programme séparé : la mise à jour (`updater.exe`) et Trivy.
- **RG-45** : `updater.exe` ne contacte que les serveurs de GitHub, liste écrite dans le code, et n'envoie rien d'autre que la demande de version. Trivy n'est lancé qu'à ma demande, et ses accès réseau sont définis dans sa fiche.
- **RG-14** : l'appli ne lit le presse-papiers que si je colle, et n'y écrit que si je copie.
- **RG-15** : un message d'erreur ou une notification ne contient jamais le texte saisi ou collé.

### Installation et mises à jour

- **RG-46** : l'installeur ne demande pas de droits administrateur et propose un dossier de mon compte. Hors de ce dossier, il ne crée que le raccourci du menu Démarrer et l'entrée de désinstallation de Windows.
- **RG-47** : désinstaller retire l'appli, et demande s'il faut aussi supprimer réglages, contenu gardé, journaux et cache.
- **RG-48** : une version sans installation est aussi livrée (`.zip`). Elle se comporte de la même façon.
- **RG-49** : les réglages permettent de chercher une mise à jour tout de suite, et de choisir la recherche automatique : jamais (par défaut), ou au démarrage, une fois par jour au plus.
- **RG-50** : la recherche automatique ne fait qu'annoncer une version. Rien n'est téléchargé ni installé sans un clic.
- **RG-51** : une mise à jour vient uniquement des versions publiées du dépôt officiel, en HTTPS, et n'est installée que si son empreinte est celle annoncée par GitHub. Sinon, le fichier est supprimé et la version en place ne change pas.
- **RG-52** : une mise à jour garde les réglages et le contenu. Si l'installation échoue, l'ancienne version est remise en place.
- **RG-53** : si un traitement est en cours, installer une mise à jour demande la même confirmation que la fermeture (RG-06).
- **RG-54** : sans réseau, ou si GitHub est bloqué, le message le dit et l'appli continue normalement.

### Structure du code

- **RG-18** : un outil tient dans son propre dossier. L'ajouter ou le retirer ne touche que ce dossier et la liste des outils.
- **RG-19** : la logique d'un outil ne dépend pas d'egui et se teste sous Linux.
- **RG-20** : un outil n'utilise jamais le code d'un autre outil. Ce qui est partagé va dans une partie commune.

### Compilation et contrôles

- **RG-21** : `make build` produit l'appli, le programme de mise à jour, l'installeur et le `.zip`. Les exe n'ont besoin que des DLL fournies par Windows.
- **RG-22** : `make check` vérifie le formatage, le lint, les tests et les dépendances. Un seul échec fait échouer la commande.
- **RG-23** : `make check` échoue si une bibliothèque réseau connue entre dans les dépendances de l'appli, ou si son code utilise le réseau de Rust (`std::net`). Le programme de mise à jour est contrôlé à part.
- **RG-24** : les versions des bibliothèques et de l'image Docker sont figées.
- **RG-25** : tout passe par Docker. Seul le dossier du projet est monté dans le conteneur, et les fichiers produits m'appartiennent.

### Publication

- **RG-55** : une version n'est construite et publiée que par GitHub Actions, à partir d'un tag git. Aucun exe compilé sur mon PC n'est publié.
- **RG-56** : chaque fichier publié a une attestation GitHub, qui prouve de quel dépôt, de quel commit et de quel workflow il vient. Le `README.md` donne la commande pour la vérifier (`gh attestation verify`).
- **RG-57** : une version publiée est verrouillée (« immutable release ») : ni ses fichiers ni son tag ne peuvent être changés ensuite.

## Dossier de l'appli

```text
NgBlays-DevToolBox/
├── NgBlays-DevToolBox.exe   l'appli, sans réseau
├── updater.exe              mise à jour, séparée car elle utilise le réseau
├── settings.toml            réglages, lisibles et modifiables à la main
├── session/                 contenu gardé, en clair
├── cache/                   fichiers temporaires et téléchargements
└── logs/                    un fichier par jour : 2026-12-27.log
```

`cache/` peut être supprimé à tout moment sans rien perdre d'utile. Les dossiers sont créés au besoin.

## Écrans et parcours

**Accueil, menu ouvert**

```text
┌──────────────────┬──────────────────────────────────────┐
│ ◆ NgBlays    [«] │  Choisis un outil              🔔 0  │
│                  │                                      │
│   ▣ Exemple      │  ┌────────────┐                      │
│                  │  │ ▣          │                      │
│                  │  │ Exemple    │                      │
│                  │  │ Compte les │                      │
│                  │  │ lignes     │                      │
│   ⚙ Réglages     │  └────────────┘                      │
│   v0.1.0         │                                      │
└──────────────────┴──────────────────────────────────────┘
```

**Outil affiché, menu réduit, notification d'un autre outil** (Trivy et JWT servent d'illustration)

```text
┌────┬────────────────────────────────────────────────────┐
│ ◆  │  JWT                                         🔔 1  │
│[»] │                                                    │
│▌▣  │  [ contenu de l'outil, avec son propre menu        │
│ ▤• │    à gauche s'il en a un ]                         │
│    │                                                    │
│    │                     ┌────────────────────────────┐ │
│ ⚙  │                     │ ✔ Trivy : scan terminé     │ │
│    │                     │   Voir le résultat         │ │
└────┴─────────────────────┴────────────────────────────┴─┘
```

**Réglages**

| Groupe | Réglage | Par défaut |
|---|---|---|
| Apparence | Thème : clair, sombre | Celui de Windows |
| Apparence | Langue : français, anglais | Celle de Windows, sinon anglais |
| À la fermeture | Garder le contenu, ou tout effacer | Garder |
| Journal | Durée de conservation, bouton « Ouvrir le dossier » | 14 jours |
| Mises à jour | Recherche automatique : jamais, au démarrage | Jamais |
| Mises à jour | « Chercher maintenant », puis « Installer » si une version existe | |
| À propos | Version, dossier de l'appli | |

**L'outil d'exemple** compte les lignes et les caractères du texte collé. L'analyse est volontairement ralentie à quelques secondes, pour essayer l'attente, l'annulation, la fermeture et les notifications. Un texte vide donne une erreur prévue.

| État | Ce que je vois |
|---|---|
| Vide | Une phrase qui dit quoi faire |
| En cours | Un indicateur d'activité et « Annuler » |
| Terminé | Le nombre de lignes et de caractères |
| Annulé | « Analyse annulée », sans résultat |
| Erreur | Le message, et le texte saisi toujours présent |

Tout est utilisable au clavier : `Tab` pour se déplacer, `Entrée` ou `Espace` pour activer.

## Schéma des thèmes

Un thème est un fichier TOML. Les deux thèmes livrés sont intégrés à l'exe et suivent le même schéma que les futurs thèmes ajoutés.

| Rôle | Usage |
|---|---|
| `background`, `surface`, `surface_hover` | Fenêtre, panneaux et champs, élément survolé |
| `text`, `text_muted` | Texte principal, aides et libellés secondaires |
| `border` | Séparations et contours |
| `accent`, `text_on_accent` | Bouton principal, sélection, outil affiché |
| `success`, `warning`, `error`, `info` | États et notifications |

Un thème contient aussi un nom, une base (`light` ou `dark`) et un numéro de version du schéma. Un rôle manquant prend la valeur du thème livré de même base : ajouter un rôle plus tard ne casse donc pas les thèmes existants.

## Tests

Quatre niveaux, du plus rapide au plus réaliste.

| Niveau | Ce qu'il vérifie | Où |
|---|---|---|
| **1. Logique** | Analyse, états d'un traitement, réglages, thèmes, langues, journal, contrôle des mises à jour. L'horloge et le dossier sont remplaçables, pour tester « minuit » sans attendre | `make check` |
| **2. Interface sans fenêtre** | Clics et textes affichés : accueil, menu réduit, réglages, confirmation de fermeture, notifications. Avec `egui_kittest`, l'outil de test d'egui | `make check` |
| **3. Confidentialité** | L'appli compilée pour Linux déroule un parcours complet sous `strace`, qui note chaque connexion et chaque fichier ouvert en écriture. Échec si une connexion Internet est tentée ou si un fichier est écrit hors du dossier | `make check` |
| **4. Exe Windows** | Le vrai exe démarre, crée ses fichiers au bon endroit, n'ouvre aucune connexion et se ferme sans laisser de processus. Installation, mise à jour et désinstallation | GitHub Actions, sur Windows |

**Ce qui a été vérifié pour RG-12.** Lire la liste des DLL de l'exe ne prouve rien : même un programme Rust qui affiche seulement « ok » importe les fonctions réseau de Windows, exactement comme un programme qui se connecte. Il faut donc observer l'appli pendant qu'elle tourne. Un essai de `strace` dans Docker a bien repéré une connexion et une écriture hors du dossier.

**Limites.** Le niveau 3 ne voit pas le code propre à Windows, d'où le niveau 4. Celui-ci dépend d'un affichage OpenGL sur les machines de GitHub, à confirmer à la livraison 1. L'aspect et la fluidité restent jugés à la main.

## Données

| Donnée | En mémoire | Sur le disque |
|---|---|---|
| Champ que l'outil déclare garder | Jusqu'à « Effacer » ou la fermeture | `session/`, en clair, si le réglage est « Garder » |
| Autre champ | Jusqu'à « Effacer » ou la fermeture | Jamais |
| Notifications | Jusqu'à la fermeture | Jamais |
| Réglages | Pendant l'utilisation | `settings.toml` |
| Journal | Non | `logs/`, 14 jours |
| Mise à jour téléchargée | Non | `cache/`, supprimée après installation |

« Effacer » vide aussi l'historique d'annulation du champ et sa copie dans `session/`. La protection renforcée des clés et mots de passe en mémoire sera définie avec le JWT.

## Erreurs et limites

| Cas | Comportement |
|---|---|
| Texte vide | Message : « Colle un texte avant de lancer l'analyse. » |
| OpenGL absent | Message Windows, puis fermeture (RG-17) |
| Dossier non modifiable | Bandeau : « Réglages, contenu et journal ne seront pas enregistrés. » (RG-41) |
| `session/` illisible (fichier abîmé) | L'appli démarre vide et l'annonce |
| Disque plein | L'enregistrement échoue avec un message, l'appli continue |
| Mise à jour : pas de réseau, empreinte différente, échec | Message, version actuelle conservée (RG-51, RG-52, RG-54) |
| Texte très gros | Vérifié jusqu'à 1 Mo. Au-delà, rien n'est garanti à cette étape |

Le champ de texte standard d'egui met en page tout son contenu : 1 Mo peut donc le ralentir. L'outil d'exemple sert à le mesurer tôt. Si ça fige, on décide quoi faire avant Ansible Vault, sans construire ici l'éditeur du bloc-notes.

## Performance

Le budget de [projet.md](../projet.md) s'applique. Points sensibles ici :

- **RAM < 50 Mo** : la démo était à 40 Mo au repos, la marge est donc faible.
- **Ouverture < 0,5 s** : la démo était sous 1 s, sans mesure plus précise. La recherche de mise à jour et le nettoyage du journal passent après l'affichage.
- **CPU à 0 % au repos** : l'interface ne se redessine que si quelque chose change.

Mesures faites sur l'exe copié sur le disque Windows, jamais lancé depuis WSL.

## Critères d'acceptation

**Automatiques, dans `make check` ou `make build`**

- [x] Accueil, menu réduit et retour par le logo (RG-01, RG-02, RG-26, RG-27).
- [x] Texte conservé en changeant d'outil, gardé ou effacé à la fermeture, et champ non déclaré absent du disque (RG-03, RG-28, RG-30).
- [x] Confirmation seulement si un traitement est en cours, à la fermeture comme avant une mise à jour (RG-06, RG-53).
- [x] Analyse, texte vide, annulation et résultat arrivé en retard (RG-09 à RG-11, RG-16).
- [x] Notification si je suis ailleurs, aucune si je suis sur l'outil ou si j'ai annulé (RG-31 à RG-33, RG-35).
- [x] Réglages absents, abîmés et relus (RG-36, RG-37).
- [x] Contraste et rôles complets dans chaque thème, aucune couleur écrite hors des thèmes (RG-39, RG-40).
- [x] Mêmes textes présents dans les deux langues, et bon choix de langue pour un Windows en français, en anglais et en allemand (RG-59, RG-60).
- [x] Dossier non modifiable : l'appli démarre, avertit et n'enregistre rien (RG-41).
- [x] Changement de fichier à minuit et suppression après 14 jours (RG-42).
- [x] Un texte repère, saisi puis suivi d'une erreur et d'un plantage provoqué, n'apparaît nulle part dans `logs/`. Le journal est en anglais, quelle que soit l'interface (RG-15, RG-43, RG-44, RG-61).
- [x] Aucune connexion et aucune écriture hors du dossier pendant le parcours complet. Le test échoue bien si on ajoute exprès l'une ou l'autre (RG-12, RG-13).
- [x] Une bibliothèque réseau ajoutée exprès fait échouer `make check` (RG-22, RG-23).
- [x] Mise à jour refusée si le fichier est modifié ou vient d'une autre adresse (RG-45, RG-51).
- [x] La recherche automatique se fait une fois par jour au plus et ne télécharge rien. Sans réseau, un message le dit (RG-49, RG-50, RG-54).
- [x] La logique des outils compile et se teste sans egui (RG-19).
- [x] `make build` échoue si un exe demande une DLL non fournie par Windows (RG-21).
- [x] Après un build, aucun fichier du projet n'appartient à root (RG-25).

**Automatiques, sur Windows dans GitHub Actions**

- [x] L'exe démarre, n'ouvre aucune connexion, n'écrit que dans son dossier et ne laisse aucun processus (RG-06, RG-12, RG-13).
- [x] Un second lancement n'ouvre pas de deuxième fenêtre, y compris après un arrêt brutal. Deux copies dans deux dossiers s'ouvrent ensemble (RG-05).
- [x] Le contenu gardé est relu au démarrage suivant (RG-03).
- [x] Installation, mise à jour, retour en arrière et désinstallation. Le `.zip` démarre sans installation (RG-46 à RG-48, RG-52).

**À la première version publiée**

- [x] `gh attestation verify` réussit sur chaque fichier publié, et échoue sur un fichier modifié (RG-55, RG-56).
- [x] Remplacer un fichier d'une version publiée est refusé par GitHub (RG-57).

**À la main, sous Windows**

- [x] Aspect des deux thèmes, taille minimale dans les deux langues, redimensionnement et clavier (RG-04, RG-38).
- [x] Pendant une analyse, la fenêtre se déplace et le menu répond (RG-07, RG-08).
- [x] L'icône clignote dans la barre des tâches (RG-34).
- [x] Sans OpenGL, un message s'affiche (RG-17).
- [ ] Installation puis mise à jour sur un PC restreint, sans droits administrateur.
- [x] RAM, CPU, ouverture et collage de 1 Mo mesurés et notés ici. Le 2026-12-27, version 0.3.0 : RAM 47 Mo sur la page Réglages, CPU 0 % au repos, ouverture instantanée à l'œil, non chronométrée. Collage de 1 Mo : à mesurer avec le premier outil qui a un champ de texte (ADR 0010). Le 2026-12-31, version 0.35.0 : RAM 39 à 40 Mo après un redémarrage de l'appli, et 52,2 Mo après usage, au repos avec le bloc-notes ouvert sur une page. Ce léger dépassement du budget de 50 Mo est accepté. CPU 0 % au repos, ouverture rapide à l'œil, non chronométrée. 1 Mo puis 5 Mo collés dans le contenu d'un JWT : pas de gel visible, mais un traitement lent. Collés puis supprimés plusieurs fois : la RAM ne monte pas à chaque tour, sans redescendre complètement.

**À la relecture du code**

- [x] Presse-papiers, séparation des outils et versions figées (RG-14, RG-18, RG-20, RG-24).
- [ ] Je change seul un libellé et j'ajoute un outil vide en suivant le `README.md`.

## Découpage

| Livraison | Contenu | Je peux vérifier | Statut |
|---|---|---|---|
| **1** | Dépôt public, `README.md`, `LICENSE`, Docker, `make check`, `make build`, CI, fenêtre vide | L'exe s'ouvre sous Windows | Fait |
| **2** | Accueil, menu, structure des outils, thèmes et langues | La navigation, l'aspect et les deux langues | Fait |
| **3** | Dossiers à côté de l'exe, réglages, journal, fenêtre unique | Les réglages restent, les fichiers sont au bon endroit | Fait |
| **4** | Outil d'exemple, traitement en arrière-plan, erreurs, notifications, fermeture | L'attente, l'annulation, les alertes | Reportée |
| **5** | Contenu gardé, tests de confidentialité, mesures | Les contrôles passent, le budget est tenu | Fait |
| **6** | Installeur et `.zip` | L'installation sans droits administrateur | Fait |
| **7** | Publication par GitHub Actions avec attestation, programme de mise à jour | L'origine d'un fichier publié, le passage d'une version à la suivante | Fait |

Les tests d'une règle arrivent dans la même livraison que la règle.

## Hors périmètre

- JWT, Vault, Trivy et bloc-notes, même en version vide dans le menu
- Thèmes personnalisés (le schéma est prévu, pas l'écran)
- Notifications Windows et lancement au démarrage
- Éditeur pour gros textes
- Icône définitive, fournie plus tard

## Décisions prises

| Sujet | Décision |
|---|---|
| Dépôt | `win-dev-toolbox`, public sur GitHub, licence MIT |
| Nom de l'appli | « NgBlays - Dev ToolBox », icône standard en attendant |
| Navigation | Menu réductible aux icônes, et logo qui ouvre l'accueil |
| Thèmes | Clair et sombre, sur un schéma commun |
| Langues | Interface en français et en anglais, selon la langue de Windows. Documentation et commentaires en français, code en anglais |
| Réseau | Aucun dans l'appli, avec deux exceptions : la mise à jour et Trivy |
| Contenu gardé | En clair, dans le dossier de l'appli. À revoir plus tard |
| Instances | Une par dossier, avec un mutex nommé |
| Tests | Les quatre niveaux |
| Publication | Par GitHub Actions avec attestation, sans clé de signature |

## Questions ouvertes

Aucune.

## Validation

- [x] J'ai validé la fiche.
