# JWT

**État :** fiche validée, livraisons 1 à 4 faites. Essais à la main faits.

Les numéros suivent ceux des fondations et de leurs ADR. Les règles communes ne sont pas répétées, seulement citées. RG-92, RG-97 et RG-99, écrites dans un premier brouillon, ont été supprimées et ne sont pas réutilisées. RG-102 et RG-103 sont dans l'[ADR 0015](../adr/0015-question-a-la-fermeture.md).

## But

Quatre usages, tous pour tester une API :

1. **Générer** : obtenir vite un token, à partir d'un simple JSON.
2. **Décliner** : partir d'un token que j'ai déjà, et en produire d'autres avec des données différentes.
3. **Contrôler** : vérifier la clé et la sécurité de mon API.
4. **Reprendre** : retrouver demain mes tokens là où je les ai laissés.

L'outil sert avec des données de test. Ce qui est gardé, ou non, est le choix de l'utilisateur.

## Fonctionnalités

| N° | Fonctionnalité | Version | Statut |
|---|---|---|---|
| **F-23** | Lire un token : en-tête, contenu, dates lisibles, expiration | Première | Fait |
| **F-24** | Vérifier la signature avec un secret ou une clé | Première | Fait |
| **F-25** | Modifier n'importe quel élément : les autres suivent, le token d'origine est gardé | Première | Fait |
| **F-26** | Copier l'en-tête, le contenu ou le token | Première | Fait |
| **F-30** | Générer un token à partir d'un JSON collé ou saisi | Première | Fait |
| **F-31** | Tokens sans signature (`alg: none`), lus et produits | Première | Fait |
| **F-32** | Mise en forme du JSON, automatique au collage, puis par bouton ou raccourci | Première | Fait |
| **F-33** | Historique : une page par token, nommée, dupliquée ou épinglée, avec les tokens collés avant | Première | Fait |
| **F-34** | Reprise du travail à l'ouverture suivante | Première | Fait |
| **F-35** | Réglages de l'outil | Première | Fait |
| **F-36** | Raccourcis de test : dates en un clic, copie avec `Bearer ` | Première | Fait |
| **F-37** | Panneau des pages masquable et blocs redimensionnables | Première | Fait |
| **F-27** | Clés au format JWK, et choix de la bonne clé dans un ensemble JWKS | Plus tard | Prévu |
| **F-28** | Déchiffrer et chiffrer un token (JWE) | Plus tard | Prévu |
| **F-29** | Clé lue dans un certificat, ou clé privée protégée par un mot de passe | Plus tard | Prévu |

Statuts : Prévu, En cours, Fait.

## Règles de gestion

### Lire

- **RG-68** : le token est lu dès que le champ change, sans bouton.
- **RG-69** : les espaces, les retours à la ligne et un `Bearer ` au début sont ignorés à la lecture.
- **RG-70** : l'en-tête et le contenu s'affichent en JSON indenté, sans rien changer d'autre : ordre des champs, nombres et doublons restent ceux du token.
- **RG-71** : si un champ apparaît deux fois au même niveau, un avertissement le dit. Selon le programme qui lit le token, c'est l'une ou l'autre valeur qui compte.
- **RG-72** : un contenu qui n'est pas du JSON s'affiche comme du texte, avec la mention « Ce contenu n'est pas du JSON ». S'il n'est pas lisible comme du texte, seule sa taille est affichée. Il n'est pas modifiable, mais peut être remplacé par du JSON.
- **RG-73** : les dates connues (`exp`, `nbf`, `iat`, `auth_time`, `updated_at`) gardent leur vraie valeur dans le JSON. Une bulle discrète, au bout de la ligne, donne la date et l'heure locales et l'écart avec maintenant : `1798458480` → « 28/12/2026 12:48, dans 48 min ». Elle ne fait pas partie du texte : elle n'est ni copiée ni signée. Elle suit les modifications. Si la place manque, elle s'affiche au survol de la ligne.
- **RG-128** : si la valeur n'est pas une date valable, la bulle le dit. Une valeur en millisecondes, erreur courante, est signalée comme telle.
- **RG-74** : la validité dans le temps a quatre états : « En cours », « Expiré », « Pas encore valable » et « Sans expiration ». Un token est expiré dès l'instant `exp`, sans marge.
- **RG-75** : cet état et les écarts restent justes quand le temps passe, sans action de ma part. L'écran n'est redessiné qu'au prochain changement utile, une fois par seconde au plus, et jamais si l'outil n'est pas affiché.

### Éléments liés

Token, en-tête, contenu, algorithme et clé sont sur la même page. Il n'y a pas de bouton « Signer » à chaque essai.

