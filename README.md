# BLAST Broadcaster

**Black-Lab Audio Streaming Tool** — console de webradio et de live multi-OS (Linux et Windows ; macOS prévu).

BLAST Broadcaster réunit dans un seul logiciel ce qu'il fallait jusqu'ici assembler à la main :
la console d'antenne d'une webradio (à la manière de SAM Broadcaster), la diffusion vers les serveurs
de streaming audio, et le pilotage d'un live vidéo avec webcams et chat (talk show, live DJ, émission).

![BLAST Broadcaster — thème Black-Lab](docs/img/interface-black-lab.png)

> Statut : **version 1.2** — les trois piliers sont en place (automatisation et historique, grilles horaires,
> son antenne), avec le blind test (manches envoyées sur Discord par Eva), le son antenne envoyé à LENS par Aura ou vers une entrée virtuelle pour OBS
> sous Linux, le voice tracking, le départ des grilles à l'heure pile, la base partagée MariaDB / MySQL
> pour travailler à plusieurs postes, la diffusion en MP3, Opus ou Ogg Vorbis, le serveur Icecast intégré
> (local ou sur VPS par SSH), le pilotage d'OBS ou de Black-Lab LENS, le chat multi-plateformes, les contrôleurs
> MIDI et l'antenne FM (RDS, alarme de silence, sortie émetteur).
> Installateurs Windows et Linux sur la [page des versions](https://github.com/D-Goth/BLAST-Broadcaster/releases/latest),
> avec mise à jour intégrée. Voir la [feuille de route](ROADMAP.md) pour la suite.

## Fonctionnalités

✅ disponible · ⏳ prévu

**Antenne**
- ✅ Deux platines avec pochette, forme d'onde (partie jouée colorée, clic pour se déplacer, zone de fondu et fin audible), format du fichier, pitch, pré-écoute (CUE), volume et VU-mètre propres, crossfade automatique ou manuel, auto-mix, bouton Suivant
- ✅ Playlist de plusieurs dizaines de milliers de titres, mélange (avec espacement des artistes), retrait des doublons, enregistrement et ouverture en M3U, reprise automatique après un plantage
- ✅ Grilles horaires (clockwheels) : catégories, grilles, émissions M3U, planning de la semaine, tirage pondéré
- ✅ Règles de séparation artiste / titre, historique typé (morceaux, jingles, pubs) exportable, type corrigeable titre par titre (clic droit)
- ✅ Base locale (SQLite) ou partagée entre plusieurs postes (MariaDB / MySQL), avec repli automatique en local si le serveur ne répond plus
- ✅ Box à jingles, Sound FX (36 pads sur 3 pages)
- ✅ Raccourcis clavier personnalisables (combinaisons, claviers macro), globaux au choix
- ✅ Micro avec ducking automatique (niveau, descente et remontée réglables), égaliseur, effets de voix
- ✅ Son antenne : AGC, compresseur, limiteur à anticipation (presets Doux, Radio FM, Puissant), compresseur trois bandes (Radio FM multibande, Puissant multibande)
- ✅ Égalisation du volume des titres (EBU R128) au chargement
- ✅ Curseurs aimantés sur leurs crans (0 dB, centre du crossfader…), double-clic pour y revenir
- ✅ File « À suivre » séparée de la playlist, bureaux A/B/C avec panneaux déplaçables (onglets ou colonnes)
- ✅ Contrôleurs MIDI (platines, surfaces, consoles) : boutons, faders et voyants, par apprentissage
- ✅ Voice tracking : voix enregistrée entre deux titres, musique baissée dessous, enchaînements calés
- ⏳ Jusqu'à 4 platines, cue points

**Antenne FM**
- ✅ Alarme de silence : alerte, titre suivant ou playlist de secours
- ✅ Codeur RDS : nom de station (PS) et RadioText par réseau ou port série, texte simple ou UECP
- ✅ Sortie dédiée à l'émetteur sur une carte son séparée (son antenne traité, sans pré-écoute)

**Diffusion**
- ✅ Plusieurs sorties simultanées, chacune avec son serveur, son format et son débit (par exemple MP3 128 kb/s et Opus 96 kb/s)
- ✅ Icecast, Shoutcast v1 et v2, titre en cours, reconnexion automatique, auditeurs et pic en direct
- ✅ Gestion de son propre serveur Icecast : lancement, configuration sans éditer le XML, surveillance
- ✅ Icecast sur un VPS par SSH : configuration, démarrage et arrêt, journaux
- ✅ Formats Opus (16 à 256 kb/s) et Ogg Vorbis (48 à 320 kb/s) vers Icecast, titres envoyés dans le flux

**Live**
- ✅ Pilotage d'OBS Studio ou de Black-Lab LENS via obs-websocket (module Aura), titre en cours vers une source texte
- ✅ Son antenne (micro compris) envoyé à OBS ou LENS sur une sortie dédiée ; raccourcis et MIDI pour le stream, l'enregistrement et les scènes
- ✅ Chat Twitch direct, et YouTube, TikTok, Kick, Facebook… par Social Stream Ninja
- ✅ Commandes viewers : `!np`, `!request` (demandes à valider), `!sfx`, annonce des titres

**Interface**
- ✅ Thèmes personnalisables et partageables (Light, Dark et Black-Lab fournis), couleur par platine, mode rainbow
- ✅ Verre dépoli sur une image de fond, Linux et Windows
- ✅ Taille et position de la fenêtre mémorisées (réinitialisables dans Réglages → Apparence)
- ✅ Installateurs Windows (`.exe`) et Linux (`.deb`, AppImage) signés, mise à jour intégrée en un clic

## Modules

| Crate | Rôle |
|---|---|
| `blast-core` | Moteur audio : platines, mixage, crossfade, traitement |
| `blast-cast` | Encodeurs MP3, Opus et Ogg Vorbis, envoi vers Icecast et Shoutcast, codeur RDS |
| `blast-library` | Bibliothèque musicale, file d'attente, automatisation |
| `blast-aura` | Pilotage d'OBS Studio ou de Black-Lab LENS ([protocole](docs/AURA.md)) |
| `blast-live` | Chat : Twitch direct (IRC chiffré, lecture anonyme) et Social Stream Ninja (WebSocket), commandes viewers |
| `blast-ice` | Gestion d'un serveur Icecast : icecast.xml, statistiques, administration, lancement |
| `blast-cli` | Outil `blast` en ligne de commande pour tester le moteur |
| `app/src-tauri` | Application de bureau (Tauri) : contrôleur, playlist, thèmes |
| `app/ui` | Interface HTML/CSS/JS |

Voir [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) et [ROADMAP.md](ROADMAP.md).

## Installer

Télécharge le paquet de ton système sur la [page des versions](https://github.com/D-Goth/BLAST-Broadcaster/releases/latest).
Ensuite, BLAST se met à jour tout seul (voir [Mettre à jour](#mettre-à-jour)).

| Système | Fichier | Installation |
|---|---|---|
| Windows 10 / 11 | `BLAST.Broadcaster_X.Y.Z_x64-setup.exe` | Double-clic. Si SmartScreen bloque (l'installateur n'a pas encore de signature de code) : **Informations complémentaires → Exécuter quand même** |
| Ubuntu, Kubuntu, Debian | `BLAST.Broadcaster_X.Y.Z_amd64.deb` | `sudo apt install ./BLAST.Broadcaster_X.Y.Z_amd64.deb`, ou double-clic pour l'ouvrir dans Discover / Logiciels |
| Autres Linux | `BLAST.Broadcaster_X.Y.Z_amd64.AppImage` | `chmod +x BLAST.Broadcaster_X.Y.Z_amd64.AppImage` puis la lancer |

Désinstaller : **Paramètres → Applications** sous Windows, `sudo apt remove blast-broadcaster` pour le `.deb`,
supprimer le fichier pour l'AppImage. Les réglages, la playlist et la bibliothèque restent dans
`%APPDATA%\fr.black-lab.blast` (Windows) ou `~/.config/fr.black-lab.blast` et `~/.local/share/fr.black-lab.blast` (Linux) :
une réinstallation les retrouve.

Les paquets ne contiennent pas l'outil de test `blast`, réservé à la compilation depuis les sources.

## Compiler depuis les sources sous Linux (Kubuntu, Ubuntu, Debian)

```bash
sudo apt install build-essential pkg-config cmake curl git \
    libasound2-dev libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev libsoup-3.0-dev
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"

git clone https://github.com/D-Goth/BLAST-Broadcaster.git
cd BLAST-Broadcaster
./scripts/install-linux.sh
```

Le script compile, puis installe pour l'utilisateur courant (sans `sudo`) :
- **BLAST Broadcaster** dans le menu des applications (Multimédia), avec son icône ;
- la commande `blast-broadcaster` (et l'outil de test `blast`) dans `~/.local/bin`.

Pour mettre à jour : `git pull` puis relancer le script. Pour désinstaller : `./scripts/install-linux.sh --uninstall`.

Sous Fedora : `sudo dnf install cmake alsa-lib-devel webkit2gtk4.1-devel gtk3-devel librsvg2-devel libsoup3-devel`.
Les captures OBS (SNAP) vont dans `~/Images/BLAST`.
PipeWire et PulseAudio sont pris en charge via leur couche de compatibilité ALSA.

## Compiler depuis les sources sous Windows 10 / 11

Tout se fait dans l'**Invite de commandes** (`cmd`), pas besoin de PowerShell.

**1. Les outils (une seule fois)**

```bat
winget install --id Git.Git -e
winget install --id Rustlang.Rustup -e
winget install --id Kitware.CMake -e
winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

Sans winget : [Git pour Windows](https://git-scm.com/download/win), [rustup](https://rustup.rs) (il propose d'installer
les outils C++ de Visual Studio : accepte) et [CMake](https://cmake.org/download/) (coche « Add CMake to the system PATH »),
qui sert à compiler l'encodeur Opus. WebView2, utilisé pour l'interface, est déjà présent sur Windows 10 et 11.
**Ferme puis rouvre l'invite de commandes** après ces installations.

**2. Récupérer et installer BLAST**

```bat
git clone https://github.com/D-Goth/BLAST-Broadcaster.git
cd BLAST-Broadcaster
scripts\install-windows.bat
```

Le script compile, copie BLAST dans `%LOCALAPPDATA%\Programs\BLAST Broadcaster` et crée l'entrée
**BLAST Broadcaster** dans le menu Démarrer (clic droit → Épingler à la barre des tâches).

- Mettre à jour : `git pull && scripts\install-windows.bat`
- Désinstaller : `scripts\install-windows.bat /uninstall` (les réglages restent dans `%APPDATA%\fr.black-lab.blast`)

Sous Windows, les mots de passe sont rangés dans le Gestionnaire d'identifiants, et le son passe par WASAPI.
Les captures OBS (SNAP) vont dans `Images\BLAST`.

## Utiliser l'interface

| Action | Comment |
|---|---|
| Ajouter des titres | **+ Fichiers** (sélection multiple, playlists M3U comprises), **+ Dossier** (sous-dossiers compris), ou glisser depuis Dolphin ou l'Explorateur Windows sur la playlist |
| Charger une platine | Glisser un titre (ou un fichier depuis Dolphin) sur la platine, boutons **A** / **B** de la ligne, ou double-clic (platine libre) |
| Réordonner | Glisser un titre dans la playlist |
| Enchaîner | **FONDU → A/B** démarre l'autre platine et fond vers elle, puis arrête la précédente |
| Auto-mix | Pioche dans la file **À suivre**, puis dans la playlist quand elle est vide, et enchaîne tout seul, avec la durée de fondu choisie (zone hachurée sur la barre de progression). Le fondu se cale sur la fin audible du titre : un blanc de fin (sous −50 dBFS) n'est pas joué à l'antenne |
| Titre suivant | Bouton **⏭** d'une platine : fondu vers l'autre platine ; si elle est vide, le prochain titre (file À suivre, sinon playlist) y est chargé puis enchaîné |
| Se déplacer | Cliquer sur la barre de progression |
| Volume d'une platine | Curseur **VOL** sous les boutons de chaque platine (de −∞ à +6 dB, double-clic pour revenir à 0 dB), avec son VU-mètre gauche/droite ; le réglage est gardé d'une session à l'autre |
| Pitch d'une platine | Curseur **PITCH** à droite des boutons (−16 % à +16 %) : accélère ou ralentit le titre, vitesse et tonalité ensemble comme sur une platine vinyle. Les temps affichés et l'auto-mix suivent la vitesse réelle. Valeur encadrée en orange quand le pitch n'est pas à 0 % ; double-clic sur le curseur ou clic sur la valeur pour revenir à 0 %. Non gardé entre deux sessions |
| Crans aimantés | Les curseurs de volume, pitch, crossfader, Voice FX, égaliseur, jingles et sons se collent légèrement sur leurs crans (0 dB, −6, −12…, crossfader au centre) quand on passe à côté ; un double-clic les remet sur leur cran principal (sauf le crossfader) |
| Pré-écoute (CUE) | Bouton **CUE** dans l'en-tête de chaque platine (jaune quand il est actif) : entendre une platine au casque sans l'envoyer à l'antenne. Dans **Réglages → Audio**, choisir la sortie : la même que l'antenne (tant qu'un CUE est allumé, antenne à gauche et pré-écoute à droite) ou une sortie dédiée (2e carte son, prise casque…), qui fait entendre le programme quand aucun CUE n'est allumé. Le flux diffusé n'est jamais modifié. Changement de sortie au prochain démarrage |
| Pochette et format | Chaque platine affiche la pochette du titre (intégrée au fichier, sinon `cover`, `folder`, `front`, `album` ou `albumart` en .jpg/.png/.webp dans son dossier) et une ligne de format : codec · bits · kHz · kbps · mono/stéréo. Clic sur la pochette pour l'agrandir, Échap pour fermer |
| Micro | **Appuyer pour parler** (ou **Espace** maintenu, touche modifiable) : ouvert tant qu'on appuie ; **🔒 VERROU** (ou touche **M**, modifiable) : verrouille le micro ouvert, re-cliquer pour le refermer |
| Retour micro | **Réglages → Audio** : le micro part toujours vers la diffusion ; « Entendre mon micro » le renvoie aussi vers les enceintes/le casque (désactivé par défaut, pas d'écho ni de Larsen) |
| Ducking | **AUTO** : la musique baisse automatiquement (niveau réglable, -12 dB par défaut) quand le micro est ouvert ; **Temps du ducking** règle la descente (0,2 s par défaut) et la remontée (0,8 s) de la musique |
| Égaliseur micro | Grave, médium, aigu (±12 dB) et coupe-bas ; volume micro et volume musique séparés |
| Effets voix | Sélecteur dans l'en-tête du Voice FX : Naturel, Podcast chaleureux, Voix radio FM, ASMR, Radio TSF 1930, Téléphone, Mégaphone, Cathédrale (porte de bruit, filtres, saturation « lampe », compresseur, de-esser, souffle, craquements ou réverbération selon l'effet). Le repli **Porte et compresseur** règle la porte et la dose de compression à la main (case **Auto** pour garder celles de l'effet) ; **Enregistrer** garde tes réglages comme preset perso, rangé sous « Mes presets » |
| Égalisation des titres | **Réglages → Audio → Égaliser le volume des titres (EBU R128)** : chaque titre est mesuré au chargement et corrigé (±12 dB au plus, sans dépasser 0 dBFS) vers le niveau visé : −14, −16, −18 ou −23 LUFS |
| Son antenne | Sélecteur **Son** du panneau MIX : Aucun traitement, Doux, Radio FM, Puissant (AGC, compresseur, limiteur à anticipation), Radio FM multibande et Puissant multibande (compression séparée des graves, médiums et aigus). Le VU **RÉD** montre la réduction de gain appliquée |
| Alarme de silence | **Réglages → Antenne FM** : seuil (−45 dBFS par défaut) et délai (10 s) ; en cas de silence, alerte seule, titre suivant, ou fichier / playlist M3U de secours placé en tête de « À suivre » et lancé. Surveille pendant la diffusion, ou tout le temps pour un émetteur toujours allumé. Pastille dans la barre du bas (rouge clignotant en cas d'alarme) |
| RDS | **Réglages → Antenne FM** : codeur en réseau (TCP) ou sur port série (COM3, /dev/ttyUSB0), protocole texte simple (`PS=` / `RT=`) ou UECP ; nom de station sur 8 caractères et RadioText selon un modèle (`{artiste} - {titre}`, `{morceau}`, `{station}`), envoyé à chaque titre, et le nom hors morceau pendant les jingles. **Tester le RDS** envoie un texte d'essai. Les accents passent en UECP et sont simplifiés en texte simple |
| Sortie émetteur | **Réglages → Antenne FM → Sortie émetteur** : choisis la carte son reliée à l'émetteur ou au codeur FM. Elle reçoit le son antenne traité (micro compris), jamais la pré-écoute ni le retour micro, pendant que tes enceintes et ton casque gardent leur propre sortie. Pris en compte au redémarrage |
| Contrôleur MIDI | **Réglages → Studio MIDI** : choisis le contrôleur et, s'il a des voyants, sa sortie ; **Apprendre** puis bouge le fader ou appuie sur le bouton. Faders et potards pilotent volumes des platines, crossfader, niveaux micro et musique, sons et jingles ; boutons : toutes les actions des raccourcis clavier. Les voyants des boutons lecture, micro et auto-mix s'allument tout seuls |
| Mélanger | **Mélanger ▾** dans la barre de la playlist : ordre aléatoire, mélange qui espace au maximum les titres d'un même artiste, ou retrait des doublons (même fichier, ou même titre et même artiste) |
| Playlists M3U | **Enregistrer…** écrit la playlist en M3U (`.m3u8`, lisible par SAM, Winamp, VLC). Pour rouvrir une playlist : **+ Fichiers**, glisser le fichier `.m3u` sur la playlist, ou le passer en argument au lancement |
| Reprise | La playlist et la file À suivre sont enregistrées deux secondes après chaque changement (`playlist.json` à côté de `blast.db`) et rechargées au démarrage ; les titres qui étaient sur les platines reviennent en tête de la file : après un plantage ou une coupure de courant, tout est là |
| Raccourcis clavier | **Réglages → Raccourcis** : chaque action (parler, verrou, fondu, auto-mix, lecture/pause des platines, couper les sons, bureaux, emplacements 1 à 12 de la page de pads, chaque pad, chaque jingle) reçoit la touche ou la combinaison de ton choix (Ctrl+F1, Ctrl+Alt+F13… pratique avec un clavier macro) ; clic droit sur un pad → **Raccourci clavier…**. Cocher **global** fait marcher un raccourci même quand BLAST n'est pas la fenêtre active (OBS, jeu) : sous Windows et Linux X11 ; en session Wayland il peut ne pas répondre quand une autre application a le focus. D'origine : F1–F12 pour les pads, Espace pour parler, M pour le verrou, Ctrl+1/2/3 pour les bureaux |
| Bureaux A/B/C | Boutons **A · B · C** de la barre du haut ou **Ctrl+1/2/3** : A Antenne, B Préparation (ou automatisation la nuit), C Live et chat. Les panneaux du bas (Playlist, À suivre, Historique, Chat, Voice FX, Sound FX) se rangent en colonnes : glisser un onglet sur un autre panneau les regroupe en onglets, sur son bord gauche/droit ou bas il prend sa propre place ; les séparateurs se tirent à la souris. Le menu **⋮** affiche ou masque les panneaux et réinitialise le bureau. Chaque bureau est gardé dans les réglages |
| File « À suivre » | Les titres qui passent **avant** la playlist : demandes `!request` acceptées, titres des grilles, titres envoyés depuis la playlist (bouton **→** ou glisser) ou fichiers déposés dessus. Réordonner au glisser, **↩** pour renvoyer un titre en tête de playlist, **✕** pour le retirer. Quand elle est vide, l'auto-mix reprend la playlist. Gardée après un redémarrage ou un plantage |
| Historique | Panneau **HISTORIQUE** : chaque passage avec l'heure, le type (morceau, jingle, pub), la durée réellement diffusée, l'état de la diffusion et le nombre d'auditeurs ; filtres **Tout / Morceaux / Jingles / Pubs** ; **Exporter…** par catégorie et par période (mois en cours par défaut), pour les bilans et les déclarations de droits |
| Grilles (clockwheels) | **Réglages → Grilles** : ajoute les dossiers de ta musique (**Bibliothèque**), crée des **Catégories** (genres, années, BPM, dossiers, type ; genres et artistes exclus, durée minimale et maximale, temps de repos « pas rejoué avant X h » ; le nombre de titres correspondants s'affiche en direct), compose des **Grilles** (suite de catégories jouée en boucle), crée des **Émissions** (une playlist M3U jouée dans l'ordre, pour un événement ou une émission spéciale) et peins le **Planning** de la semaine. Une catégorie peut aussi piocher dans une ou plusieurs playlists M3U (thème, style). Avec l'auto-mix actif, BLAST garde 3 titres d'avance dans la playlist selon la grille de l'heure (affichée à côté de MIX), en favorisant les titres pas entendus depuis longtemps et en respectant les règles de séparation ; tu peux tout corriger avant que ça passe |
| Type d'un titre | Clic droit sur une ligne de la playlist, de la file À suivre ou de l'historique : **Morceau**, **Jingle**, **Pub**, ou **Automatique (dossier)** pour revenir au classement par nom de dossier. La correction est gardée dans la base (partagée entre postes avec MariaDB) et corrige aussi les passages déjà enregistrés |
| Heure pile | Dans une grille ou une émission, coche **Démarrer à l'heure pile** : à l'heure, la file de l'heure précédente est remplacée ; un titre qui déborde a 30 s pour finir, sinon BLAST enchaîne en fondu. Un jingle ou une voix de l'heure peut passer par-dessus, musique baissée. Juste avant l'heure, l'auto-mix choisit des titres qui tiennent dans le temps restant |
| Voice tracking | Bouton **Voix** du panneau À SUIVRE : enregistre ta voix sans l'envoyer à l'antenne, **Stop** la place en tête de la file (**✕** annule). Avec l'auto-mix, elle démarre 3 s avant la fin du titre en cours, musique baissée, et le titre suivant démarre 2 s avant la fin de la voix (réglable dans **Réglages → Automatisation**). Les voix sont rangées dans Musique/BLAST/VOIX |
| Verre dépoli | **Réglages → Apparence** : choisis une image de fond, les panneaux deviennent translucides et floutés par-dessus ; flou, opacité et assombrissement réglables en direct, désactivable à tout moment |
| Jingles | Onglet **JINGLES** du panneau Sound FX : **Dossier…** choisit le dossier de tes jingles, clic sur un jingle pour le lancer à l'antenne par-dessus la musique (re-clic = stop), volume et **STOP** propres. Les fichiers rangés dans un dossier nommé « Jingles » ou « Pubs » (mots-clés réglables dans Réglages → Automation) sont aussi reconnus dans la playlist |
| Règles de séparation | **Réglages → Automation** : pas le même artiste avant 120 min, pas le même titre avant 240 min (réglables). L'auto-mix et le bouton Suivant sautent les titres en attente, marqués d'une horloge dans la playlist |
| Soundboard | 36 pads sur 3 pages ; clic ou touche de l'emplacement (**F1 à F12** d'origine, modifiables) pour jouer (re-clic = stop), **STOP** coupe tout ; glisser un fichier (ou un titre de la playlist) sur un pad pour l'assigner ; clic droit : choisir, renommer, **Raccourci clavier…** (une touche propre à ce pad), mode (**normal**, **boucle** jusqu'au re-clic, **maintenu** tant que le clic ou la touche est tenu), couleur, vider |
| Thèmes | Sélecteur en haut à droite ; **Thèmes…** indique le dossier où déposer tes propres fichiers `.toml` |
| Diffuser | **Réglages → Diffusion** : ajouter une sortie (Icecast, Shoutcast v1 ou v2), choisir son format (MP3, ou Opus et Ogg Vorbis vers Icecast) et son débit, **Tester la connexion**, **Enregistrer** ; puis bouton **DIFFUSER** dans la barre du haut pour lancer ou arrêter la diffusion (durée et auditeurs s'y affichent) ; le **+** à côté ouvre le détail de chaque sortie. En Opus et Vorbis, le titre en cours voyage dans le flux et s'affiche dans les lecteurs (Icecast 2.4 n'affiche pas encore celui d'un flux Opus dans ses propres pages) |
| Chat | **Réglages → Chat** : active une ou plusieurs sources, puis panneau **CHAT** → **Connecter** (menu **⋮** pour l'afficher sur un bureau). **Twitch direct** : indique ta chaîne (lecture anonyme) ; pour que BLAST réponde, ajoute un compte et son jeton (`twitch token -u -s "chat:read chat:edit"` avec Twitch CLI). **Social Stream Ninja** (gratuit) : YouTube, TikTok, Kick, Facebook et des dizaines d'autres ; active dans SSN « Enable remote API control of extension » et « Send chat messages to API server », puis colle l'identifiant de session. Chaque message porte le logo de sa plateforme, les réponses repartent sur la plateforme du viewer |
| Commandes viewers | `!np` répond avec le titre à l'antenne ; `!request Artiste - Titre` (ou `!sr`) cherche le titre dans la bibliothèque et l'ajoute aux **Demandes** à droite du chat : **Jouer ensuite** le place dans la file **À suivre**, après les demandes déjà acceptées, **Refuser** le retire ; `!sfx nom` lance le pad Sound FX du même nom (désactivé par défaut). Option : annoncer chaque nouveau titre dans le chat |
| Serveur Icecast | **Réglages → Serveur Icecast** : ajoute ton Icecast local (détecté dans Program Files) ou un VPS. **Démarrer / Arrêter**, tableau de bord en direct (auditeurs, pic, sources, débit, graphique, mountpoints), **Configuration** et **Mountpoints** par formulaires (une sauvegarde de `icecast.xml` avant chaque écriture), **Auditeurs** avec déconnexion, **Journal**. Pour un VPS, renseigne la connexion SSH dans l'onglet **CONNEXION** (voir [Icecast sur un VPS](#icecast-sur-un-vps-par-ssh)). **Diffuser BLAST ici** crée la sortie correspondante dans Réglages → Diffusion |
| OBS / LENS | **Réglages → Aura** : logiciel (OBS Studio, port 4455, ou Black-Lab LENS, port 4456), adresse, port, mot de passe et source texte « Now Playing » ; puis onglet **AURA** (à côté de SOUND FX) ou bouton **OBS** / **LENS** de la barre du haut |
| Blind test | Affichez le panneau **Blind test** (menu des panneaux, bureau C par défaut) et glissez-y des titres. Réglages repliables : durée de l'extrait (20 à 30 s), texte des sorties (« Qui chante ? »), délai de la réponse (15 s), jingle d'attente en boucle, enchaînement automatique. **Lancer**, **Révéler maintenant**, **Extrait suivant**, **Arrêter** (aussi au clavier et en MIDI). Pendant l'extrait, Icecast, OBS, LENS, le chat et le RDS ne reçoivent que le masque ; les platines de BLAST montrent le vrai titre. Départ de chaque extrait réglable (m:ss) ou au hasard. Pour chaque extrait, faites deviner l'artiste ou le titre. Avec **Réglages → Chat → Eva**, les manches partent sur Discord avec trois mauvaises réponses tirées de la bibliothèque |
| Son vers LENS (Aura) | **Réglages → Aura → Son vers LENS** : coche **Envoyer le son antenne à LENS**, choisis **Ce PC** ou **Réseau local** (mot de passe Aura obligatoire, port 4460 à ouvrir dans le pare-feu), puis redémarre BLAST. Dans LENS, ajoute la source audio **BLAST (Aura)** : son antenne traité sans pré-écoute, titre en cours affiché, sans pilote ni câble virtuel |
| Pilotage OBS / LENS | STREAM, REC, PAUSE REC, REPLAY, SNAP (capture dans `~/Images/BLAST`), MUTE et volume d'une source audio, changement de scène ; minuteurs ▶ stream et ⏺ enregistrement dans la barre du haut. Ces commandes et les scènes 1 à 9 ont aussi leurs raccourcis clavier et MIDI (section **OBS / LENS**), et les voyants MIDI suivent le stream et l'enregistrement |
| Son antenne vers OBS / LENS | **Réglages → Audio → Son antenne vers OBS / LENS** : le son antenne traité, micro compris, sans pré-écoute. Sous Linux, choisis **Entrée virtuelle** : BLAST crée un micro « BLAST — antenne » (retiré en quittant) à ajouter dans OBS ou LENS comme **Capture d'entrée audio** (demande pactl et pacat, paquet pulseaudio-utils). Sous Windows, avec un câble virtuel comme VB-CABLE : « CABLE Input » ici, « CABLE Output » dans OBS ; sans pilote, la source OBS **Capture audio d'application** capte BLAST mais avec la pré-écoute. Dans tous les cas, coupe la capture du bureau. Pris en compte au redémarrage |

**Diffusion** : le bouton passe au vert (**EN DIRECT n/n**) quand toutes les sorties actives sont connectées.
Il affiche aussi la **durée de diffusion** et le **nombre d'auditeurs** (👤 en cours · max), relevés toutes les 10 secondes
sur le serveur (`status-json.xsl` pour Icecast, `7.html` pour Shoutcast v1, `stats` pour Shoutcast v2). Le détail par sortie
est dans le panneau ouvert par le **+** à côté du bouton, dans son infobulle et dans Réglages → Diffusion. En cas de coupure,
BLAST se reconnecte tout seul toutes les 5 secondes ; un mot de passe refusé arrête la sortie concernée.
Le titre en cours (« Artiste - Titre » de la platine à l'antenne) est envoyé au serveur à chaque changement.

**Mots de passe** : rangés dans le trousseau du système (KWallet sous KDE), jamais dans le fichier de réglages.
Si le trousseau est indisponible, BLAST le signale et garde le mot de passe en mémoire pour la session uniquement.
Les autres réglages sont dans `~/.config/fr.black-lab.blast/config.toml` (Windows : `%APPDATA%\fr.black-lab.blast\config.toml`).

Le micro se choisit dans **Réglages → Audio** (pris en compte au redémarrage). Le VU-mètre MIC montre le niveau
d'entrée même micro fermé, pour régler son gain avant de prendre l'antenne.

Un titre chargé mais pas encore joué, remplacé par un autre, retourne en tête de playlist.
Les fichiers illisibles restent dans la playlist, marqués ⚠, et sont sautés par l'auto-mix.

## Premiers pas avec Icecast

Icecast est un serveur de diffusion libre et gratuit (Windows et Linux), qui remplace le serveur SHOUTcast.
La différence qui surprend en venant de SHOUTcast : le **point de montage** (mountpoint).

- SHOUTcast v1 diffuse un seul flux par port : les auditeurs ouvrent `http://adresse:8000/`.
- Icecast peut héberger plusieurs flux sur le même port, chacun à son adresse : `http://adresse:8000/live`
  pour la radio en 320 kb/s, `http://adresse:8000/mobile` en 64 kb/s… `/live` n'est qu'un nom, choisis le tien.
- **Inutile de déclarer un point de montage** : Icecast accepte n'importe lequel du moment que la source donne le
  mot de passe des sources. Il apparaît quand BLAST se connecte et disparaît quand il se déconnecte.

Le chemin le plus court :

1. **Réglages → Serveur Icecast** : ajoute ton installation (détectée dans Program Files sous Windows).
2. Onglet **CONFIGURATION** : si le fichier est en lecture seule (Program Files), **Copier la configuration dans
   BLAST** ; change les trois mots de passe (le bouton dé en génère), puis **Enregistrer et démarrer**. Laisse vide
   le champ « Compatibilité Shoutcast » des ports, réservé aux vieux logiciels.
3. **TABLEAU DE BORD** → **Créer la sortie BLAST vers /live** (ou, à la main, Réglages → Diffusion : Icecast 2,
   `localhost`, port 8000, point de montage `/live`, identifiant `source`, mot de passe des sources).
4. **DIFFUSER**, puis écouter dans VLC : `http://adresse-du-pc:8000/live`.

L'onglet **MOUNTPOINTS** est facultatif : il sert à donner des règles à un flux précis (limite d'auditeurs, mot de
passe propre, **secours** vers un autre flux si ta diffusion tombe, nom et genre imposés).

Pour être écouté depuis Internet, il faut aussi ouvrir le port d'Icecast (8000 par défaut) dans le pare-feu de
l'ordinateur et le rediriger sur ta box.

## Plusieurs postes avec MariaDB / MySQL

Par défaut, l'historique et la bibliothèque sont dans un fichier SQLite sur le poste. Pour que plusieurs postes
d'une même radio partagent l'historique (et donc les règles de séparation et la rotation), BLAST peut utiliser une
base MariaDB ou MySQL : sur ton NAS, un serveur de la radio ou un hébergement. Grilles, catégories et réglages
restent propres à chaque poste. Les postes doivent voir la musique **au même chemin** (même lecteur réseau sous
Windows, même point de montage sous Linux), puisque c'est le chemin qui identifie un titre.

1. **Réglages → Automatisation → Base de données → MariaDB / MySQL**, puis **Script SQL de création…** : le
   script s'affiche et est copié. Remplace `CHANGE_MOI` par un vrai mot de passe, puis lance-le en
   administrateur (HeidiSQL, phpMyAdmin, ou `mariadb -u root -p < script.sql`). Il crée la base `blast` et
   l'utilisateur `blast` ; BLAST crée ensuite lui-même ses tables.
2. Pour limiter l'accès à ton réseau local, remplace `'blast'@'%'` par `'blast'@'192.168.1.%'` (adapte à ton
   réseau). Sous MariaDB, si BLAST tourne sur la machine du serveur, crée aussi `'blast'@'localhost'`.
3. Renseigne serveur, port (3306), base, utilisateur et mot de passe, puis **Tester la connexion**. Coche
   **Connexion chiffrée (TLS)** si le serveur l'accepte ; un serveur avec son propre certificat (cas courant
   sur un NAS) demande aussi **Accepter un certificat auto-signé**.
4. **Copier vers MariaDB** envoie l'historique et la bibliothèque de ce poste (sans doublons : tu peux le faire
   depuis chaque poste). Le fichier local est conservé.
5. **Enregistrer** : BLAST bascule sur MariaDB.

Si le serveur ne répond plus, BLAST continue de jouer, te prévient et écrit l'historique sur le poste ; il
réessaie chaque minute et, au retour du serveur, y recopie les diffusions faites entre-temps.

Le mot de passe est rangé dans le trousseau du système, comme ceux d'Icecast.

## Icecast sur un VPS par SSH

BLAST administre un Icecast installé sur un serveur Linux (Debian, Ubuntu) avec le client OpenSSH du système :
déjà présent sous Linux, et sous Windows 10/11 dans **Paramètres → Système → Fonctionnalités facultatives →
Client OpenSSH**. Connexion par clé uniquement, jamais par mot de passe.

1. Sur ton PC, crée une clé si tu n'en as pas (invite de commandes ou terminal) : `ssh-keygen -t ed25519`
2. Sur le VPS, crée un utilisateur dédié et autorise ta clé :

   ```bash
   sudo adduser --disabled-password blast
   sudo mkdir -p /home/blast/.ssh
   sudo nano /home/blast/.ssh/authorized_keys   # colle le contenu de id_ed25519.pub
   sudo chown -R blast:blast /home/blast/.ssh && sudo chmod 700 /home/blast/.ssh
   ```

3. Toujours sur le VPS, autorise uniquement ce dont BLAST a besoin, sans mot de passe (`sudo visudo -f /etc/sudoers.d/blast`) :

   ```
   blast ALL=(root) NOPASSWD: /usr/bin/systemctl start icecast2, /usr/bin/systemctl stop icecast2, \
     /usr/bin/systemctl restart icecast2, /usr/bin/cat /etc/icecast2/icecast.xml, \
     /usr/bin/tee /etc/icecast2/icecast.xml, /usr/bin/cp -p /etc/icecast2/icecast.xml /etc/icecast2/icecast.xml.blast-*, \
     /usr/bin/rm -f -- /etc/icecast2/icecast.xml.blast-*, /usr/bin/tail -n * /var/log/icecast2/*.log, \
     /usr/bin/journalctl -u icecast2 *
   ```

4. Dans BLAST, **Réglages → Serveur Icecast → + Ajouter un serveur → Distant**, onglet **CONNEXION** : adresse
   et port d'Icecast (tableau de bord), puis adresse SSH, utilisateur `blast`, clé privée (vide : celle de
   l'agent SSH ou `~/.ssh/id_ed25519`). **Tester SSH** vérifie la connexion, le service et sudo.

Les onglets **CONFIGURATION**, **MOUNTPOINTS** et **JOURNAL** et les boutons **Démarrer / Arrêter / Redémarrer**
marchent alors comme pour un Icecast local. Avant chaque envoi, l'ancien `icecast.xml` est sauvegardé sur le
serveur (`icecast.xml.blast-AAAAMMJJ-HHMMSS`, 10 versions gardées). L'empreinte du serveur est retenue à la
première connexion : si elle change ensuite, BLAST refuse de se connecter.

## Mettre à jour

BLAST vérifie au démarrage si une nouvelle version est publiée sur GitHub et te prévient
(désactivable dans **Réglages → À propos**, où se trouve aussi le bouton « Vérifier maintenant »).

**Installé depuis la page des versions** (`.exe` Windows, AppImage ou `.deb` Linux) : le bandeau propose
**Installer et redémarrer**. BLAST télécharge le paquet, vérifie sa signature, enregistre la playlist puis
redémarre sur la nouvelle version. L'installation est refusée tant que la diffusion tourne, que le micro est
ouvert ou qu'une platine est en lecture. Avec le `.deb`, Linux demande ton mot de passe administrateur.

**Compilé depuis les sources** : la mise à jour intégrée est désactivée ; dans le dossier du projet :

- Linux : `git pull && ./scripts/install-linux.sh`
- Windows (invite de commandes) : `git pull && scripts\install-windows.bat`

Les paquets Linux embarquent une fiche AppStream (`packaging/linux/fr.black-lab.blast.metainfo.xml`) :
Discover et GNOME Logiciels y lisent l'auteur, la licence, la description et les captures d'écran.

En cas de souci, l'onglet **À propos** ouvre le dossier du journal `blast.log` (aucun mot de passe n'y figure).

