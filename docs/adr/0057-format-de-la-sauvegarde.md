# 0057 : le format de la sauvegarde

**Date :** 2027-01-02
**Complète :** l'[evol-0028](../evol/evol-0028-sauvegarde-et-restauration.md) (F-101, F-102).
**Statut :** accepté.

## Pourquoi

Une sauvegarde doit contenir toutes les données de l'appli, se lire sur un autre PC, et protéger les notes chiffrées, que seul le compte Windows d'origine sait lire.

## Décision

Un seul fichier, `.ngbbackup`, lu et écrit par morceaux de 64 Ko.

- **En-tête**, en texte et toujours lisible : version du format, version de l'appli, date. Avec un mot de passe, aussi le sel et le nombre de tours de PBKDF2.
- **Contrôle de l'en-tête**, seulement avec un mot de passe : il dit tout de suite si le mot de passe est faux.
- **Contenu :** le nombre de notes, puis chaque fichier, son nom, sa date et sa taille suivis de son contenu. La liste n'est pas écrite à part au début, contrairement à ce que prévoyait l'evol-0028 : il aurait fallu déchiffrer toutes les notes deux fois pour connaître leur taille d'avance.
- **Contrôle final** de tout ce qui précède : SHA-256 sans mot de passe, HMAC-SHA-256 avec.

Avec un mot de passe, PBKDF2-SHA-256 (600 000 tours) donne une clé pour AES-256-CTR et une autre pour HMAC. Le sel est nouveau à chaque sauvegarde, et les clés aussi. Le fichier entier est contrôlé avant d'être déchiffré.

Chaque outil dit ce qu'il sait de ses fichiers (`core/kept_files.rs`) : lesquels sont chiffrés, comment les déchiffrer puis les chiffrer de nouveau. La sauvegarde ne connaît aucun outil.

## Restaurer sans rien perdre

1. Tout est préparé dans `.restore/new/`. Ce qui était chiffré l'est de nouveau avant de toucher le disque.
2. `.restore/ready.json` est écrit en dernier. Sans lui, rien n'est restauré.
3. Au lancement suivant, avant toute lecture, les anciennes données vont dans `.restore/old/` et les nouvelles prennent leur place.
4. Une coupure est reprise au lancement d'après. Si un fichier est bloqué, les anciennes données reviennent. Si cela aussi échoue, l'appli ne s'ouvre pas et le dit.
5. `.restore/` est supprimé une fois l'appli ouverte.

## Conséquences

- Aucune nouvelle bibliothèque : ce sont celles d'Ansible Vault.
- Le fichier n'est pas compressé. Une sauvegarde de 1 Go fait monter la mémoire de moins de 10 Mo.
- Une appli plus ancienne que la sauvegarde la refuse.
- Une note chiffrée déjà illisible sur ce PC est copiée telle quelle.
- **Mot de passe d'Ansible Vault :** il est toujours chiffré de nouveau, même avec « Déchiffrer ». En clair, il ne suivrait plus le réglage de RG-237.
- **Limite :** un mot de passe collé, et non tapé, peut laisser une copie dans la mémoire de l'appli et dans le presse-papiers de Windows.
