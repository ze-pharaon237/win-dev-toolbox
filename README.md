# NgBlays - Dev ToolBox

Appli Windows de bureau qui regroupe de petits outils de développement et fonctionne en local : aucune donnée ne sort du PC. Écrite en Rust, avec egui.

**État :** quatre outils, JWT, Ansible Vault, Trivy et un bloc-notes. Un scan terminé pendant qu'on est ailleurs est signalé par une notification. L'appli s'ouvre sur un accueil, en français ou en anglais, avec un thème clair et un thème sombre. Elle garde ses réglages, tient un journal et se met à jour.

## Outils

- **JWT** : lire un token, avec ses dates lisibles et son expiration, en générer un à partir d'un JSON, le modifier, le signer et vérifier sa signature. Algorithmes : `HS…`, `RS…`, `PS…`, `ES…`, `EdDSA` et `none`, avec un secret ou une clé PEM. Chaque token a sa page, qui se renomme, se duplique et s'épingle, avec la liste des tokens qu'elle a contenus. Les pages sont enregistrées pendant le travail, et retrouvées à l'ouverture suivante si on choisit de les garder.
- **Ansible Vault** : coller un vault, fichier complet ou valeur `!vault` d'un YAML, et son mot de passe pour voir le texte clair. Modifier le texte ou le mot de passe met le vault à jour, et un texte seul donne un nouveau vault, lisible par `ansible-vault`. Un fichier YAML collé en entier donne la liste de toutes ses valeurs `!vault`, avec un mot de passe par vault ID : en modifier une ne change que son bloc. À la fermeture, le vault peut être gardé, au choix, avec son mot de passe chiffré par le compte Windows, en clair ou pas du tout. Les valeurs déchiffrées ne sont jamais gardées. Un secret se copie hors de l'historique du presse-papiers de Windows.
- **Trivy** : chercher les vulnérabilités connues des bibliothèques d'un `package-lock.json`, d'un `gradle.lockfile`, d'un `pom.xml` ou d'un `.jar`, choisi ou déposé dans la fenêtre, ou de tout un dossier, WSL compris. Les scans sont gardés par projet et par tag, avec une copie de chaque fichier : ils se relancent sans rien choisir de nouveau. Un résultat est rangé par bibliothèque, avec la version à installer. Il se filtre par gravité, se parcourt avec une recherche et s'exporte en CSV. L'étape en cours, les Mo reçus et les messages de Trivy sont visibles en direct. [Trivy](https://github.com/aquasecurity/trivy) est livré avec l'appli. Ses bases de vulnérabilités, 2 à 3,6 Go sur le disque, sont téléchargées avec ton accord. Elles se mettent à jour et se nettoient depuis les réglages, et l'espace occupé est toujours affiché.
- **Bloc-notes** : écrire, mettre en forme au mot près et retrouver ses notes à l'ouverture suivante. Elles sont listées à gauche, les épinglées en haut, et s'ouvrent dans des onglets. Une note supprimée reste dans la corbeille, 30 jours si on ne change rien. Gras, italique, souligné, barré, code, couleur, surlignage et taille se mettent avec un bouton, ou [en tapant quelques marques](docs/syntaxe-bloc-notes.md), rappelées par le bouton « ? », avec les gestes utiles. La note se range en accordéons, tâches, puces et blocs de code, placés les uns dans les autres, et « Aujourd'hui » ouvre l'accordéon du jour. Une vue ne montre que les tâches. Le code est coloré dans 24 langages, avec une taille de tabulation par bloc, et le JSON se remet en page. Un clic sur un lien le copie. La recherche ignore les accents et les majuscules, dans la note ou dans toutes. Une note, ou une sélection, s'exporte en `.md`, `.txt` ou `.json`. Un fichier `.md` ou `.txt` s'ouvre aussi, avec le bouton ou en le déposant dans la fenêtre : l'appli en importe une copie, ou le modifie sur place. Le Markdown collé est mis en forme. Un bouton montre le code source de la note, qui se modifie aussi. Chaque bouton a un raccourci, affiché quand on maintient `Alt`. Une note peut être chiffrée avec le compte Windows : son fichier est alors illisible ailleurs, et rien ne permet de la récupérer si le compte est perdu. Sous Windows 11, elle peut aussi demander le PIN, l'empreinte ou le visage avant de s'afficher. Tout est enregistré pendant la frappe. Un réglage permet de choisir soi-même le moment, pour les notes ou pour les fichiers : une copie de secours protège alors ce qui n'est pas encore enregistré.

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

Dans les réglages, « Rechercher maintenant », puis « Installer ». L'appli se ferme, se met à jour et se rouvre, en gardant les réglages. Si l'installation échoue, l'ancienne version est remise en place. Une recherche au démarrage, une fois par jour au plus, peut être activée : elle annonce une nouvelle version sans la télécharger.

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

Chaque élément affiché a son fichier, qui porte son nom. Tout est dans `crates/app/src/`.

| Je cherche | Où |
|---|---|
| Barre de titre, onglets, boutons de la fenêtre | `ui/components/title_bar.rs`, `title_bar_button.rs`, `window_buttons.rs` |
| Cloche et son panneau, message de fin d'un traitement, leur texte | `ui/components/notification_bell.rs`, `notification_message.rs`, `notification_text.rs` |
| Accueil, et la carte d'un outil | `ui/pages/home_page.rs`, `ui/components/tool_card.rs` |
| Page Réglages, son menu à gauche, et une de ses lignes | `ui/pages/settings_page.rs`, `ui/pages/settings_page/settings_menu.rs`, `ui/components/setting_row.rs` |
| Un bloc de réglages : son titre et sa carte | `ui/components/setting_block.rs` |
| Les réglages d'un outil | `tools/<outil>/ui/settings_group.rs` |
| Question à la fermeture, et une fenêtre de question en général | `ui/components/close_dialog.rs`, `dialog.rs` |
| JWT : panneau des pages, une de ses lignes, liste des anciens tokens | `tools/jwt/ui/pages_panel.rs`, `page_row.rs`, `old_tokens_list.rs` |
| Ansible Vault, barre du haut : état et « Effacer », puis mot de passe et vault ID | `tools/ansible_vault/ui/status_bar.rs`, `password_row.rs` |
| Ansible Vault : les deux blocs, bouton « Vault brut » ou « Valeur YAML », nom, couleurs | `tools/ansible_vault/ui/encrypted_block.rs`, `clear_block.rs`, `form_button.rs`, `name_row.rs`, `vault_colors.rs` |
| Ansible Vault, valeurs d'un YAML : liste, vue « YAML », mots de passe par vault ID | `tools/ansible_vault/ui/value_list.rs`, `clear_yaml.rs`, `label_passwords.rs` |
| Trivy : barre de la liste, fichiers à cocher, scan en cours | `tools/trivy/ui/file_bar.rs`, `files_to_scan.rs`, `progress_block.rs` |
| Trivy : liste des projets, une de ses lignes, résultat ouvert et sa barre, avec la recherche | `tools/trivy/ui/project_list.rs`, `scan_row.rs`, `result_block.rs`, `result_bar.rs` |
| Trivy, dans un résultat : filtre par gravité, bibliothèques et vulnérabilités, export CSV | `tools/trivy/ui/severity_filter.rs`, `library_list.rs` et `library_list/`, `export_dialog.rs` |
| Trivy : messages, espace occupé et date des bases, fichiers gardés du plus lourd au plus léger, questions | `tools/trivy/ui/trivy_messages.rs`, `space_panel.rs`, `kept_files_list.rs`, `questions.rs` |
| Trivy, dans les réglages : la ligne d'une base, et ce qu'annonce la fin d'un scan | `tools/trivy/ui/base_row.rs`, `scan_news.rs` |
| Bloc-notes : panneau des notes, onglets et tâches restantes, clic droit sur une note, corbeille, questions et risques du chiffrement, note verrouillée et demande du PIN, bouton « Enregistrer » | `tools/notepad/ui/notes_panel.rs`, `note_tabs.rs`, `note_menu.rs`, `trash_view.rs`, `confirmation.rs`, `encryption_question.rs`, `locked_note.rs`, `pin_request.rs`, `unsaved_question.rs`, `save_button.rs` |
| Bloc-notes : barre de mise en forme, aide « ? », barre du bas, messages, bande des onglets trop lourds | `tools/notepad/ui/formatting_bar.rs`, `help_bubble.rs`, `state_bar.rs`, `note_messages.rs`, `memory_band.rs` |
| Bloc-notes : menus de la barre, choix d'une date, d'un langage ou de la tabulation, lettres des raccourcis | `tools/notepad/ui/bar_menu.rs`, `day_picker.rs`, `language_menu.rs`, `shortcut_keys.rs` |
| Bloc-notes : bulle d'un lien, recherche dans la note et dans toutes, export, ouverture ou dépôt d'un fichier | `tools/notepad/ui/link_bubble.rs`, `search_bar.rs`, `search_everywhere.rs`, `export_dialog.rs`, `open_dialog.rs`, `dropped_file.rs` |
| Bloc-notes : vue des tâches, code source de la note, bloc de code agrandi, réglages | `tools/notepad/ui/task_view.rs`, `source_view.rs`, `enlarged_block.rs`, `settings_group.rs` |
| Bloc-notes, dans la note : flèches, cases, barre d'une citation et boutons d'une ligne ou d'un bloc, cadres des accordéons et des blocs, retraits | `tools/notepad/ui/note_editor/line_buttons.rs`, `card_frames.rs`, `line_room.rs` |
| Bloc-notes, dans la note : couleurs du code, clic sur un lien, résultats marqués | `tools/notepad/ui/note_editor/line_colors.rs`, `link_click.rs`, `found_marks.rs` |
| Bloc-notes : la note, son clavier, sa souris, son menu du clic droit, sa barre de défilement | `tools/notepad/ui/note_editor.rs`, et le dossier `note_editor/` |
| Champ de texte, son menu du clic droit, ses numéros de ligne, ses couleurs | `ui/components/text_field.rs`, et le dossier `text_field/` |
| Listes déroulantes : aller à un choix avec sa première lettre | `ui/components/first_letter.rs` |
| Boutons « Copier », « Coller » et cadenas d'un bloc, messages sous un champ | `ui/components/block_buttons.rs`, `field_messages.rs` |
| Texte à sélectionner d'une ligne à l'autre, message qui s'efface seul | `ui/components/selectable_text.rs`, `brief_message.rs` |
| Ligne d'un panneau, avec son épingle, et champ qui remplace un nom | `ui/components/list_row.rs`, `name_field.rs` |
| Autres éléments communs : bloc, carte et barre, séparation à tirer, bouton icône, pastille d'état, message, bandeau | `ui/components/` |
| Couleurs | `crates/app/themes/`, appliquées par `ui/theme.rs` |
| Police, tailles et espacements | `ui/style.rs` |
| L'affichage d'un outil | `tools/<outil>/ui/`, par exemple `tools/jwt/ui/token_block.rs` |
| Les règles d'un outil, sans affichage | `tools/<outil>/domain/` |
| Réglages, langues, journal, calculs, notifications, mises à jour, lecture des couleurs du code | `core/` |
| Fenêtre Windows, dossier de l'appli, instance unique, copie d'un secret, choix d'un fichier ou d'un dossier, espace libre, programme lancé par l'appli | `system/` |

### Ajouter un outil

1. Créer le dossier `crates/app/src/tools/<outil>/`. Il contient tout ce qui concerne l'outil : ses règles dans `domain/`, sans egui, son affichage dans `ui/` et ses textes dans les deux langues, déclarés avec `locale_texts!`.
2. Y implémenter le trait `Tool`, décrit dans `crates/app/src/tools/mod.rs` : icône, nom, description et affichage. Ses réglages et ce qu'il garde à la fermeture sont facultatifs, dans le même trait. Un calcul qui peut durer passe par `core/worker.rs`, et sa fin s'annonce avec `follow`, dans le même trait. Un message d'erreur passe par `ui/components/message.rs`.
3. Déclarer le module et ajouter l'outil à la liste `all()`, dans ce même fichier `mod.rs`.

L'accueil et la barre de titre l'affichent alors sans autre changement.

## Documentation

- [Projet](docs/projet.md) : but, contraintes, architecture et feuille de route.
- [Fondations](docs/cadrage/01-fondations.md) : règles et critères de la base commune.
- [JWT](docs/cadrage/02-jwt.md) : règles et critères de l'outil JWT.
- [Ansible Vault](docs/cadrage/03-ansible-vault.md) : règles et critères de l'outil Ansible Vault.
- [Trivy](docs/cadrage/04-trivy.md) : règles et critères de l'outil Trivy.
- [Bloc-notes](docs/cadrage/05-bloc-notes.md) : règles et critères de l'outil Bloc-notes, et [ses syntaxes](docs/syntaxe-bloc-notes.md).
- [Évolutions](docs/evol/README.md) et [corrections](docs/fix/README.md) : ce qui a changé depuis ces fiches.

## Licence

[MIT](LICENSE)
