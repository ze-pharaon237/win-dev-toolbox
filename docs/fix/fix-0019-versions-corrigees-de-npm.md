# fix-0019 : les versions corrigées écrites comme une condition

**Date :** 2027-01-01
**Concerne :** Trivy, la version proposée (RG-271) et le nombre de corrigeables (RG-263), pour les fichiers de Node.js.
**Statut :** fait (0.39.1), essayé sous Windows.

- **Problème :** la version proposée s'affiche parfois « >=4.17.19 » au lieu de « 4.17.19 ».
- **Cause :** d'anciennes fiches de npm donnent une condition au lieu d'une version, et l'appli la recopiait. Trois autres défauts viennent de là :
  - « <0.0.0 » veut dire que rien n'est corrigé, mais la vulnérabilité était comptée comme corrigeable dans la liste ;
  - « >1.10.8 » veut dire corrigé après la 1.10.8, mais l'appli annonçait « sans correctif » quand la 1.10.8 était installée ;
  - « >=3.11 <4 » s'affichait avec sa limite haute.
- **Correction :** l'appli lit la condition et affiche la version seule. Quand la version exacte n'est pas donnée, elle affiche « > 1.10.8 ». Le détail d'une vulnérabilité et la colonne « toutes les versions corrigées » de l'export gardent le texte de Trivy. Le nombre de corrigeables d'un scan déjà fait change au prochain scan.
- **Vérifié par :** `a_condition_is_read_as_a_version`, `a_library_never_fixed_has_no_version` et `a_fix_after_a_version_is_said_as_such`. Dans la base de Trivy du 2026-12-31, parmi les langages que l'appli accepte, seul npm a de telles conditions, et toutes leurs formes sont lues. Puis mon essai.