## Développer

```bash
cargo build --release
cargo test
./target/release/blast-broadcaster ~/Musique
```

Le code ne contient pas de commentaires : chaque élément porte un code de référence (`// [MIX-12]`)
défini dans [docs/NOMENCLATURE.md](docs/NOMENCLATURE.md). Après une modification, régénérer ce document :

```bash
python3 scripts/nomenclature.py          # régénère docs/NOMENCLATURE.md
python3 scripts/nomenclature.py --check  # ce que vérifie la CI
```

La CI GitHub (Linux et Windows) vérifie le formatage, clippy sans avertissement, les tests et la nomenclature.
Elle utilise une version de Rust figée (`.github/workflows/ci.yml`) : on la monte volontairement, pour qu'une
nouvelle règle de clippy ne casse pas la CI sans prévenir.

## Outil de test en ligne de commande

```bash
./target/release/blast devices
./target/release/blast info ~/Musique/*.mp3
./target/release/blast play titre1.mp3 titre2.flac jingle.ogg --fade 6
./target/release/blast render titre1.mp3 titre2.flac -o mix.wav --fade 6
```

| Commande | Rôle |
|---|---|
| `devices` | Liste les sorties audio (`*` = sortie par défaut) |
| `info` | Durée, fréquence d'origine et tags de chaque fichier |
| `play` | Joue la liste en alternant les platines A et B, avec fondu enchaîné automatique |
| `render` | Calcule le même mix hors-ligne et l'écrit en WAV, pour vérifier sans enceintes |

Options utiles : `--fade <secondes>`, `--device "<nom>"` pour `play`, `--rate` et `--pcm16` pour `render`.

Formats lus : MP3, AAC/M4A, ALAC, FLAC, Ogg Vorbis, Opus, WAV, AIFF, MKV/WebM audio. Les fichiers sont rééchantillonnés à la fréquence de la sortie. Un titre de 10 minutes ou plus (mix, émission) est lu en flux : BLAST n'en garde qu'une fenêtre d'environ 24 secondes en mémoire.

## Licence

- **Code** : [PolyForm Noncommercial 1.0.0](LICENSE) — libre pour tout usage non commercial (personnel, associatif, éducatif, recherche).
- **Ressources** (thèmes, documentation, visuels) : [CC BY-NC 4.0](LICENSE-ASSETS).
- **Nom et logo** : non couverts par ces licences, voir [TRADEMARK.md](TRADEMARK.md).

Pour un usage commercial, contacter l'auteur.

---

© 2026 Loïc HERAUDEAU (D-Goth) — [black-lab.fr](https://black-lab.fr)
