# NgBlays - Dev ToolBox

Appli Windows de bureau qui regroupe de petits outils de développement et fonctionne en local : aucune donnée ne sort du PC. Écrite en Rust, avec egui.

**État :** quatre outils, JWT, Ansible Vault, Trivy et un bloc-notes. Un scan terminé pendant qu'on est ailleurs est signalé par une notification. L'appli s'ouvre sur un accueil, en français ou en anglais, avec un thème clair, deux thèmes sombres, et des thèmes personnalisés dont chaque couleur se choisit. Elle garde ses réglages, tient un journal et se met à jour.

## Outils

- **JWT** : lire un token, avec ses dates lisibles et son expiration, en générer un à partir d'un JSON, le modifier, le signer et vérifier sa signature. Algorithmes : `HS…`, `RS…`, `PS…`, `ES…`, `EdDSA` et `none`, avec un secret ou une clé PEM. Chaque token a sa page, qui se renomme, se duplique et s'épingle, avec la liste des tokens qu'elle a contenus. Les pages sont enregistrées pendant le travail, et retrouvées à l'ouverture suivante si on choisit de les garder.
- **Ansible Vault** : coller un vault, fichier complet ou valeur `!vault` d'un YAML, et son mot de passe pour voir le texte clair. Modifier le texte ou le mot de passe met le vault à jour, et un texte seul donne un nouveau vault, lisible par `ansible-vault`. Un fichier YAML collé en entier donne la liste de toutes ses valeurs `!vault`, avec un mot de passe par vault ID : en modifier une ne change que son bloc. À la fermeture, le vault peut être gardé, au choix, avec son mot de passe chiffré par le compte Windows, en clair ou pas du tout. Les valeurs déchiffrées ne sont jamais gardées. Un secret se copie hors de l'historique du presse-papiers de Windows.
- **Trivy** : chercher les vulnérabilités connues des bibliothèques d'un projet Node.js, Java, Python, Go, Rust, PHP, Dart, Swift ou Julia, à partir de son fichier de verrouillage (`package-lock.json`, `yarn.lock`, `pom.xml`, `requirements.txt`, `go.mod`…) ou d'un `.jar`. Le fichier est choisi ou déposé dans la fenêtre, ou cherché dans tout un dossier, WSL compris. Les scans sont gardés par projet et par tag, avec une copie de chaque fichier : ils se relancent sans rien choisir de nouveau. Les projets d'un même dossier sont groupés, et la liste se parcourt avec une recherche. Un résultat est rangé par bibliothèque, avec la version à installer. Il se filtre par gravité, se parcourt avec une recherche et s'exporte en CSV. L'étape en cours, les Mo reçus et les messages de Trivy sont visibles en direct. [Trivy](https://github.com/aquasecurity/trivy) est livré avec l'appli. Ses bases de vulnérabilités, 2 à 3,6 Go sur le disque, sont téléchargées avec ton accord. Elles se mettent à jour et se nettoient depuis les réglages, et l'espace occupé est toujours affiché.
- **Bloc-notes** : écrire, mettre en forme au mot près et retrouver ses notes à l'ouverture suivante. La liste de gauche a deux groupes, les notes ouvertes et toutes les notes, avec les épinglées en haut, et l'ordre se change à la souris. Une note supprimée reste dans la corbeille, 30 jours si on ne change rien. Gras, italique, souligné, barré, code, couleur, surlignage et taille se mettent avec un bouton, ou [en tapant quelques marques](docs/bloc-notes/saisie.md), rappelées par le bouton « ? », avec les gestes utiles. La note se range en accordéons, tâches, puces et blocs de code, placés les uns dans les autres, et « Aujourd'hui » ouvre l'accordéon du jour. Un autre bouton range les jours par date. Une vue ne montre que les tâches. Le code est coloré dans 24 langages, avec une taille de tabulation par bloc, et le JSON se remet en page. Un clic sur un lien le copie. La recherche ignore les accents et les majuscules, dans la note ou dans toutes. Une note, ou une sélection, s'exporte en `.md`, `.txt` ou `.json`. Un fichier `.md` ou `.txt` s'ouvre aussi, avec le bouton ou en le déposant dans la fenêtre : l'appli en importe une copie, ou le modifie sur place. Une note `.ngbmd` préparée ailleurs s'importe de la même façon, ou se colle. Le Markdown collé est mis en forme. Un bouton montre le code source de la note, qui se modifie aussi. Chaque bouton a un raccourci, affiché quand on maintient `Alt`. Une note peut être chiffrée avec le compte Windows : son fichier est alors illisible ailleurs, et rien ne permet de la récupérer si le compte est perdu. Elle peut aussi demander l'authentification Windows avant de s'afficher : le mot de passe du compte ou, sous Windows 11, le PIN, l'empreinte ou le visage. Tout est enregistré pendant la frappe. Un réglage permet de choisir soi-même le moment, pour les notes ou pour les fichiers : une copie de secours protège alors ce qui n'est pas encore enregistré.