- **RG-89** : modifier l'en-tête, le contenu ou l'algorithme met le token à jour. Modifier le token met à jour l'en-tête et le contenu.
- **RG-129** : la mise à jour attend une courte pause dans la saisie, pour ne pas se relancer à chaque caractère. Ce délai se choisit dans les réglages : aucun, 150 ms, 300 ms (par défaut), 500 ms ou 1 s. Copier, changer de champ, de page ou d'outil, et fermer l'appli mettent à jour tout de suite.
- **RG-104** : le token collé est gardé tel quel, à part. Je peux l'afficher, le copier et y revenir à tout moment, quelles que soient mes modifications.
- **RG-105** : après un changement de l'en-tête, du contenu ou de l'algorithme, le token est signé de nouveau avec la clé présente, et changer de clé le signe avec la nouvelle.
- **RG-106** : sans clé qui permette de signer, le token est quand même mis à jour avec son ancienne signature. L'état devient « Signature périmée ». C'est utile pour vérifier qu'une API refuse un token modifié.
- **RG-107** : saisir une clé ne change jamais un token collé et non modifié : elle sert à le vérifier. « Signer avec cette clé » le signe si je le demande.
- **RG-108** : modifier le token à la main ne le signe pas de nouveau : je peux donc abîmer ou retirer une signature exprès. Il est seulement lu et vérifié.
- **RG-109** : changer seulement la mise en forme du JSON ne change pas le token.
- **RG-93** : tant que l'en-tête ou le contenu n'est pas un objet JSON correct, la ligne et la colonne de l'erreur sont indiquées. Le token reste au dernier état correct, marqué « pas à jour », et sa copie est désactivée.
- **RG-94** : le JSON est signé sans ses espaces ni ses retours à la ligne de mise en forme. L'ordre des champs, les nombres et les textes ne changent pas.
- **RG-95** : l'outil ne change aucune date de lui-même.

### Générer à partir d'un JSON

- **RG-110** : dans une page vide, saisir ou coller un contenu crée l'en-tête `{"alg": "HS256", "typ": "JWT"}` et le token. Coller seulement un en-tête crée un contenu vide `{}`.
- **RG-111** : sans secret, le token généré n'a pas de signature, et l'état est « À signer : secret manquant ». Il est complet dès que le secret est saisi.

### Algorithmes

- **RG-80** : `HS256` est proposé en premier. La liste permet de choisir `HS256`, `HS384`, `HS512`, `RS256`, `RS384`, `RS512`, `PS256`, `PS384`, `PS512`, `ES256`, `ES384`, `ES512`, `EdDSA` avec une clé Ed25519, et `none`.
- **RG-90** : la liste écrit `alg` dans l'en-tête. Si je modifie `alg` à la main, la liste suit.
- **RG-91** : `none` est un choix comme un autre. Le token produit a ses trois parties, la dernière vide, sans demander de clé et sans message d'erreur.
- **RG-112** : le secret et la clé PEM ont chacun leur place. Passer de `HS256` à `RS256` ou à `none`, puis revenir, ne les efface pas.

### État de la signature

- **RG-76** : l'état de la signature est toujours visible, en toutes lettres et pas seulement par une couleur.

| État | Quand |
|---|---|
| Signature non vérifiée | Token collé, aucune clé saisie |
| Signature valide | La signature correspond à ce token et à cette clé |
| Signature invalide | La clé convient à l'algorithme, mais la signature ne correspond pas |
| Signature périmée | Token modifié, sans clé pour le signer (RG-106) |
| À signer | Token généré, sans clé pour le signer (RG-111) |
| Non signé | `alg: none` ou signature vide (RG-77) |
| Vérification impossible | Clé illisible ou du mauvais type, algorithme non pris en charge. La raison est donnée |

- **RG-77** : un token avec `alg: none`, quelles que soient les majuscules, ou dont la signature est vide est « Non signé ». C'est un état normal, affiché sans alerte, mais aucune clé ne peut le rendre « valide ».
- **RG-78** : la signature et la validité dans le temps sont deux états séparés. Aucun message ne dit seulement « token valide ».
- **RG-79** : la vérification se fait sans bouton. Pendant le délai de RG-129, l'état de la signature est grisé : un état affiché normalement correspond toujours au token et à la clé qui sont à l'écran.
- **RG-81** : une clé publique ou privée collée comme secret d'un `HS…` donne « Vérification impossible » : accepter ce mélange est une faille connue des bibliothèques JWT.
- **RG-82** : un token collé dont l'en-tête contient `crit` donne « Vérification impossible ». Ce champ impose de comprendre des extensions que l'outil ne connaît pas.

### Secrets et clés

- **RG-83** : un secret se saisit en texte ou en Base64, au choix. Par défaut : texte. Les retours à la ligne au début et à la fin sont retirés. Un espace au début ou à la fin est gardé, et signalé.
- **RG-84** : une clé se colle au format PEM : publique (`PUBLIC KEY`, `RSA PUBLIC KEY`) ou privée (`PRIVATE KEY`, `RSA PRIVATE KEY`, `EC PRIVATE KEY`). Une clé privée permet de signer et de vérifier.
- **RG-85** : un certificat, une clé JWK ou une clé protégée par un mot de passe est reconnu, avec un message qui dit que ce format n'est pas pris en charge.
- **RG-86** : un secret est masqué, avec un bouton pour l'afficher. Une clé reconnue est remplacée par son résumé, par exemple « Clé privée RSA, 2048 bits », avec un bouton pour la retirer.
- **RG-87** : un secret plus court que ce que demande la norme (32, 48 ou 64 octets pour `HS256`, `HS384` et `HS512`) ou une clé RSA de moins de 2048 bits donne un avertissement, sans bloquer.
- **RG-88** : une clé RSA de plus de 8192 bits est refusée.
- **RG-96** : avec une clé publique seule, un token modifié devient « Signature périmée », et un message explique qu'il faut la clé privée pour signer.

