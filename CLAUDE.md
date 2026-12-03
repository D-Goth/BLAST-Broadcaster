# CLAUDE.md — BLAST Broadcaster

Règles de travail pour ce dépôt. Elles complètent la procédure Black-Lab générale et priment sur elle en cas de conflit.

## Projet

Console de webradio et de live (façon SAM Broadcaster) en Rust + Tauri 2, interface HTML/CSS/JS sans framework.
Cibles : Kubuntu (principal) et Windows 10/11. Licence : PolyForm Noncommercial 1.0.0 (voir `LICENSE`).

| Dossier | Rôle |
|---|---|
| `crates/blast-core` | Moteur audio : décodage, mixeur, platines, DSP, sortie |
| `crates/blast-cast` | Encodage MP3 et envoi Icecast / Shoutcast |
| `crates/blast-library` | Bibliothèque, historique, grilles (SQLite) |
| `crates/blast-aura` | Pilotage d'OBS (obs-websocket) |
| `crates/blast-live` | Chat Twitch et Social Stream Ninja |
| `crates/blast-ice` | Gestion d'un serveur Icecast local |
| `crates/blast-cli` | Outil de test en ligne de commande |
| `app/src-tauri` | Application : contrôleur, commandes Tauri, configuration |
| `app/ui` | Interface |

## Nomenclature (convention propre à ce dépôt)

- Aucun commentaire explicatif dans le code : seulement un code `[MOD-NN]` au-dessus du bloc
  (`// [MIX-12]` en Rust et JS, `/* [STY-21] */` en CSS, `<!-- [HTM-40] -->` en HTML).
- Les définitions sont dans `docs/nomenclature.toml` (titre + définition, `retire = true` pour un code abandonné).
- `docs/NOMENCLATURE.md` (code, définition, extrait du code) est **généré** : `python3 scripts/nomenclature.py`.
  Ne jamais l'éditer à la main. Ce fichier tient lieu du `docs/REFERENCES.md` de la procédure générale.
- Un code n'est jamais réutilisé, même retiré. Un même code ne peut apparaître qu'une fois.

## Avant chaque commit

```
python3 scripts/nomenclature.py --check
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
node --check app/ui/js/*.js
```

La CI (`.github/workflows/ci.yml`) refait tout cela sur Linux et Windows avec une version de Rust figée.

## Git

- Commits en français, courts, directement sur `main` (validé par Loïc), sauf gros chantier d'interface à faire
  valider : branche dédiée, fusion quand c'est stable.
- Jamais de ligne `Claude-Session:` ni de lien vers une conversation dans les commits, PR ou fichiers.
- Seul Loïc pousse les tags : la session de Claude ne peut pas créer de tag.

## Publication

1. Passer `version` dans `Cargo.toml` et ajouter la version dans `packaging/linux/fr.black-lab.blast.metainfo.xml`.
2. Loïc pousse le tag `vX.Y.Z` (une commande à la fois, il utilise cmd ou PowerShell sous Windows).
3. Le workflow *Publication* construit l'installateur Windows (NSIS), l'AppImage et le `.deb`, les signe avec
   les secrets `TAURI_SIGNING_PRIVATE_KEY` / `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` et publie `latest.json`.
4. Les BLAST installés par paquet proposent la mise à jour (jamais pendant la diffusion, micro ouvert ou platine en lecture).

L'identifiant `fr.black-lab.blast` ne doit jamais changer : il fixe le dossier des réglages et la chaîne de mise à jour.
Une mise à jour ne doit jamais écraser la configuration de l'utilisateur.

## Méthode

- L'interface d'abord : Loïc valide l'ergonomie (captures) avant qu'on branche la logique.
- Instructions Windows en `cmd`, jamais en PowerShell.
- Explications pour Loïc dans la doc ou la réponse, jamais dans le code.
