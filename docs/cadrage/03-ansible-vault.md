# Ansible Vault

**État :** fiche validée. Aucune livraison commencée.

Les numéros suivent ceux du JWT et de ses ADR. Les règles communes ne sont pas répétées, seulement citées.

## But

En dev, je manipule parfois des mots de passe chiffrés avec Ansible Vault. Trois usages :

1. **Lire** : coller un vault, avec ou sans le nom de la variable, et son mot de passe, puis voir la valeur. Si le vault change, la valeur change.
2. **Créer** : obtenir un vault à partir d'un mot de passe et d'une valeur, avec ou sans nom de variable. Si la valeur change, le vault change.
3. **Tout convertir** : coller le contenu d'un fichier YAML et voir toutes ses valeurs, sans les traiter une à une.

**La compatibilité avec `ansible-vault` passe avant le reste.** Ce que l'outil produit est toujours lisible par Ansible. En lecture, il peut être plus souple.

L'outil peut recevoir de vrais secrets : rien n'est gardé après la fermeture.

## Fonctionnalités

| N° | Fonctionnalité | Version | Statut |
|---|---|---|---|
| **F-38** | Déchiffrer un vault : le contenu d'un fichier complet, ou une valeur seule | Première | Prévu |
| **F-39** | Chiffrer un texte, que `ansible-vault` sait relire | Première | Prévu |
| **F-40** | Modifier le texte clair : le vault suit | Première | Prévu |
| **F-41** | Lire et produire un bloc `!vault` indenté pour du YAML | Première | Prévu |
| **F-42** | Vault ID : l'étiquette est lue, gardée et modifiable | Première | Prévu |
| **F-43** | Copie d'un secret sans passer par l'historique du presse-papiers de Windows | Première | Prévu |
| **F-44** | Changer le mot de passe : le vault suit, comme avec `ansible-vault rekey` | Première | Prévu |
| **F-45** | Convertir en une fois toutes les valeurs `!vault` d'un fichier YAML collé | Première | Prévu |
| **F-46** | Ouvrir et enregistrer un fichier | Non | Supprimée |
| **F-47** | Plusieurs pages, gardées d'une ouverture à l'autre | Non | Supprimée |
| **F-48** | Cache chiffré pour libérer la mémoire quand l'outil n'est pas affiché | Première | Prévu |

Statuts : Prévu, En cours, Fait.

## Règles de gestion

### Lire

- **RG-175** : un vault collé dans « Chiffré » est reconnu même s'il est indenté, entouré de lignes vides, avec des fins de ligne Windows ou en majuscules.
- **RG-176** : le texte clair apparaît sans bouton, 300 ms après la dernière frappe dans le mot de passe.
- **RG-177** : l'empreinte contenue dans le vault est contrôlée avant tout affichage. Si elle ne correspond pas, aucun texte clair n'est affiché, et le message est « Mot de passe incorrect, ou vault modifié ». Le format ne permet pas de distinguer les deux cas.
- **RG-178** : les versions 1.1 et 1.2 sont lues, avec `AES256`. Une autre version ou un autre chiffrement est nommé dans un message « non pris en charge ».
- **RG-179** : un contenu déchiffré qui n'est pas du texte UTF-8 n'est pas affiché. Seule sa taille l'est, et il n'est pas modifiable.
- **RG-180** : un bloc YAML est reconnu avec ou sans nom, dans une liste ou non, avec `!vault |` ou `!vault |-`, commentaire compris. L'ancienne écriture `!vault-encrypted` est lue aussi.
- **RG-181** : si le texte collé contient plusieurs vaults, la liste de RG-204 s'affiche. Avant la livraison 3, un message donne leur nombre et demande d'en coller un seul.
- **RG-182** : un bloc écrit avec `>` au lieu de `|` est lu, avec un avertissement : Ansible ne sait pas le lire.

### Modifier et chiffrer