### Mise en forme

- **RG-113** : un JSON collé dans l'en-tête ou le contenu est mis en forme automatiquement. Pendant la frappe, rien ne bouge.
- **RG-114** : « Mettre en forme » et `Ctrl` + `Maj` + `F` remettent en forme l'en-tête et le contenu. Un JSON incorrect n'est pas touché.

### Historique

- **RG-115** : chaque token a sa page, avec son token d'origine, ses modifications, sa clé et son nom. Changer de page ne perd rien.
- **RG-116** : une page se crée uniquement avec « Nouveau » ou en dupliquant une autre. Le clic droit sur une page permet de la renommer, dupliquer, épingler ou supprimer. Un double-clic l'épingle, ou retire l'épingle. Le nom par défaut est « Token 1 », puis « Token 2 », etc. Supprimer une page épinglée demande confirmation.
- **RG-117** : la liste montre pour chaque page son nom, son algorithme, son état dans le temps et si elle est épinglée.
- **RG-118** : coller un token complet à la place d'un autre ne crée pas de page. L'ancien, avec ses modifications, rejoint l'historique de la page, et le nouveau devient le token d'origine.
- **RG-130** : l'historique d'une page liste ses anciens tokens, avec l'heure du remplacement : « il y a 5 min » si elle date de moins d'un jour, sinon la date au format ISO, `2026-12-28 12:48`. En choisir un le remet en place, et celui qui était affiché rejoint la liste. Chaque ligne a un bouton pour la supprimer. La liste garde les 20 derniers, dans la limite de 10 Mo : les plus anciens sont retirés.
- **RG-119** : une page épinglée est gardée quel que soit le réglage « À la fermeture », et ne fait jamais partie de la question posée.
- **RG-120** : l'historique se désactive dans les réglages. L'outil n'a alors qu'une page, sans panneau, sans épingle et sans anciens tokens. S'il reste d'autres pages, une confirmation est demandée avant de les supprimer.

### Garder et reprendre

- **RG-121** : le réglage « À la fermeture » suit l'[ADR 0015](../adr/0015-question-a-la-fermeture.md) : « Demander » (par défaut), « Garder » ou « Ne pas garder ». Il concerne les pages non épinglées. La question n'est pas posée si elles sont vides ou s'il n'y en a pas.
- **RG-122** : à l'ouverture suivante, l'outil retrouve ses pages gardées, dans le même ordre, avec la même page affichée. Chacune retrouve ses champs tels quels, même un JSON inachevé, son token d'origine, son algorithme et son nom.
- **RG-123** : un réglage à part dit si les secrets et les clés sont enregistrés avec les pages. Par défaut : oui. Sur « Non », ils ne sont jamais écrits : ils restent en mémoire jusqu'à la fermeture. Passer de « Oui » à « Non » les retire tout de suite du disque.
- **RG-140** : avec « Non », si une page gardée contient un secret ou une clé, l'appli prévient à la fermeture qu'ils seront perdus. « Fermer » continue, « Annuler » laisse l'appli ouverte. Si la question de RG-121 est posée aussi, tout est dans la même fenêtre.
- **RG-124** : une coupure pendant l'enregistrement ne perd pas la version précédente du fichier. Une page illisible est mise de côté et signalée, pas écrasée, et les autres s'ouvrent normalement.
- **RG-98** : « Effacer la page » vide tous ses champs, clés, anciens tokens et historique d'annulation compris, ainsi que son fichier.

### Fichiers et mémoire

Ces règles ne concernent que le JWT.

- **RG-131** : chaque page a son fichier, en clair. Une page à garder (épinglée, ou réglage « Garder ») est dans `session/jwt/`. Une page pas encore gardée est dans `.cache/jwt/`, avec l'extension `.cache` ([ADR 0016](../adr/0016-dossier-cache-renomme.md)). Épingler une page la déplace tout de suite dans `session/jwt/`.
- **RG-141** : un index contient ce que montre la liste : nom, algorithme, dates, épingle, et la page affichée. Afficher la liste n'ouvre donc aucune page.
- **RG-132** : une seule page est en mémoire à la fois. En ouvrir une autre enregistre et ferme la précédente. Passer à un autre outil, à l'accueil ou aux réglages ferme la page. Elle est relue au retour.
- **RG-133** : toute page, épinglée ou non, est enregistrée automatiquement : au plus tard deux secondes après un changement, et toujours avant d'être fermée.
- **RG-142** : lire ou enregistrer un fichier passe par le même thread que les calculs (RG-144). À la fermeture, l'appli attend la fin d'un enregistrement, et abandonne un calcul sans poser de question : il se relance sans rien perdre.
- **RG-134** : à la fermeture normale, les pages à garder vont dans `session/jwt/`, et les autres sont supprimées des deux dossiers, pas avant. Après un plantage ou un arrêt de Windows, elles sont donc encore là : l'outil rouvre la dernière session et l'annonce.
- **RG-135** : si l'enregistrement échoue (disque plein, dossier non modifiable), un message le dit et les pages restent en mémoire. Rien n'est fermé sans être enregistré.
- **RG-136** : si l'index manque ou est abîmé, il est refait à partir des fichiers des pages. Supprimer `.cache/` ne fait donc perdre que les pages pas encore gardées.

