# 0011 : comment les tests de confidentialité sont faits

**Date :** 2026-12-27
**Complète :** le niveau 3 des tests de la fiche [01-fondations](../cadrage/01-fondations.md) et l'[ADR 0001](0001-ci-tests-unitaires.md).

## Décision

- `strace` observe un parcours complet, joué par un test d'interface sans fenêtre : ouverture, outil, réglages, erreur, plantage, redémarrage. C'est le code de l'appli compilé pour Linux, mais pas son exe : l'ouvrir vraiment demanderait un écran virtuel et OpenGL dans l'image Docker, pour un code d'affichage qui n'est pas celui de Windows.
- Le contrôle (`scripts/check-privacy.sh`) échoue si le parcours prépare une connexion Internet, ou s'il écrit, crée, renomme ou supprime un fichier hors du dossier de l'appli. Une tentative refusée par le système compte aussi.
- À chaque passage, le contrôle se vérifie lui-même : il doit repérer une vraie connexion et une vraie écriture ailleurs.
- `make check` fait tout. La CI lance `make check-ci`, sans les niveaux 2 et 3, comme prévu par l'ADR 0001.

## Conséquences

- L'ouverture de la fenêtre et le code propre à Windows ne sont pas vus. Ils se vérifient à la main (niveau 4).
- Un outil ajouté plus tard complète le parcours.
- `strace` est ajouté à l'image de développement. Il n'est pas dans l'exe.