- **RG-183** : modifier le texte clair chiffre de nouveau, avec le mot de passe présent, après la même pause de 300 ms. « Copier » met à jour tout de suite. Chaque chiffrement tire un nouveau sel au hasard.
- **RG-184** : tant que le texte clair et le mot de passe sont ceux du vault collé, le vault affiché reste identique à l'original, au caractère près. Revenir aux deux valeurs de départ ramène aussi l'original. Un `git diff` ne montre donc que de vrais changements.
- **RG-185** : dans une page vide, saisir un texte clair et un mot de passe produit un vault. Sans mot de passe, rien n'est chiffré.
- **RG-186** : tant que le vault collé n'est pas ouvert, le mot de passe sert à l'ouvrir. Une fois ouvert, le texte clair reste affiché, et changer le mot de passe chiffre de nouveau avec le nouveau, après la même pause. L'état « Nouveau mot de passe » le signale, pour repérer une faute de frappe. Si le champ est vidé, le vault n'est plus copiable jusqu'à la saisie suivante.
- **RG-187** : chiffrer puis déchiffrer redonne exactement le même texte. L'outil n'ajoute ni ne retire aucun retour à la ligne à la fin.
- **RG-188** : un texte clair entièrement en fins de ligne Windows le reste, lignes ajoutées comprises. Une mention « CRLF » le signale.
- **RG-189** : pour une valeur YAML, un retour à la ligne à la fin du texte clair est gardé et signalé. C'est une cause courante de mot de passe refusé.
- **RG-190** : un vault collé dans « Clair » n'est pas chiffré une deuxième fois. Un message propose de le déplacer dans « Chiffré ».

### Forme du vault

- **RG-191** : le choix « Fichier » ou « Valeur YAML » change la présentation, sans chiffrer de nouveau. Il suit la forme du vault collé. Dans une page vide, c'est « Valeur YAML ».
- **RG-192** : une valeur YAML modifiée garde le nom et l'indentation du bloc collé, avec `!vault |`. Une nouvelle valeur a 10 espaces, comme avec `ansible-vault encrypt_string`. Le nom est facultatif : lettres, chiffres, `_`, `-` et `.` seulement.
- **RG-193** : l'étiquette du vault ID est affichée et gardée. La modifier ne change que la première ligne du vault : elle n'est pas protégée par le mot de passe. Avec une étiquette, le vault est en version 1.2, sinon en 1.1.
- **RG-194** : une étiquette ne contient que des caractères ASCII, sans `;`.

### Plusieurs valeurs dans un YAML

- **RG-204** : « Clair » devient une liste, dans l'ordre du fichier : numéro de ligne, nom et valeur de chaque bloc `!vault`. Un bloc mis en commentaire est ignoré.
- **RG-205** : toutes les valeurs sont déchiffrées en une fois. Au-delà d'une seconde, l'avancement s'affiche, par exemple « 120 sur 400 », avec « Annuler ».
- **RG-206** : une valeur impossible à déchiffrer affiche sa propre erreur et n'empêche pas les autres. L'état donne le total : « 48 valeurs déchiffrées sur 50 ».
- **RG-207** : modifier une valeur ne change que son bloc. Tout le reste du fichier est identique au caractère près : autres vaults, valeurs en clair, commentaires et indentation.
- **RG-208** : chaque valeur se copie seule. « Copier » dans « Chiffré » donne le YAML complet à jour. « Copier tout » dans « Clair » donne le même YAML avec les valeurs en clair, entre guillemets si besoin : Ansible y relit exactement les mêmes valeurs.
- **RG-209** : si le fichier contient plusieurs étiquettes, chacune a son mot de passe. Une valeur est essayée avec celui de son étiquette, puis avec les autres, comme le fait Ansible.
- **RG-214** : dans une liste, changer le mot de passe d'une étiquette ne chiffre de nouveau que si toutes ses valeurs sont ouvertes. Sinon, il sert à ouvrir celles qui manquent, et les autres gardent leur mot de passe. Essayer un deuxième mot de passe ne modifie donc jamais le fichier.
- **RG-215** : un bouton bascule « Clair » entre « Liste » (par défaut) et « YAML », le fichier complet avec les valeurs en clair. Le choix est retenu d'une ouverture à l'autre. La vue « YAML » est en lecture seule : une valeur se modifie dans la liste.