### Calculs

- **RG-144** : lire un token, contrôler le JSON, signer et vérifier se font hors du fil de l'interface, dans un seul thread pour tout l'outil. Il n'y a jamais deux calculs en même temps, et au plus une demande en attente : une nouvelle demande remplace celle qui attendait.
- **RG-145** : un calcul vérifie régulièrement s'il est annulé, s'arrête alors de lui-même et libère sa mémoire. Le suivant ne commence qu'après.
- **RG-146** : si un calcul dure plus d'une seconde, l'outil affiche « Calcul en cours… » et « Annuler ». Après une annulation, les textes saisis restent, le token est marqué « pas à jour », et « Mettre à jour » relance le calcul.
- **RG-147** : pendant un calcul, je peux changer de page ou d'outil. Le calcul est abandonné, puis relancé à mon retour.
- **RG-148** : une erreur imprévue dans un calcul affiche un message dans l'outil. L'appli reste ouverte, et le calcul peut être relancé.

### Taille des textes

- **RG-100** : la taille maximale d'un texte collé se choisit dans une liste déroulante des réglages : 25, 50, 100, 250 ou 500 Ko, 1 Mo (par défaut), 2, 5, 10 Mo ou « Sans limite ». Un texte plus long est refusé, avec un message, et le champ garde ce qu'il contenait.
- **RG-125** : au-delà de 250 Ko, un texte s'ouvre en lecture seule. Pour l'en-tête et le contenu, un avertissement au-dessus du bloc donne la taille du texte, prévient que le modifier peut ralentir l'appli, estime la RAM nécessaire, et propose « Lecture seule » ou « Modifiable » ([ADR 0017](../adr/0017-modifier-un-tres-gros-texte.md)).
- **RG-143** : ce choix vaut pour la page et peut être changé à tout moment. Il est retenu avec elle, et redemandé si un autre token y est collé. Au-delà de 250 Ko, le token reste toujours en lecture seule : il suit les modifications du JSON, et je peux en coller un autre. En lecture seule, un texte reste lu, vérifié et copiable.
- **RG-101** : un token chiffré (cinq parties) est reconnu. Son en-tête est affiché, avec la mention « Contenu chiffré, non pris en charge ».

### Affichage

- **RG-137** : le panneau des pages se masque et se rouvre avec un bouton. Son état est retenu d'une ouverture à l'autre.
- **RG-138** : le token, la clé, l'en-tête, le contenu, les colonnes et le panneau se redimensionnent en tirant leur séparation. Un double-clic sur une séparation remet la taille par défaut. Les tailles sont retenues, et aucun bloc ne peut disparaître ni sortir de la fenêtre.
- **RG-139** : les boutons d'un bloc n'apparaissent, sur sa ligne de titre, que si le curseur est dans le bloc ou si le clavier y est. Leur place est réservée : rien ne bouge et aucun texte n'est caché. L'en-tête, le contenu, le token et la signature ont chacun « Copier ». Celui de la signature copie le secret ou la clé.

### Raccourcis de test

- **RG-126** : un bouton « Dates », dans le bloc Contenu, écrit `iat` et `exp` : « Expire dans 1 h », « Expire dans 24 h » ou « Déjà expiré ». Seul ce choix change ces dates.
- **RG-127** : le bloc Token propose aussi une copie avec `Bearer ` devant.

## Écran

Une seule page, avec le panneau des pages à gauche, le token et la clé au milieu, le JSON à droite. `═` et `║` sont les séparations à tirer. Les boutons entre crochets n'apparaissent qu'au survol (RG-139).

```text
┌──────────────╥──────────────────────────────╥──────────────────────────────┐
│ [«] [+ Nouv.]║ ✔ Signature valide  ⏱ 48 min ║ En-tête             [Copier] │
│              ║                              ║ { "alg": "HS256",            │
│▌📌 API cmd   ║ Token   [Hist.][Bearer][Cop.]║   "typ": "JWT" }             │
│   HS256      ║ eyJhbGci….eyJzdWIi….c2ln     ║══════════════════════════════│
│ 📌 Rôle      ║══════════════════════════════║ Contenu  [Dates][{}][Copier] │
│   expiré     ║ Signature          [HS256 ▾] ║ {                            │
│ Sans sign.   ║ ••••••••••••            [👁] ║   "sub": "test",             │
│   none       ║ Secret en : [Texte] [Base64] ║   "exp": 1798458480  (12:48) │
│ Token 4      ║                              ║ }                            │
└──────────────╨──────────────────────────────╨──────────────────────────────┘
```

Panneau masqué, un bouton `»` reste en haut à gauche pour le rouvrir.

La clé change avec l'algorithme : « Secret » pour `HS…`, « Clé (PEM) » pour les autres, rien pour `none`.

| État | Ce que je vois |
|---|---|
| Page vide | « Colle un token, ou un JSON dans Contenu. » |
| Token lu ou généré | Tous les champs, et les deux états (RG-74, RG-76) |
| Token illisible | Ce qui ne va pas et dans quelle partie. Les parties lisibles restent affichées |
| JSON en cours de frappe, incorrect | L'erreur sous le champ, et le token « pas à jour » (RG-93) |

