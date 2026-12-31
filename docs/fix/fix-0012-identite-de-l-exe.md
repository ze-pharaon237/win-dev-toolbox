# fix-0012 : un nom et une version dans l'exe

**Date :** 2026-12-31
**Concerne :** l'exe de l'appli sous Windows. Aucune règle n'est remplacée.
**Statut :** en cours (0.33.0). Reste l'essai dans le Gestionnaire des tâches.

- **Problème :** dans le Gestionnaire des tâches, le nom de l'appli change selon la façon de la lancer, avec ou sans « .exe » à la fin.
- **Cause :** l'exe n'a ni nom, ni description, ni version. Windows affiche donc un nom de remplacement, tiré du fichier.
- **Correction :** `crates/app/build.rs` ajoute à l'exe une fiche d'identité, avec le nom « NgBlays - Dev ToolBox » et la version du `Cargo.toml`. Elle est créée par `windres`, qui vient avec MinGW : aucune nouvelle dépendance. L'onglet « Détails » montre toujours le nom du fichier, avec « .exe », comme pour tous les programmes.
- **Vérifié par :** un contrôle dans `make build`, qui relit le nom et la version dans l'exe, et mon essai.