### Mot de passe

- **RG-195** : le mot de passe est masqué, avec un bouton pour l'afficher. Les espaces au début et à la fin sont retirés, comme le fait Ansible, et signalés. Un mot de passe vide ne chiffre rien.

### Confidentialité

- **RG-196** : rien n'est gardé après la fermeture. Le mot de passe n'est jamais écrit sur le disque, même chiffré. Le reste ne l'est que dans le cache chiffré de RG-210. Au sens de RG-28, aucun champ n'est déclaré.
- **RG-197** : changer d'outil ne perd rien, jusqu'à « Effacer » ou la fermeture.
- **RG-210** : quand je quitte l'outil avec plus de 1 Mo de contenu, ce contenu passe dans un cache chiffré, `.cache/ansible-vault/`, et la mémoire est libérée. Il est relu au retour. En dessous de 1 Mo, rien n'est écrit.
- **RG-211** : la clé du cache est tirée au hasard à chaque lancement et n'existe qu'en mémoire. Après un plantage, plus personne ne peut lire ce cache, pas même l'appli.
- **RG-212** : le cache est supprimé au retour dans l'outil, avec « Effacer » et à la fermeture. Après un plantage, il est supprimé au lancement suivant, même si l'outil n'est pas ouvert.
- **RG-213** : si le cache ne peut pas être écrit (disque plein, dossier non modifiable), le contenu reste en mémoire. Un cache abîmé est signalé par un message, et la page est vide.
- **RG-198** : une copie du texte clair est exclue de l'historique du presse-papiers de Windows (`Win` + `V`) et de sa synchronisation. Cela vaut pour le bouton, `Ctrl` + `C`, « Couper » et le menu du clic droit.
- **RG-199** : à la fermeture, l'appli prévient si le texte clair ou le mot de passe a changé depuis la dernière copie du vault. « Fermer » continue, « Annuler » laisse l'appli ouverte. Dans les autres cas, l'outil ne demande rien.
- **RG-200** : « Effacer » vide tous les champs, mot de passe et historique d'annulation compris.

### Affichage

- **RG-201** : l'état est toujours visible, en toutes lettres, avec une couleur et une icône.

| État | Quand | Couleur |
|---|---|---|
| Mot de passe manquant | Un vault ou un texte clair, sans mot de passe | Bleu |
| Déchiffré | L'original est affiché, non modifié. Pour une liste, le total (RG-206) | Vert, ou orange si une valeur manque |
| Chiffré | Nouveau vault, ou texte clair modifié, à jour | Vert |
| Nouveau mot de passe | Le vault affiché n'a plus le mot de passe de l'original (RG-186, RG-214) | Orange |
| Pas à jour | Pendant un calcul | Orange |
| Impossible à déchiffrer | Mauvais mot de passe, vault abîmé ou non pris en charge. La raison est donnée | Rouge |

- **RG-202** : « Chiffré » ne se modifie pas à la main. Coller remplace tout son contenu, et « Copier » le prend en entier.
- **RG-203** : la limite est de 1 Mo de texte clair, et de 5 Mo pour le texte collé dans « Chiffré » : un vault est quatre fois plus gros que son contenu. Au-delà, le collage est refusé avec un message, et le champ ne change pas.

### Règles du JWT qui valent aussi ici

Elles s'appliquent sans changement :

- blocs redimensionnables, boutons au survol et menu du clic droit (RG-138, RG-139, RG-149, RG-151 à RG-154) ;
- texte clair de plus de 250 Ko en lecture seule, modifiable avec le cadenas (RG-125, RG-143, RG-150) ;
- numéros de ligne dans « Clair » (RG-155) ;
- calculs dans un seul thread, annulables, abandonnés puis relancés si je change d'outil (RG-144 à RG-148).