**Réglages de l'outil**, dans un groupe « JWT » de la page Réglages ([ADR 0014](../adr/0014-reglages-des-outils.md)) :

| Réglage | Choix | Par défaut |
|---|---|---|
| Historique des tokens | Activé, désactivé | Activé |
| À la fermeture | Demander, garder, ne pas garder | Demander |
| Garder aussi les secrets et les clés | Oui, non | Oui |
| Délai avant mise à jour | Aucun, 150 ms, 300 ms, 500 ms, 1 s | 300 ms |
| Taille maximale d'un texte | Liste déroulante : 25, 50, 100, 250, 500 Ko, 1, 2, 5, 10 Mo, sans limite | 1 Mo |

## Données

| Donnée | En mémoire | Sur le disque, en clair |
|---|---|---|
| Page affichée | Tant qu'elle est affichée (RG-132) | Son fichier (RG-131) |
| Autres pages | Non, seulement leur ligne dans la liste | Leur fichier. Les pages à ne pas garder sont supprimées à la fermeture (RG-134) |
| Secrets et clés | Avec leur page, ou jusqu'à la fermeture si le réglage est « Non » | Avec leur page, sauf si le réglage est « Non » |
| Panneau et tailles des blocs | Oui | `settings.toml` |

```text
session/jwt/
└── 1.json         une page gardée : champs, épingle, token d'origine, anciens tokens
.cache/jwt/
├── index.cache    la liste, refaite au besoin
└── 2.cache        une page pas encore gardée
```

- Les deux sortes de fichiers contiennent le même JSON. Garder une page revient à la déplacer et à la renommer.
- Les fichiers portent un numéro, jamais le nom de la page ni un extrait du token.
- **Même avec « Ne pas garder », le contenu est écrit en clair pendant le travail**, dans `.cache/`. C'est le prix de la reprise après un plantage. L'aide du réglage le dit.
- Annuler (`Ctrl` + `Z`) ne remonte pas au-delà de l'ouverture de la page : son historique d'annulation part avec elle.

Au sens de RG-28, tous les champs d'une page sont déclarés, clés comprises selon leur réglage.

- Le journal ne note que les calculs de plus d'une seconde, annulés ou échoués : outil, durée et état final, jamais de texte (RG-43).
- Aucune protection renforcée des clés en mémoire, que les fondations laissaient à définir ici : elle aurait peu de sens pour des clés de test qui peuvent être gardées en clair.
- Un token copié peut rester dans l'historique du presse-papiers de Windows (`Win` + `V`). L'appli ne le gère pas.

## Erreurs et limites

Les messages suivent RG-15 et RG-16 : ils disent où est le problème et quoi faire, sans citer le texte saisi. L'affichage commun des erreurs (F-04) arrive avec cet outil.

| Cas | Comportement |
|---|---|
| Nombre de parties différent de 3 ou de 5 | « Un token a trois parties séparées par des points. Ici : 2. » |
| Partie qui n'est pas du Base64URL | La partie concernée est nommée |
| En-tête qui n'est pas un objet JSON | Message. Le contenu reste affiché |
| Algorithme inconnu | « Vérification impossible : algorithme non pris en charge. » |
| Clé du mauvais type | Le type attendu et le type reçu |
| Clé illisible | « Cette clé n'est pas lisible. Colle le bloc complet, lignes BEGIN et END comprises. » |
| Secret noté Base64 mais mal formé | Message, et proposition de repasser en texte |
| Texte trop long | La limite, et où la changer (RG-100) |
| Dossier non modifiable | Tout reste en mémoire, épingle désactivée, aucune question à la fermeture (RG-41, RG-135) |
| Plantage ou arrêt de Windows | Dernière session rouverte. Au pire, les deux dernières secondes sont perdues (RG-133, RG-134) |

## Performance

Le budget de [projet.md](../projet.md) s'applique.

**Essais du 2026-12-28**, avec des programmes jetables sous Linux, dans Docker. Les durées sont à confirmer sous Windows.

| Essai | Résultat |
|---|---|
| Vérifier les exemples A.1 à A.4 de la RFC 7515 | Réussi |
| Vérifier des tokens signés par Node, avec les 13 algorithmes et les 5 formats PEM de RG-84 | Réussi. Un token modifié est toujours refusé |
| Faire vérifier par Node des signatures `RS256`, `ES256`, `ES384`, `ES512` et `EdDSA` faites en Rust | Réussi. Pas encore essayé : signer en `RS384`, `RS512`, `PS…` et `HS…` |
| Signer avec une clé RSA de 2048, 4096 et 8192 bits | 1,4 ms, 6,6 ms et 47 ms |
| Taille | 1,6 Mo pour le programme d'essai complet. L'exe devrait grossir de moins que cela |
| DLL de cet exe Windows | Uniquement celles de Windows |

Pour un token courant, une mise à jour (RG-105) reste donc sous 100 ms. Elle passe quand même par le thread de calcul (RG-144) : la fenêtre répond quelle que soit la taille du texte. La RAM prise par un calcul reste à mesurer à la livraison 1.

**Taille du texte.** Un champ modifiable d'egui met tout son texte en page :