## Installer

Les fichiers sont dans les [versions publiées](https://github.com/ze-pharaon237/win-dev-toolbox/releases). Aucun droit administrateur n'est nécessaire. Deux formes, avec la même appli :

- **Installeur**, `NgBlays-DevToolBox-<version>-setup.exe` : il propose le dossier `%LOCALAPPDATA%\Programs\ngblays-dev-toolbox`, des raccourcis dans le menu Démarrer et sur le bureau, puis de lancer l'appli. Elle se désinstalle depuis les Paramètres de Windows. Les réglages et les journaux restent, sauf si on coche leur suppression.
- **`.zip`**, `NgBlays-DevToolBox-<version>.zip` : à extraire où on veut, puis lancer `NgBlays-DevToolBox.exe`. Pour le retirer, supprimer le dossier.

Le dossier doit être sur un disque de Windows : depuis un dossier réseau ou WSL, Trivy ne fonctionne pas.

Aucun fichier n'est signé : Windows affiche un avertissement SmartScreen au premier lancement.

### Vérifier l'origine d'un fichier

Chaque fichier publié est construit par GitHub Actions, avec une attestation qui prouve de quel commit il vient. Avec [GitHub CLI](https://cli.github.com) :

```sh
gh attestation verify NgBlays-DevToolBox-<version>-setup.exe --repo ze-pharaon237/win-dev-toolbox
```

### Mettre à jour

Dans les réglages, rubrique « À propos », « Rechercher maintenant », puis « Télécharger et installer ». L'appli se ferme, se met à jour et se rouvre, en gardant les réglages. Si l'installation échoue, l'ancienne version est remise en place. Une recherche automatique peut être activée : à chaque démarrage, puis toutes les heures, toutes les 6 heures ou une fois par jour tant que l'appli est ouverte. Au choix, elle prévient seulement, ou télécharge d'abord la nouvelle version. L'installation attend toujours un clic.

### Changer de PC

Dans les réglages, rubrique « Données », « Sauvegarder… » met les réglages, les thèmes, les notes et les contenus conservés dans un seul fichier `.ngbbackup`. « Restaurer… » remplace toutes les données par celles d'une sauvegarde, puis rouvre l'appli. Avec un mot de passe, le fichier est chiffré. Il est obligatoire si une note ou un mot de passe d'Ansible Vault est chiffré : copié à la main, ce contenu serait illisible sur un autre PC. Si le mot de passe de la sauvegarde est oublié, elle est perdue.

La même rubrique remet tous les réglages à leur valeur par défaut, sans supprimer de fichier.

L'appli elle-même n'utilise jamais le réseau. Deux programmes à côté d'elle le font :

- `updater.exe` contacte GitHub, et seulement GitHub. Il n'envoie rien d'autre que sa demande.
- `trivy.exe` télécharge ses bases. Pour un `pom.xml`, et seulement si tu l'autorises, il demande aussi les dépendances aux dépôts Maven publics, ce qui leur envoie le nom et la version des bibliothèques.

## Fichiers de l'appli

L'appli n'écrit que dans son propre dossier, celui de l'exe. Seules exceptions : un export, et un fichier `.md` ou `.txt` que tu choisis de modifier sur place.

| Fichier ou dossier | Contenu |
|---|---|
| `settings.toml` | Réglages, modifiables à la main quand l'appli est fermée |
| `logs/` | Journal, un fichier par jour, jamais le texte saisi. Il se désactive et son niveau se choisit dans les réglages |
| `session/` | Contenu gardé d'une ouverture à l'autre, en clair : pages épinglées, ou gardées à la fermeture. Les secrets, les clés et le mot de passe d'Ansible Vault en font partie, sauf si on le refuse dans les réglages. Par défaut, ce mot de passe est chiffré par Windows, et donc à ressaisir sur un autre PC. La liste des scans de Trivy, les fichiers copiés et leurs résultats y sont toujours gardés, jusqu'à leur suppression dans l'outil. Les notes aussi, en clair sauf celles qui sont chiffrées, dans `session/notes/`, avec la corbeille dans `trash/` |
| `.cache/` | Fichiers temporaires, mise à jour téléchargée, et contenu du travail en cours, en clair lui aussi. À supprimer quand l'appli est fermée : seul un contenu pas encore gardé est perdu |
| `.restore/` | Données d'une restauration en attente, ou remplacées par elle. Supprimé à l'ouverture suivante |
| `.cache/trivy/` | Bases de Trivy, jusqu'à 3,6 Go. Elles se nettoient depuis l'outil ou les réglages, et seront téléchargées de nouveau au besoin |

## Développer

Il faut `make` et Docker, rien d'autre.

| Commande | Effet |
|---|---|
| `make check` | Vérifie le formatage, le lint, les tests, la confidentialité et les dépendances |
| `make check-ci` | La même chose sans les tests d'interface et de confidentialité, pour la CI |
| `make build` | Produit dans `dist/` les deux exe, `trivy.exe`, l'installeur et le `.zip` |
| `make build-app` | Produit seulement l'exe de l'appli, plus vite, pour un essai. Il est trois fois plus gros que celui d'une version, et moins optimisé |
| `make fmt` | Remet le code en forme |
| `make lock` | Met `Cargo.lock` à jour après un changement de version |
| `make clean` | Supprime `target/` et `dist/` |

Le premier lancement est long : il prépare l'image Docker et compile les bibliothèques.

La version de Trivy et son empreinte sont écrites dans `scripts/get-trivy.sh`. `make build` le télécharge une fois, et échoue si le fichier n'est pas celui attendu.

La version est écrite à un seul endroit, dans le `Cargo.toml` de la racine. Une PR doit l'augmenter, ou porter le label `sans-release`.

**Fusionner une PR sans ce label publie la version**, définitivement : une version publiée ne peut plus être modifiée. Le réglage « immutable releases » du dépôt doit être activé.

### Changer un texte

Les textes de l'appli sont dans `crates/app/locales/`, un fichier par langue. `make check` échoue si un texte manque dans l'une des deux.

Ceux de l'installeur sont dans `installer/texts.nsh`. S'il en manque un, c'est `make build` qui échoue.

### Trouver un élément de l'interface

Chaque élément affiché porte le nom de ce qu'on voit. C'est un fichier, ou un dossier s'il a des parties ou des tests : `mod.rs` y est alors le fichier principal. Tout est dans `crates/app/src/`.

| Je cherche | Où |
|---|---|
| Barre de titre, onglets, bouton « Mémoire » et son panneau, boutons de la fenêtre | `ui/components/title_bar/` |
| Cloche et son panneau, message de fin d'un traitement, leur texte | `ui/components/notifications/` |
| Accueil, et la carte d'un outil | `ui/pages/home_page.rs`, `ui/components/tool_card.rs` |
| Page Réglages : son menu à gauche, ses onglets, l'onglet « Couleurs », Apparence, Journal, Données, À propos et la réinitialisation | `ui/pages/settings_page/` : `settings_menu.rs`, `section_tabs.rs`, `colors_tab.rs`, `appearance_tab.rs`, `log_section.rs`, `about_section.rs`, `reset_dialog.rs` |
| Sauvegarder et restaurer : les deux lignes des réglages, puis leurs fenêtres | `ui/pages/settings_page/data_section/` |
| La liste des thèmes et le choix d'une couleur | `ui/pages/settings_page/themes/` |
| Une barre d'onglets | `ui/components/tab_bar/` |
| Un bloc de réglages : son titre, sa carte, une ligne ou un interrupteur, et un tableau. Les lignes communes à JWT et Ansible Vault | `ui/components/settings/` : `setting_block.rs`, `setting_card.rs`, `setting_row.rs`, `setting_table.rs`, `calculation_rows.rs` |
| Les réglages d'un outil | `tools/<outil>/ui/settings_group.rs`, ou le dossier `settings_group/` |
| Question à la fermeture, et une fenêtre de question en général | `ui/components/dialogs/` |
| JWT : panneau des pages, une de ses lignes, liste des anciens tokens | `tools/jwt/ui/pages/` |
| JWT : les blocs « Token », « En-tête », « Contenu » et « Signature », puis les dates | `tools/jwt/ui/blocks/`, `tools/jwt/ui/dates/` |
| Ansible Vault, barre du haut : état et « Effacer », puis mot de passe, ou un par vault ID | `tools/ansible_vault/ui/status_bar/` |
| Ansible Vault, « Chiffré » : le vault, bouton « Vault brut » ou « Valeur YAML », nom. Couleurs des deux blocs | `tools/ansible_vault/ui/encrypted_block/`, `vault_colors/` |
| Ansible Vault, « Clair » : le texte, ou les valeurs d'un YAML en liste ou dans le fichier complet | `tools/ansible_vault/ui/clear_block/` |
| Trivy : barre de la liste, fichiers à cocher, scan en cours | `tools/trivy/ui/files/` |
| Trivy : liste des projets, sa recherche, le titre d'un projet ou d'un groupe, une de ses lignes, résultat ouvert et sa barre, avec la recherche | `tools/trivy/ui/project_list/`, `result_block/` |
| Trivy, dans un résultat : filtre par gravité, bibliothèques et vulnérabilités, export CSV | `tools/trivy/ui/result_block/` |
| Trivy : messages, espace occupé et date des bases, fichiers gardés du plus lourd au plus léger, questions | `tools/trivy/ui/trivy_messages.rs`, `space_panel/`, `questions.rs` |
| Trivy, dans les réglages : la ligne d'une base, et ce qu'annonce la fin d'un scan | `tools/trivy/ui/settings_group/base_row.rs`, `tools/trivy/ui/scan_news.rs` |
| Bloc-notes : liste des notes et une de ses lignes, là où elle touche la page, clic droit sur une note, corbeille, confirmations, bande des notes ouvertes trop lourdes | `tools/notepad/ui/notes/` |
| Bloc-notes, barre du haut : ses trois parties, les boutons de la liste et les tâches restantes. Icônes en couleur | `tools/notepad/ui/top_bar.rs`, `color_icons.rs` |
| Bloc-notes : fenêtre « Ranger les jours » | `tools/notepad/ui/days_order_dialog.rs` |
| Bloc-notes : question et risques du chiffrement, choix entre Windows Hello et le mot de passe, note verrouillée | `tools/notepad/ui/encryption/` |
| Bloc-notes : barre de mise en forme et ses menus, choix d'une date, d'un langage ou de la tabulation | `tools/notepad/ui/formatting_bar/` |
| Bloc-notes : aide « ? », bulle d'un lien, barre du bas et caractères sélectionnés, messages, lettres des raccourcis, barre sous un titre, réglages et leurs tableaux de styles | `tools/notepad/ui/help_bubble/`, `link_bubble.rs`, `state_bar.rs`, `selected_count.rs`, `note_messages.rs`, `shortcut_keys.rs`, `heading_bar.rs`, `settings_group/` |
| Bloc-notes : recherche dans la note et dans toutes | `tools/notepad/ui/search/` |
| Bloc-notes : export, ouverture ou dépôt d'un fichier, bouton « Enregistrer », notes non enregistrées | `tools/notepad/ui/files/` |
| Bloc-notes : vue des tâches, code source de la note, bloc de code agrandi | `tools/notepad/ui/views/` |
| Bloc-notes, dans la note : flèches, cases, barre d'une citation et boutons d'une ligne ou d'un bloc, cadres des accordéons et des blocs, retraits | `tools/notepad/ui/note_editor/line_buttons.rs`, `card_frames.rs`, `line_room.rs` |
| Bloc-notes, dans la note : couleurs du code, clic sur un lien, résultats marqués | `tools/notepad/ui/note_editor/line_colors.rs`, `link_click.rs`, `found_marks.rs` |
| Bloc-notes : la note, son clavier, sa souris, son menu du clic droit, sa barre de défilement | `tools/notepad/ui/note_editor/` |
| Champ de texte du JWT et d'Ansible Vault : son clavier, sa souris, son menu du clic droit, ses numéros de ligne, ses couleurs, son `Ctrl` + `Z` | `ui/components/text_field/` |
| Listes déroulantes : aller à un choix avec sa première lettre | `ui/components/first_letter/` |
| Boutons « Copier », « Coller » et cadenas d'un bloc, bouton icône, bouton avec un menu, case à cocher, bouton qui masque le panneau de gauche | `ui/components/buttons/` |
| Message dans la page, sous un champ, qui s'efface seul, ou bandeau en haut | `ui/components/messages/` |
| Texte à sélectionner d'une ligne à l'autre, sélection gardée au clic droit | `ui/components/selection/` |
| Ligne d'un panneau, avec son épingle, et champ qui remplace un nom | `ui/components/list_row.rs`, `name_field.rs` |
| Choix groupés dans un seul cadre, comme « Texte » et « Base64 » | `ui/components/grouped_choice/` |
| Champ d'un mot de passe, qui n'affiche que des points | `ui/components/secret_field/` |
| Interrupteur, sélecteur de nombre avec `−` et `+` | `ui/components/switch/`, `number_picker/` |
| Barre de saisie : un champ et ses boutons dans un seul cadre, comme une recherche | `ui/components/input_bar/` |
| Barre du haut d'un outil et le trait entre ses parties, ligne avec une partie contre le bord droit | `ui/components/top_bar.rs`, `sides.rs` |
| Autres éléments communs : bloc, carte et barre, séparation à tirer, pastille d'état | `ui/components/` |
| Logo, icône de l'exe et de la fenêtre | `crates/app/assets/`, posés par `crates/app/build.rs` et `main.rs` |
| Couleurs générales et coloration du code, puis couleurs d'un outil | `crates/app/themes/`, `tools/<outil>/themes/`, appliquées par `ui/theme.rs` |
| Police, tailles et espacements | `ui/style.rs` |
| Zoom de toute l'appli, puis zoom de la note | `ui/app_zoom.rs`, `tools/notepad/ui/note_editor/zooming.rs` |
| L'affichage d'un outil | `tools/<outil>/ui/`, par exemple `tools/jwt/ui/blocks/token_block/` |
| Les règles d'un outil, sans affichage | `tools/<outil>/domain/` |
| Les tests d'un outil entier, et ce que tous les tests partagent | `tools/<outil>/tests/`, `test_bench/` |
| Réglages, langues, journal, calculs, notifications, mises à jour, sauvegarde et restauration, limites du zoom, lecture des couleurs du code | `core/` |
| Fenêtre Windows, authentification Windows, dossier de l'appli, instance unique, copie d'un secret, choix d'un fichier ou d'un dossier, espace libre, mémoire rendue à Windows, programme lancé par l'appli | `system/` |

### Ajouter un outil

1. Créer le dossier `crates/app/src/tools/<outil>/`. Il contient tout ce qui concerne l'outil : ses règles dans `domain/`, sans egui, son affichage dans `ui/` et ses textes dans les deux langues, déclarés avec `locale_texts!`.
2. Y implémenter le trait `Tool`, décrit dans `crates/app/src/tools/mod.rs` : icône, nom, description et affichage. Ses réglages et ce qu'il garde à la fermeture sont facultatifs, dans le même trait. Un calcul qui peut durer passe par `core/worker.rs`, et sa fin s'annonce avec `follow`, dans le même trait. Un message d'erreur passe par `ui/components/messages/message.rs`.
3. Déclarer le module et ajouter l'outil à la liste `all()`, dans ce même fichier `mod.rs`.

L'accueil et la barre de titre l'affichent alors sans autre changement.

## Documentation

- [Projet](docs/projet.md) : but, contraintes, architecture et feuille de route.
- [Fondations](docs/cadrage/01-fondations.md) : règles et critères de la base commune.
- [JWT](docs/cadrage/02-jwt.md) : règles et critères de l'outil JWT.
- [Ansible Vault](docs/cadrage/03-ansible-vault.md) : règles et critères de l'outil Ansible Vault.
- [Trivy](docs/cadrage/04-trivy.md) : règles et critères de l'outil Trivy.
- [Bloc-notes](docs/cadrage/05-bloc-notes.md) : règles et critères de l'outil Bloc-notes, avec [écrire dans l'appli](docs/bloc-notes/saisie.md) et [le format de ses fichiers](docs/bloc-notes/format-ngbmd.md).
- [Évolutions](docs/evol/README.md) et [corrections](docs/fix/README.md) : ce qui a changé depuis ces fiches.

## Licence

[MIT](LICENSE)