## Écran

```text
┌─────────────────────────────────────────────────────────────────────────┐
│ ✔ Déchiffré                                                 [Effacer]   │
│ Mot de passe ••••••••••••••  [👁]              Vault ID [dev        ]   │
╞══════════════════════════════════╦══════════════════════════════════════╡
│ Chiffré        [Coller] [Copier] ║ Clair          [🔓] [Coller] [Copier]│
│ [Fichier] [Valeur YAML]          ║                                      │
│ Nom [db_password]                ║ 1  valeur-fausse                     │
│ db_password: !vault |            ║                                      │
│       $ANSIBLE_VAULT;1.2;AES256… ║                                      │
│       3865396564343938626537…    ║                                      │
└──────────────────────────────────╨──────────────────────────────────────┘
```

Avec un YAML de plusieurs valeurs, la partie droite devient :

```text
╦═══════════════════════════════════════════════════╡
║ Clair   [Liste] [YAML]              [Copier tout] │
║   1  db_password     valeur-fausse       [Copier] │
║  12  api_token       autre-valeur        [Copier] │
║  27  smtp_password   ⚠ Mot de passe incorrect     │
╨───────────────────────────────────────────────────┘
```

Page vide : « Colle un vault à gauche, ou un texte à chiffrer à droite. »

L'outil n'a pas de réglage, donc pas de groupe dans la page Réglages.

## Données

| Donnée | En mémoire | Sur le disque |
|---|---|---|
| Mot de passe | Jusqu'à « Effacer » ou la fermeture | Jamais |
| Clé du cache | Jusqu'à la fermeture | Jamais |
| Texte clair, vault, étiquette, nom | Tant que l'outil est affiché. Au-delà, seulement s'il y a moins de 1 Mo | Cache chiffré au-dessus de 1 Mo (RG-210) |
| Tailles des blocs, choix « Liste » ou « YAML » | Oui | `settings.toml` |

- Le journal ne note que les calculs de plus d'une seconde, annulés ou échoués, sans aucun texte (RG-43).
- **Limite** : la mémoire n'est pas remise à zéro après « Effacer ». Le champ de texte d'egui fait ses propres copies, que l'outil ne contrôle pas. Un programme qui lit la mémoire de l'appli peut donc retrouver un secret.
- **Limite** : après un plantage, le travail non copié est perdu. C'est le prix de RG-196.

## Erreurs et limites

Les messages suivent RG-15 et RG-16.

| Cas | Comportement |
|---|---|
| Texte sans `$ANSIBLE_VAULT` | « Ce texte n'est pas un vault. Il doit contenir une ligne `$ANSIBLE_VAULT`. » |
| Vault coupé, ou caractère inattendu | « Ce vault est incomplet ou abîmé. Copie-le en entier. » |
| Mauvais mot de passe | RG-177. Le mot de passe saisi reste en place |
| Version ou chiffrement inconnu | RG-178 |
| Aucune valeur `!vault` dans un YAML | Même message que ci-dessus |
| Nom ou étiquette avec un caractère interdit | Le message cite les caractères permis. La copie du vault est désactivée |
| Texte trop long | La limite (RG-203) |
| Fermeture pendant un calcul | Le calcul est abandonné, puis RG-199 s'applique |
| Cache impossible à écrire, ou abîmé | RG-213 |

## Performance

Le budget de [projet.md](../projet.md) s'applique.

**Essais du 2026-12-28**, avec des programmes jetables sous Linux, dans Docker, et `ansible-core` 2.21.7. Les durées sont à confirmer sous Windows.