| Texte | Champ modifiable : collage | Champ modifiable : RAM en plus | Lignes visibles seulement : RAM en plus |
|---|---|---|---|
| Token de 50 Ko | 9 ms | 19 Mo | 1 Mo |
| Token de 250 Ko | 38 ms | 95 Mo | 1 Mo |
| JSON de 250 Ko | 50 ms | 64 Mo | non mesuré |
| Token de 1 Mo | 156 ms | 378 Mo | 2 Mo |
| JSON de 1 Mo | 185 ms | 254 Mo | non mesuré |
| Token de 2 Mo | 306 ms | 754 Mo | non mesuré |
| Token de 5 Mo | 755 ms | 1,9 Go | non mesuré |
| JSON de 5 Mo | 948 ms | 1,3 Go | non mesuré |
| Token de 10 Mo | non mesuré | non mesuré | 2 Mo, 2 ms par image |

Une frappe dans un token prend à peu près le temps du collage : 0,15 s à 1 Mo, 1,2 s à 5 Mo. Dans un JSON sur plusieurs lignes, c'est bien moins : 60 ms à 5 Mo. D'où le token toujours en lecture seule au-delà de 250 Ko (RG-143), et l'avertissement pour le JSON (RG-125), qui compte environ 260 Mo de RAM par Mo de texte. Rendre un JSON modifiable bloque aussi la fenêtre une fois, à l'ouverture : 0,2 s à 1 Mo, environ 1 s à 5 Mo. La RAM revient à son niveau de départ après effacement. Seule la page affichée est mise en page.

- Un token courant (moins de 8 Ko) ajoute environ 3 Mo. Près de 250 Ko, le budget de 50 Mo est dépassé tant que la page est affichée.
- Lire un token de plus de 1 Mo reste à mesurer : la limite est fixée à 1 Mo jusqu'à la livraison 3.

**Fichier d'une page**, avec un token d'origine, un token modifié et un contenu de la taille indiquée :

| Texte | Enregistrer | Ouvrir |
|---|---|---|
| 8 Ko | 0,2 ms | 0,1 ms |
| 250 Ko | 2 ms | 2 ms |
| 1 Mo | 7 ms | 7 ms |
| 10 Mo | 77 ms | 56 ms |

Changer de page est donc immédiat pour un token courant. Au-delà de 10 Mo, ou avec beaucoup d'anciens tokens, les 100 ms peuvent être dépassées : d'où RG-142. Le même essai en TOML était plus lent à relire (95 ms à 10 Mo). L'ouverture est à mesurer sous Windows à la livraison 3.

**Bulle des dates (RG-73)** : essayée dans un champ egui. Sa position se calcule à partir de la fin de la ligne, et elle est dessinée par-dessus, sans entrer dans le texte.

Le JSON a été relu par `serde_json` pour RG-70 : il supprime le premier de deux champs en double, et réécrit `1e400` en `1e+400`. L'affichage et la signature partent donc du texte d'origine, `serde_json` ne sert qu'à le contrôler.

## Dépendances prévues

Aucune ne figure dans la liste réseau interdite (RG-23). Les versions seront figées (RG-24).

| Bibliothèque | Pourquoi | Livraison |
|---|---|---|
| `base64` | Lire et écrire les parties du token | 1 |
| `serde_json` | Contrôler le JSON, avec la ligne et la colonne d'une erreur. Puis lire et écrire les fichiers des pages | 1 |
| `hmac`, `sha2` | Signatures `HS…` | 2 |
| `rsa`, `p256`, `p384`, `p521` | Signatures `RS…`, `PS…` et `ES…`. Même famille que les précédentes (RustCrypto), entièrement en Rust, donc sans DLL | 4 |
| `ed25519-dalek` | Signature `EdDSA` | 4 |

- `rsa` doit être en 0.10.0 ou plus : les versions d'avant laissent fuiter des informations sur la clé privée par le temps de calcul ([RUSTSEC-2023-0071](https://rustsec.org/advisories/RUSTSEC-2023-0071.html)).
- `jsonwebtoken`, plus connue, est écartée : sa version RustCrypto (12.0.0) ne contient pas `p521`, donc pas `ES512`.

## Critères d'acceptation

**Automatiques, dans `make check`**

