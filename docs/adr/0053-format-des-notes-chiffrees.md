# 0053 : le format d'une note chiffrée

**Date :** 2026-12-31
**Complète :** l'[evol-0006](../evol/evol-0006-notes-chiffrees.md) (F-85).
**Statut :** accepté.

## Pourquoi

Le contenu d'une note doit pouvoir être illisible hors de l'appli, sans mot de passe à retenir et sans chiffrement écrit par l'appli.

## Décision

### Le fichier

```text
ngblays-note: 4
name: Note 1
encrypted: windows
---
AQAAANCMnd8BFdERjHoAwE…
```

- La version, le nom et le mode restent lisibles : la liste s'affiche sans rien déchiffrer. Le mode est `windows`, ou `windows-pin` pour une note qui demande le PIN.
- Le reste est la note entière au format habituel, chiffrée par Windows, puis écrite en base64 sur une ligne. Le mode y est répété : c'est lui qui compte (RG-528).
- Une note en clair garde la version 3. Seule une note chiffrée a la version 4 : une appli plus ancienne la refuse sans la modifier, et lit toujours les autres.
- La copie de secours suit le même format, après sa première ligne.

### Le chiffrement

- Tout le contenu passe par `CryptProtectData` (DPAPI), déjà utilisé pour Ansible Vault (RG-237). Aucune dépendance de plus.
- Windows refuse un contenu modifié : aucune empreinte à ajouter.

### Le PIN

- La demande passe par `UserConsentVerifier`, à partir de Windows 11. `windows-sys` ne la propose pas : la bibliothèque `windows`, de Microsoft, est ajoutée en version 0.62.2, qui réutilise le `windows-core` déjà présent. `windows-future`, dont elle dépend déjà, permet d'attendre la réponse.
- La demande a son propre thread. Dans celui de l'outil, elle bloquerait les enregistrements.
- Le verrou est contrôlé là où un fichier est lu, et pas dans l'interface : aucun chemin ne peut l'oublier. L'heure du dernier PIN accepté n'est qu'en mémoire, donc une note est toujours verrouillée au lancement.

## Conséquences

- Le fichier grossit d'un tiers, à cause du base64. En échange, il reste un fichier texte, comme les autres notes.
- **Limite :** DPAPI chiffre environ 20 Mo par seconde. C'est invisible pour une note ordinaire, et plus de deux secondes à 50 Mo.
- **Écarté :** chiffrer avec une clé propre à la note, elle-même protégée par DPAPI. Bien plus rapide sur une grosse note, mais l'appli devrait assembler elle-même chiffrement et empreinte.