| Essai | Résultat |
|---|---|
| Déchiffrer en Rust des vaults faits par Ansible : 1.1, 1.2, vide, mot de passe accentué | Réussi. Un mauvais mot de passe est refusé |
| Déchiffrer avec Ansible un vault fait en Rust, avec accents et CRLF | Réussi, au caractère près |
| Chiffrer en Rust avec le sel d'un vault d'Ansible | Contenu identique au caractère près |
| Chiffrer, puis déchiffrer un texte court | 2,5 ms et 2,6 ms |
| Chiffrer, puis déchiffrer 1 Mo (vault de 4 Mo) | 11 ms et 20 ms |
| Déchiffrer 10, 100, puis 1 000 valeurs YAML | 25 ms, 0,25 s et 2,4 s |
| YAML de 5 Mo : environ 9 900 valeurs déchiffrées | 6 Mo de RAM. Environ 25 s, calculées à partir de l'essai à 1 000 valeurs |
| Cache chiffré de 5 Mo | Écrit en 7 ms, relu en 4 ms. Aucun texte lisible dans le fichier, et RAM rendue |
| Taille de l'exe Windows d'essai, complet | 0,35 Mo |
| DLL de cet exe | Uniquement celles de Windows |

- **La RAM n'est pas le problème d'un gros YAML** : seules les lignes visibles sont dessinées, et un texte de 5 Mo reste un texte de 5 Mo. Le cache (RG-210) fait gagner environ 6 Mo quand l'outil n'est pas affiché.
- **Le temps l'est** : le format impose un calcul lent pour chaque valeur, afin de gêner celui qui devine un mot de passe. D'où l'avancement et « Annuler » (RG-205).

Comportement d'Ansible observé, dont dépendent les règles :

| Cas | Ansible | Règle |
|---|---|---|
| Espaces autour du mot de passe | Retirés | RG-195 |
| Mot de passe vide | Refusé | RG-195 |
| Vault complet indenté, ou précédé d'une ligne vide | Refusé. L'outil est plus souple, car on copie souvent depuis du YAML | RG-175 |
| Bloc avec `\|` ou `\|-`, indentation de 2 ou de 10, CRLF, commentaire | Lu | RG-180, RG-192 |
| Bloc avec `>` | Non lu | RG-182 |
| `!vault-encrypted` | Lu, mais retiré à partir de la version 2.23 | RG-180 |
| Étiquette changée à la main | Le vault s'ouvre toujours : tous les mots de passe sont essayés | RG-193, RG-209 |
| Étiquette avec `;` | Refusée | RG-194 |
| Chiffrer un vault | Refusé | RG-190 |
| Valeurs en clair entre guillemets : accents, `:`, `#`, guillemets, retours à la ligne, `123`, `yes` | Relues à l'identique. Les caractères de contrôle U+007F et U+0085 doivent être écrits sous forme codée | RG-208 |

Restent à mesurer à la livraison 1 : la RAM avec 1 Mo de texte clair, et la tenue des fins de ligne Windows dans le champ d'egui.

## Dépendances prévues

Aucune ne figure dans la liste réseau interdite (RG-23). Les versions seront figées (RG-24).

| Bibliothèque | Pourquoi | Livraison |
|---|---|---|
| `aes`, `ctr` | Chiffrement AES-256 en mode CTR, celui d'Ansible. Même famille que `sha2` (RustCrypto) | 1 |
| `pbkdf2` | Clé calculée à partir du mot de passe. Même famille | 1 |
| `getrandom` | Sel et clé du cache aléatoires, demandés à Windows. Déjà présente par une autre bibliothèque | 2 |
| `arboard` | Copie hors historique (RG-198), qu'egui ne propose pas. Déjà présente par egui, même version | 1 |

`hmac`, `sha2` et `serde_json` servent déjà au JWT. Le cache utilise `aes`, `ctr` et `hmac`, sans rien ajouter. Aucune bibliothèque YAML : l'outil ne lit que le bloc `!vault`.

## Critères d'acceptation

**Automatiques, dans `make check`**

Les vaults de test sont produits par le vrai `ansible-vault`, avec de fausses données, et rangés avec les tests. Avec le même sel, l'outil doit produire exactement le même contenu : ce qu'il chiffre est donc lisible par Ansible, sans l'installer dans l'image de développement.