- [x] Lecture sans bouton, avec espaces, retours à la ligne et `Bearer ` (RG-68, RG-69).
- [x] Ordre, grands nombres et doublons gardés à l'affichage, doublon signalé (RG-70, RG-71).
- [x] Contenu en texte, puis en octets quelconques (RG-72).
- [x] Dates : une seconde avant `exp`, à `exp`, avant `nbf`, sans `exp`. L'horloge est remplacée (RG-74).
- [x] Bulle correcte pour chaque date connue, après une modification, avec une valeur absurde et en millisecondes. Elle est absente du texte copié et du token (RG-73, RG-128).
- [x] Cent caractères saisis d'affilée ne lancent qu'une mise à jour. « Copier » pendant le délai donne le token à jour (RG-129).
- [x] L'état passe à « Expiré » sans action, et aucune image n'est demandée quand l'outil est caché (RG-75).
- [x] Modifier le contenu, l'en-tête, l'algorithme puis le token : les autres éléments suivent, et le token d'origine reste identique à l'octet près (RG-89, RG-104).
- [x] Token modifié avec, puis sans clé : signé de nouveau, puis « Signature périmée » (RG-105, RG-106).
- [x] Saisir une clé ne change pas un token collé. « Signer avec cette clé » le change (RG-107).
- [x] Une signature abîmée à la main reste abîmée (RG-108).
- [x] Ajouter des espaces au JSON ne change pas le token (RG-109).
- [x] JSON incorrect : ligne et colonne, token « pas à jour », copie désactivée (RG-93).
- [x] Contenu relu identique, hors mise en forme, et dates inchangées (RG-94, RG-95).
- [x] Contenu seul, puis en-tête seul, dans une page vide (RG-110). Sans secret, puis avec (RG-111).
- [x] Pour chaque algorithme, un token signé par l'outil est « valide » dans l'outil. Les exemples des RFC 7515 et 8037 le sont aussi, et « invalides » avec un octet changé (RG-76, RG-79, RG-80).
- [x] La liste et `alg` restent d'accord dans les deux sens (RG-90).
- [x] `none` : l'exemple A.5 de la RFC 7515 est lu, et un token produit se termine par un point (RG-91). `None`, `NONE` et une signature vide sont « Non signé », même avec une clé (RG-77).
- [x] Aller-retour `HS256`, `RS256`, `none` : secret et clé toujours là (RG-112).
- [x] Un token expiré et bien signé affiche les deux états (RG-78).
- [x] Token `HS256` fabriqué avec une clé publique comme secret (RG-81). En-tête avec `crit` (RG-82).
- [x] Secret en texte et en Base64, avec retour à la ligne et avec espace final (RG-83).
- [x] Chaque format PEM accepté, et chaque format refusé avec son message (RG-84, RG-85).
- [x] Secret masqué, clé remplacée par son résumé (RG-86).
- [x] Secret court et clé RSA de 1024 bits : avertissement. Clé de plus de 8192 bits : refus (RG-87, RG-88). Clé publique seule : message (RG-96).
- [x] Mise en forme au collage, au bouton et au raccourci, jamais pendant la frappe (RG-113, RG-114).
- [x] Créer, renommer, dupliquer et supprimer une page. La copie est indépendante. Double-clic pour épingler (RG-115 à RG-117).
- [x] Coller un token par-dessus un autre : même page, ancien dans l'historique, retour et suppression possibles, 21e retiré. Heure affichée à 5 minutes, puis à 25 heures (RG-118, RG-130).
- [x] Page épinglée : gardée avec chacun des trois choix, et jamais dans la question (RG-119).
- [x] Afficher la liste n'ouvre aucun fichier de page. Changer de page ou d'outil libère la précédente, et tout est retrouvé au retour (RG-132, RG-141).
- [x] Page dans `.cache/jwt/`, puis dans `session/jwt/` une fois épinglée ou gardée. `.cache/` supprimé : les pages gardées s'ouvrent toujours (RG-131, RG-136).
- [x] Calcul ralenti exprès : l'interface répond, « Annuler » apparaît après une seconde, et le résultat annulé n'est jamais affiché (RG-144, RG-146).
- [x] Changer d'outil et de page 20 fois pendant un gros calcul. Le test échoue si deux calculs tournent ensemble, si plus d'une demande attend, ou si la mémoire ne redescend pas (RG-144, RG-145, RG-147).
- [x] Plantage provoqué dans un calcul : message, appli ouverte, calcul suivant réussi (RG-148).
- [x] Fermer pendant un enregistrement, puis pendant un calcul : le fichier est complet, et aucune question n'est posée pour le calcul (RG-142).
- [x] Réglage des clés sur « Non » : prévenu à la fermeture si une page gardée a une clé, et seulement dans ce cas (RG-140).
- [x] Arrêt brutal deux secondes après une saisie : session retrouvée, avec chacun des trois choix (RG-133, RG-134).
- [x] Disque plein simulé : message, page toujours en mémoire (RG-135). Index supprimé, puis abîmé : liste refaite (RG-136).
- [x] Désactiver l'historique avec plusieurs pages demande confirmation (RG-120).
- [x] Les trois choix à la fermeture, « Annuler » et « Ne plus demander ». Aucune question si tout est vide ou épinglé (RG-102, RG-103, RG-121).
- [x] Fermer puis rouvrir : pages, ordre et page affichée identiques (RG-122).
- [x] Après une fermeture avec « Ne pas garder », un texte repère n'est plus dans `session/` ni dans `.cache/`. Avec « Non » pour les clés, une clé repère n'y est jamais. Rien n'est jamais dans `logs/` (RG-123, RG-134, RG-43).
- [x] Fichier d'une page abîmé : mis de côté et signalé (RG-124).
- [x] « Effacer la page » vide tout, et `Ctrl` + `Z` ne ramène rien (RG-98).
- [x] Chaque limite de taille, juste en dessous et juste au-dessus. « Sans limite » accepte 20 Mo. JSON de plus de 250 Ko : avertissement, lecture seule, puis modifiable après mon choix, retenu avec la page. Token de plus de 250 Ko : jamais modifiable, mais remplaçable (RG-100, RG-125, RG-143).
- [x] Exemple de la RFC 7516 : reconnu comme chiffré (RG-101).
- [x] Choix de dates, et copie avec `Bearer ` (RG-126, RG-127).
- [x] Panneau masqué et tailles retrouvés après redémarrage. Tailles extrêmes à 900 × 600 : tout reste visible (RG-137, RG-138).
- [x] Boutons d'un bloc : cachés, puis visibles au survol et au clavier, sans déplacement. Celui de la signature copie le secret (RG-139).
- [x] La logique se teste sans egui (RG-19).

**À la main, sous Windows**

- [x] Aspect dans les deux thèmes et les deux langues, à la taille minimale et au clavier.
- [x] Un token de test signé par l'outil est accepté par une vraie API, et inversement.
- [x] Coller 1 Mo ne fige pas la fenêtre. Pendant un gros calcul, la fenêtre se déplace et les autres outils s'ouvrent. RAM avec un token courant, avec 250 Ko, puis après « Effacer la page ».
- [x] Fermer le soir, rouvrir le lendemain et continuer.

**À la relecture du code**

- [x] Le presse-papiers n'est utilisé que par « Coller » et « Copier » (RG-14).

## Découpage

| Livraison | Contenu | Je peux vérifier | Statut |
|---|---|---|---|
| **1** | Onglet JWT, lecture, bulles de dates, mise en forme, copie au survol, blocs redimensionnables, erreurs, grands textes, thread de calcul avec « Annuler » (F-23, F-26, F-32, F-37, F-03, F-04) | Coller un token et le lire. Coller 1 Mo et continuer à utiliser l'appli | Fait |
| **2** | `HS…` et `none`, éléments liés avec délai, token d'origine, génération depuis un JSON, raccourcis de test (F-24, F-25, F-30, F-31, F-36) | Usages 1 et 2 : générer un token et le décliner | Fait |
| **3** | Panneau des pages, fichiers, épingles, anciens tokens, question à la fermeture, reprise, réglages de l'outil, dossier `.cache/` (F-33, F-34, F-35, F-37, F-13) | Usage 4 : fermer, rouvrir, continuer. Tuer l'appli et retrouver la session. Passer de la 0.6.0 à cette version | Fait |
| **4** | Clés PEM et algorithmes `RS…`, `PS…`, `ES…` et `EdDSA` (F-24) | Usage 3 : contrôler la clé d'une API | Fait |

Jusqu'à la livraison 3, rien n'est gardé à la fermeture, et les réglages ont leur valeur par défaut. Les notifications (F-12), que l'[ADR 0010](../adr/0010-sans-outil-exemple.md) rattache au premier outil qui en a besoin, attendent un outil suivant : ici, un calcul s'arrête quand on quitte la page.

## Hors périmètre

- Récupérer une clé par le réseau, par exemple à l'adresse `jwks_uri` (RG-12)
- Envoyer une requête à l'API testée (RG-12)
- Contrôler `iss`, `aud` ou les droits contenus dans le token
- Deviner un secret, ou en essayer une liste
- Le format JSON de la RFC 7515, à plusieurs signatures : seul le format compact est lu

## Décisions prises

| N° | Sujet | Décision |
|---|---|---|
| **Q1** | Algorithme | `HS256` en premier, et tous les autres au choix |
| **Q2** | JWK et JWKS | Plus tard (F-27) |
| **Q3** | Contenu à la fermeture | Au choix : demander, garder ou ne pas garder. Certains tokens peuvent être gardés dans tous les cas |
| **Q4** | `alg: none` | Pris en charge complètement, c'est un besoin courant |
| **Q5** | Écran | Tout sur une page |
| **Q6** | Taille maximale | Réglable de 25 Ko à 10 Mo, ou sans limite, dans une liste déroulante |
| **Q7** | Agencement | Pages à gauche dans un panneau masquable, token au milieu, JSON à droite. Écartés : pages en onglets, et JSON en grand avec les pages dans un menu |
| **Q8** | Coller un token par-dessus un autre | Même page, l'ancien va dans son historique. « Nouveau » crée une page |
| **Q9** | Page épinglée | Toujours gardée, sans question. Double-clic pour épingler |
| **Q10** | Secrets et clés | Gardés par défaut avec les pages |
| **Q11** | Raccourcis de test | Oui |
| **Q12** | « Copier » de la signature | Le secret ou la clé |
| **Q13** | Anciens tokens d'une page | 20, avec leur heure et un bouton pour les supprimer |
| | Gros textes | Au-delà de 250 Ko, le JSON devient modifiable au choix, après un avertissement. Le token reste en lecture seule (ADR 0017) |
| | Calculs | Un seul thread, avec « Annuler ». Un programme séparé, qu'on pourrait tuer, est écarté : trop lourd pour des calculs courts |
| | Fichiers | Un index et un fichier par page, une seule page en mémoire, écriture automatique même sans épingle. Ce qui n'est pas gardé est dans `.cache/` (ADR 0016) |
| | Dates | Vraie valeur dans le JSON, bulle à côté. Pas de bloc séparé |
| | Historique | Une page par token, et l'utilisateur peut le désactiver |
| | Modification | Tous les éléments sont liés, et le token collé est gardé |
| | Réglages | Dans la page actuelle, menu à gauche reporté (ADR 0014) |
| | JWE | Plus tard (F-28), comme prévu dans [projet.md](../projet.md) |

## Questions ouvertes

Aucune.

## Validation

- [x] J'ai validé la fiche.