- [ ] Vault collé tel quel, indenté, avec lignes vides, CRLF et majuscules (RG-175).
- [ ] Mot de passe saisi lettre par lettre : un seul calcul après la pause, sans bouton (RG-176).
- [ ] Mauvais mot de passe, puis un caractère du vault changé : message, et aucun texte clair (RG-177).
- [ ] Versions 1.0 et 1.3, puis chiffrement inconnu : message qui les nomme (RG-178).
- [ ] Contenu binaire : taille seule, non modifiable (RG-179).
- [ ] Bloc avec et sans nom, dans une liste, `|`, `|-`, commentaire, `!vault-encrypted` (RG-180). Deux blocs : la liste (RG-181). Bloc avec `>` : lu, avec avertissement (RG-182).
- [ ] Texte modifié : nouveau vault, relu par l'outil, et sel différent à chaque fois. « Copier » pendant la pause donne le vault à jour (RG-183).
- [ ] Même contenu qu'Ansible avec le même sel, en 1.1 et en 1.2 (RG-183, RG-193).
- [ ] Vault non modifié, puis modifié et remis comme au départ : identique à l'original (RG-184).
- [ ] Texte clair seul, puis avec mot de passe (RG-185).
- [ ] Vault ouvert, puis mot de passe changé, avec et sans texte modifié : vault relu avec le nouveau, état « Nouveau mot de passe », puis original retrouvé en remettant l'ancien. Champ vidé : texte gardé, copie désactivée. Mot de passe corrigé avant ouverture : rien n'est chiffré (RG-184, RG-186).
- [ ] Aller-retour avec accents, texte vide, avec et sans retour à la ligne final (RG-187). CRLF gardé après l'ajout d'une ligne (RG-188). Retour à la ligne final signalé (RG-189).
- [ ] Vault collé dans « Clair » : non chiffré, puis déplacé (RG-190).
- [ ] « Fichier » et « Valeur YAML » : même contenu chiffré, forme suivie au collage (RG-191). Nom et indentation gardés, 10 espaces pour une nouvelle valeur, nom interdit refusé (RG-192).
- [ ] Étiquette modifiée : seule la première ligne change (RG-193). Étiquette avec `;` ou un accent : refusée (RG-194).
- [ ] Mot de passe masqué, espaces retirés et signalés, vide (RG-195).
- [ ] YAML avec valeurs en clair, commentaires, bloc commenté et blocs imbriqués : liste, noms et numéros de ligne (RG-204).
- [ ] Calcul ralenti exprès : avancement, puis « Annuler » sans aucune valeur affichée (RG-205). Un bloc abîmé parmi trois : les deux autres sont affichés, avec le total (RG-206).
- [ ] Une valeur modifiée : seul son bloc change dans le fichier (RG-207). « Copier tout » relu avec les cas du tableau d'essais (RG-208).
- [ ] Deux étiquettes et deux mots de passe, puis étiquettes inversées (RG-209). Mot de passe changé quand tout est ouvert, puis quand une valeur manque : chiffré de nouveau seulement dans le premier cas (RG-214).
- [ ] Bascule entre « Liste » et « YAML » après une modification : même contenu, vue YAML non modifiable, choix retrouvé après redémarrage (RG-215).
- [ ] Textes repères saisis dans chaque champ, puis outil changé, erreur et fermeture : absents de `session/`, `.cache/`, `settings.toml` et `logs/`, avec moins et plus de 1 Mo de contenu (RG-196, RG-210).
- [ ] Moins de 1 Mo : aucun fichier créé. Plus de 1 Mo : cache créé en quittant l'outil, contenu retrouvé au retour, fichier supprimé (RG-210, RG-212).
- [ ] Arrêt brutal avec un cache : supprimé au lancement suivant, sans ouvrir l'outil. Deux lancements n'ont pas la même clé (RG-211, RG-212).
- [ ] Disque plein simulé, puis cache abîmé (RG-213).
- [ ] Champs retrouvés après un passage par un autre outil (RG-197).
- [ ] Fermer avec un texte ou un mot de passe modifié non copié, copié, puis non modifié : prévenu seulement dans le premier cas (RG-199).
- [ ] « Effacer » vide tout, et `Ctrl` + `Z` ne ramène rien (RG-200).
- [ ] Chaque état de RG-201. « Chiffré » non modifiable, mais remplaçable (RG-202).
- [ ] Chaque limite de taille, juste en dessous et juste au-dessus (RG-203).
- [ ] La logique se teste sans egui (RG-19), et l'outil n'utilise pas le code du JWT (RG-20).

**À la main, sous Windows**

- [ ] Un vault fait par l'outil est lu par un vrai `ansible-vault`, et inversement.
- [ ] Un texte clair copié de chaque façon n'apparaît pas dans `Win` + `V` (RG-198).
- [ ] Aspect dans les deux thèmes et les deux langues, à la taille minimale et au clavier.
- [ ] Coller 1 Mo ne fige pas la fenêtre. RAM avec un vault courant, avec 1 Mo, puis après « Effacer ».

## Découpage

| Livraison | Contenu | Je peux vérifier | Statut |
|---|---|---|---|
| **1** | Champ de texte du JWT déplacé dans la partie commune, sans changement visible. Onglet Ansible Vault, lecture, mot de passe, blocs YAML, copie hors historique (F-38, F-41 en lecture, F-43) | Usage 1 : coller un vault et le lire. Le JWT marche comme avant | Prévu |
| **2** | Chiffrer, modifier, changer le mot de passe, forme du vault, étiquette, avertissement à la fermeture (F-39, F-40, F-41, F-42, F-44) | Usage 2 : créer un vault, modifier sa valeur ou son mot de passe, et le relire avec `ansible-vault` | Prévu |
| **3** | Valeurs d'un YAML en liste ou en YAML clair, un mot de passe par étiquette, cache chiffré (F-45, F-48) | Usage 3 : coller un fichier YAML entier, changer une valeur, recopier le fichier | Prévu |

Le déplacement du champ de texte est imposé par RG-20 : un outil n'utilise pas le code d'un autre.

Les notifications (F-12) attendent encore un outil suivant : ici, un calcul s'arrête quand on quitte l'outil.

## Hors périmètre

- Ouvrir ou enregistrer un fichier : on copie et on colle
- Garder du contenu d'une ouverture à l'autre
- Choisir quelles valeurs chiffrer dans un YAML en clair : seules celles qui étaient déjà des vaults sont chiffrées de nouveau
- Lancer `ansible` ou `ansible-vault`
- Lire un mot de passe dans un fichier ou un script (`--vault-password-file`)
- Garder une liste de mots de passe
- Deviner un mot de passe, ou en essayer une liste
- Contrôler ou mettre en forme le YAML déchiffré

## Décisions prises

| N° | Sujet | Décision |
|---|---|---|
| **Q1** | Contenu gardé | Rien après la fermeture. Seulement un cache chiffré pendant l'utilisation (F-48) |
| **Q2** | YAML entier | En livraison 3, après les deux usages de base |
| **Q3** | Vault IDs | Pris en charge (F-42) |
| **Q4** | Ouvrir et enregistrer des fichiers | Jamais |
| **Q5** | Changer le mot de passe | Sans bouton : le vault suit le mot de passe, comme il suit la valeur (RG-186). Chiffrer prend environ 2,5 ms |
| **Q6** | Saisir deux fois un nouveau mot de passe | Non |
| **Q7** | Affichage des valeurs d'un YAML | Liste ou YAML, avec un bouton pour basculer |
| **Q8** | Plusieurs vault IDs dans un YAML | Un mot de passe par étiquette |
| | Priorité | La compatibilité avec `ansible-vault` |
| | Cache | Chiffré, avec une clé qui disparaît avec l'appli. Un hachage est écarté : il ne permet pas de relire le contenu |

## Questions ouvertes

Aucune.

## Validation

- [x] J'ai validé la fiche.
