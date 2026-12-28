# Architecture

## Vue d'ensemble

```
┌──────────────────────────────────────────────────────────────────┐
│                    Interface (Tauri : HTML/CSS/JS)               │
│   platines · crossfader · soundbox · file · chat · OBS · thèmes  │
└───────────────▲──────────────────────────────────┬───────────────┘
                │ événements (état, VU, titre)     │ commandes
┌───────────────┴──────────────────────────────────▼───────────────┐
│                      Bus de commandes / événements               │
└──────┬─────────────┬───────────────┬──────────────┬──────────────┘
       │             │               │              │
┌──────▼─────┐ ┌─────▼──────┐ ┌──────▼──────┐ ┌─────▼─────┐ ┌──────────┐
│ blast-core │ │ blast-cast │ │blast-library│ │blast-aura │ │blast-live│
│ moteur     │─▶ encodeurs  │ │ bibliothèque│ │ OBS       │ │ chat     │
│ audio      │ │ Icecast/SC │ │ file, autoDJ│ │ websocket │ │ commandes│
└──────┬─────┘ └────────────┘ └─────────────┘ └───────────┘ └──────────┘
       │
   cpal : WASAPI / ASIO · CoreAudio · ALSA / JACK / PipeWire
```

## Principes

- **Le thread audio est sacré.** Il ne fait ni allocation, ni verrou bloquant, ni accès disque ou réseau.
  Il communique avec le reste via des files sans verrou (ring buffers). Une coupure d'antenne est le pire bug possible.
- **Un seul mix master**, distribué en parallèle vers la sortie locale, chaque encodeur de `blast-cast` et OBS.
- **La pré-écoute (PFL)** est un bus séparé, envoyé vers un autre périphérique de sortie.
- **L'interface ne possède aucun état audio** : elle envoie des commandes et affiche les événements reçus.
- **OBS est piloté, pas embarqué** : obs-websocket v5, aucune liaison avec libobs.

## Moteur audio (M1)

| Fichier | Rôle |
|---|---|
| `blast-core/src/decode.rs` | Ouverture d'un fichier, décodage en stéréo flottante, lecture des tags titre/artiste |
| `blast-core/src/resample.rs` | Rééchantillonnage sinc (rubato) vers la fréquence de la sortie |
| `blast-core/src/mixer.rs` | Mixeur temps réel : platines A/B, crossfader à puissance constante, auto-mix, événements |
| `blast-core/src/engine.rs` | Sortie cpal : thread audio, files de commandes et d'événements, récupération mémoire |

**Commandes** (`Command`) : `Load`, `Eject`, `Play`, `Pause`, `Stop`, `Seek`, `SetDeckGain`,
`SetCrossfader`, `StartCrossfade`, `SetMaster`, `SetAutoMix`.

**Événements** (`Event`) : `Ended`, `AutoTransition`, `CrossfadeDone`, et `Tick` dix fois par seconde
(état des platines, position du crossfader, crêtes du master). Les `Tick` passent par une file séparée :
s'ils s'accumulent, seul le plus récent est gardé, et ils ne peuvent jamais bloquer un événement important.

**Auto-mix** : quand la platine à l'antenne arrive à `fade_frames` de sa fin et que l'autre est chargée,
l'autre démarre et le crossfader glisse vers elle. Si la platine suivante est chargée trop tard
(fichier long à décoder après un jingle court), elle démarre dès qu'elle est prête.

**Mémoire** : le thread audio ne libère jamais une piste. Une piste remplacée est renvoyée par une file
« poubelle », vidée par `Engine::collect_garbage()` côté application.

**Mémoire des titres** : un titre court est décodé en mémoire (environ 23 Mo par minute à 48 kHz) ; à partir de
10 minutes, il est lu en flux (voir ci-dessous). Le master passe par la chaîne antenne (AGC, compresseur, limiteur).

### Lecture en flux et fin audible (M1.5)

`load_track` décide au chargement : un titre de moins de 10 minutes est décodé entièrement en mémoire, comme avant
(réactivité des pads, sauts instantanés). Un titre plus long (mix, émission enregistrée) est lu en flux (`stream.rs`) :

- un **fil de décodage** remplit une fenêtre de 48 blocs d'une demi-seconde (24 s) en avance sur la lecture, avec un
  rééchantillonneur sinc en continu. Quand la platine saute ailleurs (clic sur la barre, point de repère), le fil
  voit la nouvelle position, se place dans le fichier et reprend ; la platine joue un court silence le temps du
  premier bloc ;
- les blocs sont des tableaux d'atomiques protégés par un verrou de séquence : le fil audio ne prend aucun verrou,
  n'alloue rien et ne contient aucun code `unsafe`. Une image absente est rendue silencieuse, jamais attendue ;
- un **fil d'analyse** relit le titre à part pour mesurer sa fin audible et son volume perçu (EBU R128 par blocs,
  sans garder le titre en mémoire), puis règle le gain d'égalisation du flux ;
- les deux fils s'arrêtent quand plus aucune platine ne garde le titre.

Un mix d'une heure occupe environ 9 Mo au lieu de 1,3 Go. La **fin audible** (dernière image au-dessus de
−50 dBFS) est mesurée pour tous les titres ; l'auto-mix cale son fondu dessus, pour ne pas jouer un blanc de fin.

**Forme d'onde (M3b)** : chaque titre porte 800 crêtes sur un octet (`Track::waveform`). Un titre décodé
entièrement les calcule au décodage ; un titre lu en flux les reçoit du fil d'analyse, qui les publie avec la fin
audible. La vue de platine annonce une onde prête (`wave`, clé du chargement) et la fin audible (`end`, fraction du
titre) ; l'interface demande alors les crêtes en binaire (`deck_wave`) une seule fois par titre et les dessine dans
un canevas, partie jouée à la couleur de la platine. La zone de fondu de l'auto-mix se termine sur la fin audible,
marquée d'un trait pointillé.
Opus est décodé par libopus (pré-saut retiré), Symphonia ne fournissant que le conteneur Ogg.

## Application de bureau (M3a)

```
 app/ui (HTML/CSS/JS)  ── invoke("blast", {cmd}) ──▶  api.rs ──▶ file de commandes
        ▲                                                         │
        │ événements blast://state (10/s), blast://playlist,      ▼
        │ blast://upnext, blast://blocked, notice, cast, pads,    controller/ (thread dédié)
        │ obs, history, chat ; blast://hotkey vient de hotkeys.rs
        └──────────────────────────────────────────────── │  possède Engine, Playlist, Caster,
                                                           │  AuraClient, Library
                                                           ├─ threads de décodage
                                                           ├─ threads de scan (dossiers, tags)
                                                           └─ threads de statistiques
```

| Fichier | Rôle |
|---|---|
| `src-tauri/src/main.rs` | Démarrage : journal, réglages, contrôleur, fichiers passés en argument |
| `src-tauri/src/api.rs` | Commandes Tauri appelées par l'interface (réglages, tests de connexion, export, mises à jour) |
| `src-tauri/src/controller/` | Thread qui possède le moteur, découpé par domaine (voir ci-dessous) |
| `src-tauri/src/playlist.rs` | Playlist (insertion, déplacement, retrait), parcours récursif des dossiers, lecture rapide des tags |
| `src-tauri/src/config.rs` | Réglages `config.toml` (jamais de mot de passe), écriture atomique |
| `src-tauri/src/secrets.rs` | Mots de passe dans le trousseau du système, repli en mémoire |
| `src-tauri/src/journal.rs` | Journal `blast.log` (rotation à 1 Mo) |
| `src-tauri/src/update.rs` | Vérification des versions publiées sur GitHub et type d'installation (paquet ou sources) |
| `src-tauri/src/hotkeys.rs` | Raccourcis clavier globaux (plugin global-shortcut) |
| `src-tauri/src/icecast.rs` | Gestion des serveurs Icecast côté application |
| `src-tauri/src/themes.rs` | Thèmes intégrés (`themes/*.toml` compilés dans le binaire) et thèmes utilisateur |
| `ui/js/` | Modules ES : `core` (outils communs), `main` (démarrage et abonnements), `layout` (bureaux et panneaux), `decks`, `playlist`, `queue` (file À suivre), `vlist`, `dnd`, `detents` (crans des curseurs), `cast`, `settings`, `voice`, `pads`, `jingles`, `obs`, `chat`, `icecast`, `rotation`, `shortcuts`, `appearance`, `theme`, `update` |

**Contrôleur** (`controller/`) : `mod.rs` tient la boucle principale (toutes les 15 ms) et l'aiguillage ;
chaque domaine a son module et son état : `decks.rs` (platines, fondus, auto-mix), `playlist_ops.rs`,
`automation.rs` (règles de séparation, historique, purge), `cast.rs` (sorties, auditeurs),
`obs.rs`, `pads.rs`, `voice.rs`, et `views.rs` pour les structures envoyées à l'interface.
Le contrôleur n'appelle pas Tauri directement : il passe par le trait `Ui` ([CTL-01]), remplacé dans
`controller/tests.rs` par une interface qui enregistre les événements. Les tests y pilotent le contrôleur
de bout en bout (fichiers WAV générés, base SQLite en mémoire, moteur absent).

**Listes longues** : la playlist et l'historique passent par `vlist.js` ([UI-102]). Seules les lignes visibles
(plus une marge, [UI-101]) existent dans le DOM ; un espaceur donne la hauteur totale. Une playlist de 40 000 titres
se mélange donc sans reconstruire 40 000 lignes. Les motifs d'attente des règles de rotation arrivent à part
(`blast://blocked`, [CTL-154]) toutes les 30 s, sans renvoyer toute la playlist.

**File « À suivre »** : une seconde `Playlist` (`upnext`) dont les identifiants commencent à 2^40 ([PL-23]), pour
qu'une commande (`remove`, `move`, `load_entry`) trouve sa liste sans ambiguïté. `take_next_auto` ([CTL-69]) sert
d'abord le premier titre lisible de la file, sans règle de séparation (choix délibéré), puis la playlist avec les règles.
La file reçoit les demandes acceptées (après les demandes déjà en tête), les titres des grilles quand la file et la
playlist sont presque vides, les titres transférés (`transfer`, [CTL-196]) et les fichiers déposés (`add_paths` avec
`queue`). Elle part vers l'interface par `blast://upnext` et est sauvegardée avec la playlist.

**Reprise de la playlist** : chaque publication de la playlist la marque comme modifiée ; au plus 2 s après
([CTL-155]), un instantané part vers un fil dédié qui écrit `playlist.json` (fichier temporaire, `sync_all`, renommage,
[PL-18]). Les tags y sont gardés, la reprise ne relit donc aucun fichier audio. À la fermeture, `RunEvent::Exit`
([APP-44]) fait écrire la playlist tout de suite.

**Chat** : `blast-live` se connecte à l'IRC de Twitch (`irc.chat.twitch.tv:6697`, TLS par rustls, certificat vérifié
par le magasin du système). Sans compte, il se présente en `justinfan…` et ne fait que lire ; avec un compte et un jeton
(trousseau, [SEC-08]), il peut écrire, au plus un message toutes les 1,6 s ([LIVE-09]). Le client tourne dans son propre
fil et passe ses événements au contrôleur (`Work::Chat`), avec un numéro de connexion qui fait ignorer les restes d'une
connexion fermée ([CTL-171]). Le contrôleur traite les commandes ([CTL-179]) et garde la file des demandes ([CTL-180]).
L'IRC reste ouvert en lecture anonyme ; EventSub, que Twitch recommande pour les bots, demanderait un compte même pour lire.
Les autres plateformes passent par Social Stream Ninja (`ssn.rs`) : un WebSocket vers
`wss://io.socialstream.ninja/join/SESSION/4/1` reçoit les messages (canal 4) et envoie `sendChat` (canal 1), avec
`target` pour viser une plateforme ([LIVE-27]). Les deux sources sont interchangeables : le contrôleur ne voit que des
`ChatEvent` étiquetés par leur source ([CTL-185]). Une réponse repart par la source et sur la plateforme du viewer
([CTL-177]) ; les messages Twitch relayés par SSN sont ignorés quand Twitch direct est actif, pour éviter les doublons.
Si SSN disparaissait, Twitch direct continuerait de fonctionner, et une autre source pourrait prendre sa place.

**Journal** : `blast.log` dans le dossier de données (`~/.local/share/fr.black-lab.blast/logs` sous Linux,
`%LOCALAPPDATA%\fr.black-lab.blast\logs` sous Windows). Avertissements et erreurs affichés à l'utilisateur
y sont recopiés, ainsi que les erreurs qui n'ont pas besoin de l'interrompre (statistiques, bibliothèque).
Aucun mot de passe n'y est écrit.

**Mises à jour** : au démarrage (désactivable), `check_update` interroge
`api.github.com/repos/D-Goth/BLAST-Broadcaster/releases/latest` avec le magasin de certificats du système
(fonctionne derrière un proxy d'entreprise). Une version plus récente et non ignorée est annoncée par une
notification. Le numéro de version vient du workspace (`Cargo.toml`), seule source.
Une copie installée par paquet (le bundler de Tauri inscrit son type dans le binaire : NSIS, AppImage, `.deb`,
[UPD-11]) propose **Installer et redémarrer** : le plugin updater lit `latest.json` sur la dernière release,
télécharge le paquet, vérifie sa signature avec la clé publique de `tauri.conf.json`, puis [APP-48] prépare la
fermeture (playlist, Icecast lancé par BLAST) et installe. Refus tant que la diffusion tourne, que le micro est
ouvert ou qu'une platine joue ([CTL-195]). Une copie compilée depuis les sources garde la mise à jour par `git pull`.
Le workflow *Publication* construit et signe les paquets à chaque tag `vX.Y.Z` (clé dans les secrets du dépôt).

**Bureaux et panneaux** : le bas de l'écran (`#dock`) est rangé par `layout.js`. Chaque bureau (A, B, C) est une
liste de colonnes ; une colonne, une pile de groupes ; un groupe, un ou plusieurs panneaux en onglets ([UI-161]).
Les panneaux (`.panel[data-panel]`) existent une seule fois dans le DOM : le rendu les déplace de la réserve
(`#panel-park`) vers leur groupe, avec leur barre d'outils dans l'en-tête du groupe. Le déplacement se fait aux
évènements de pointeur ([UI-165]) : sous Windows, Tauri intercepte le glisser-déposer HTML pour recevoir les fichiers.
La disposition est enregistrée dans `config.toml` (`layout`, JSON borné à 32 Ko et vérifié, [CFG-19]) ; une
disposition illisible fait revenir aux préréglages. Les modules sont prévenus par `blast:panel` (panneau affiché
ou masqué) et `blast:layout` (tailles changées) pour rafraîchir leurs listes virtuelles.

**Raccourcis clavier** : une liste `shortcuts` dans `config.toml` ([CFG-20]) : action, combinaison en touches
physiques (`Control+Alt+F13`, identique en AZERTY et QWERTY), libellé et option globale. Absente, ce sont les
raccourcis d'origine ([CFG-21]). Les raccourcis non globaux sont lus par `shortcuts.js` quand BLAST a le focus ;
les globaux sont enregistrés auprès du système par `hotkeys.rs` ([HOT-06]) et reviennent par `blast://hotkey`.
Les actions sont une liste fermée vérifiée côté Rust ([CFG-23]). En session Wayland, les raccourcis globaux
dépendent du compositeur et peuvent ne pas répondre hors de BLAST ; l'interface le signale.

**Nomenclature** : voir [NOMENCLATURE.md](NOMENCLATURE.md). Les définitions sont dans `nomenclature.toml`,
le document est généré et vérifié par `scripts/nomenclature.py`.

**Commandes de l'interface** (`UiCommand`, JSON `{"type": …}`) : `refresh`, `add_paths`, `transfer`, `queue_clear`,
`load_paths`, `remove`, `move`, `clear`, `save_playlist`, `shuffle`, `dedupe`, `load_entry`, `play`, `pause`, `stop`,
`eject`, `seek`, `crossfader`, `crossfade`, `auto_mix`, `deck_gain`, `deck_pitch`, `deck_cue`, `fade_seconds`,
`cast_start`, `cast_stop`, `next`, `mic_open`, `pad_play`, `pad_stop_all`, `jingle_play`, `jingle_stop_all`,
`jingle_rescan`, `chat_connect`, `chat_disconnect`, `chat_say`, `request_accept`, `request_reject`, `library_rescan`,
`obs`, `history_clear` ([CTL-26]).

**Auto-mix côté application** : dès qu'une platine est libre (vide ou terminée) et que l'autre est occupée,
le contrôleur y charge le titre suivant (file À suivre, sinon playlist). Si les deux sont libres, il charge et lance la platine du côté du crossfader.

**Thèmes utilisateur** : fichiers `.toml` au même format que `themes/`, dans le dossier de configuration
(`~/.config/fr.black-lab.blast/themes` sous Linux). Le bouton **Thèmes…** crée ce dossier et l'affiche.

## Diffusion (M2)

```
 thread audio ──(tampon circulaire rtrb, 2 s)──▶ contrôleur ──Arc<[f32]>──▶ Caster
                                                                          ├─ sortie 1 : encodeur LAME, Opus ou Vorbis → TCP (Icecast PUT)
                                                                          └─ sortie 2 : encodeur LAME → TCP (Shoutcast)
```

| Fichier | Rôle |
|---|---|
| `blast-cast/src/encoder.rs` | Encodage MP3 (LAME), stéréo ou mono, 32 à 320 kb/s ; choix de l'encodeur d'une sortie |
| `blast-cast/src/ogg_enc.rs` | Opus (libopus, 48 kHz, trames de 20 ms) et Ogg Vorbis (libvorbis aoTuV, débit moyen) dans un conteneur Ogg |
| `blast-cast/src/protocol.rs` | Connexion source Icecast (`PUT` + `Expect: 100-continue`), Shoutcast v1 (mot de passe sur port+1), Shoutcast v2 (`motdepasse:#SID`), mise à jour du titre (`/admin/metadata`, `/admin.cgi`), test de connexion |
| `blast-cast/src/caster.rs` | Un thread par sortie : connexion, encodage, envoi, reconnexion toutes les 5 s, arrêt définitif sur mot de passe refusé |
| `blast-aura/src/lib.rs` | Test de connexion obs-websocket v5 (Hello, authentification SHA-256, GetVersion) |
| `app/src-tauri/src/config.rs` | Réglages en TOML (sans aucun mot de passe) |
| `app/src-tauri/src/secrets.rs` | Mots de passe dans le trousseau système (`keyring`), repli en mémoire si indisponible |

**Titres en Opus et Vorbis** : Icecast ne met pas à jour le titre d'un flux Ogg par la requête de métadonnées
(réservée au MP3). Le titre voyage donc dans le flux : à chaque changement, l'encodeur ferme le flux Ogg en cours
et en ouvre un nouveau (nouveau numéro de série, nouvelles étiquettes ARTIST et TITLE) : ce sont des flux chaînés,
que lisent VLC, les navigateurs et la plupart des lecteurs. Icecast 2.4 affiche le titre d'un flux Vorbis dans ses
pages d'état, mais pas encore celui d'un flux Opus (les auditeurs le reçoivent quand même). Opus n'encode qu'à 48 kHz :
le son antenne est rééchantillonné par FFT si la carte tourne à 44,1 kHz.

libopus est compilé par CMake depuis les sources fournies avec `audiopus_sys`. Leur `CMakeLists.txt` demande une
version de CMake trop ancienne pour CMake 4 : `.cargo/config.toml` fixe `CMAKE_POLICY_VERSION_MINIMUM=3.5` pour que
la compilation passe avec toutes les versions.

Le thread audio ne fait qu'écrire dans le tampon circulaire, sans verrou ni allocation. Si une sortie
est lente, ses blocs en attente sont abandonnés (128 blocs, environ 1,5 s) : elle ne peut jamais bloquer
le son local ni les autres sorties. Les valeurs envoyées dans les en-têtes sont nettoyées des retours à la ligne.

Testé contre Icecast 2.4.4 (sortie normale et port de compatibilité Shoutcast) : flux MP3 écoutable,
titre mis à jour au changement de morceau, reconnexion après redémarrage du serveur.
Shoutcast v2 (DNAS 2) n'a été testé que contre un serveur simulé.

## Serveur Icecast (module de gestion)

Gérer son propre serveur Icecast depuis BLAST, sans éditer `icecast.xml` à la main.

```
 onglet Serveur Icecast (ui/js/icecast.js) ── invoke("ice_*") ──▶ icecast.rs (IceManager, profils, trousseau)
                                                             │
                                  blast-ice ◀────────────────┘
                                  ├─ config.rs  : icecast.xml ⇄ IceConfig, validation, sauvegardes
                                  ├─ client.rs  : /admin/stats, listclients, killclient, killsource, moveclients, metadata
                                  ├─ stats.rs   : lecture des réponses XML
                                  └─ process.rs : détection, lancement, arrêt, PID, fin des journaux
```

| Fichier | Rôle |
|---|---|
| `blast-ice/src/config.rs` | Le fichier est lu comme un arbre XML complet (`xmltree`). Seules les balises gérées sont réécrites : commentaires, relais, authentification des mountpoints, en-têtes HTTP et sécurité restent intacts. Une valeur vide retire la balise. Avant chaque écriture : validation, copie `icecast.xml.bak-<horodatage>` (10 gardées), fichier temporaire puis renommage |
| `blast-ice/src/client.rs` | Interface admin d'Icecast en HTTP(S) avec authentification Basic, délai de 5 s, certificats du système |
| `blast-ice/src/process.rs` | Lancement `icecast -c icecast.xml` depuis le dossier d'installation (les chemins relatifs `./web`, `./log` en partent), sans fenêtre de console sous Windows ; le PID est noté pour reprendre le contrôle après un redémarrage de BLAST |
| `app/src-tauri/src/icecast.rs` | Profils de serveurs (`[[icecast.servers]]` dans `config.toml`), mot de passe admin dans le trousseau (`icecast:<id>`), commandes Tauri |

**Local ou distant** : un serveur local est piloté entièrement (démarrage, configuration, journaux). Un serveur distant
(VPS) est surveillé et administré par son interface admin ; sa configuration et son démarrage passeront par SSH.

**Windows et Program Files** : l'installateur d'Icecast place `icecast.xml` dans un dossier protégé. BLAST le détecte
(fichier en lecture seule) et propose de **copier la configuration dans BLAST** : la copie va dans le dossier de réglages
(`%APPDATA%\fr.black-lab.blast\icecast\<id>\icecast.xml`), avec des chemins absolus vers `web` et `admin` de
l'installation et des journaux dans le dossier de données de BLAST. L'original n'est jamais modifié.

**Mots de passe** : Icecast lit les siens en clair dans `icecast.xml` ; un hash ne lui servirait à rien, et BLAST doit
envoyer le vrai mot de passe admin à chaque requête. Le mot de passe admin est donc rangé chiffré dans le trousseau du
système, jamais dans `config.toml`. Pour un serveur local sans mot de passe enregistré, il est relu dans `icecast.xml`.
Une connexion admin en HTTP vers un hôte distant est signalée : le mot de passe y circule en clair.

**Tableau de bord** : `ice_status` toutes les 2 s tant que l'onglet est affiché, rien quand les Réglages sont fermés. Le débit sortant est calculé sur 30 s à partir des octets envoyés. Les mountpoints déclarés sans
source apparaissent « en attente », avec leur secours.

Testé contre Icecast 2.4.4 : lecture et réécriture de la configuration, lancement et arrêt, statistiques admin,
liste et déconnexion d'auditeurs, changement de titre, déplacement d'auditeurs (refus lisible si la destination n'existe pas).

**Serveur distant (M2d)** : `ssh.rs` lance le client OpenSSH du système (`ssh`, pas de bibliothèque SSH embarquée)
en mode non interactif (`BatchMode=yes`), avec `StrictHostKeyChecking=accept-new` : l'empreinte est retenue dans le
`known_hosts` de l'utilisateur à la première connexion, puis exigée. Seule l'authentification par clé est possible
(clé choisie, ou agent SSH et clés habituelles). Chaque valeur passée au shell distant est entourée de guillemets
simples ; adresse, utilisateur et service sont limités à des caractères sûrs et ne peuvent pas commencer par un tiret.
Les commandes distantes sont fixes : `cat` et `tee` du fichier de configuration (avec copie horodatée avant écriture,
10 gardées), `systemctl start|stop|restart`, `tail` des journaux et `journalctl` du service, chacune avec
`sudo -n` si demandé. La lecture de la configuration passe par le même `IceDocument` que pour un serveur local : le
XML est relu après modification avant d'être envoyé. Délai de 25 s par commande ; le journal distant n'est relu que
toutes les 10 s.

## Antenne FM (M12)

**Alarme de silence** (`controller/antenna.rs`) : à chaque mesure du mélange antenne (`Tick` du mixeur), le niveau
crête est comparé au seuil ; passé le délai, l'alarme part une seule fois par silence (`SilenceWatch`), puis
« son revenu » quand le niveau remonte. Actions : alerte, titre suivant (`fade_or_fetch` vers la platine hors antenne),
ou secours : le fichier ou la playlist M3U est lu dans un fil, placé en tête de « À suivre », puis enchaîné. Par
défaut la surveillance ne tourne que pendant la diffusion.

**RDS** (`blast-cast/src/rds.rs`) : un fil par codeur garde la liaison (TCP ou port série avec `serialport`), la
rouvre après une coupure (2 s puis jusqu'à 30 s) et renvoie PS et RadioText à chaque changement et toutes les 60 s.
Texte simple : lignes `PS=` / `RT=` en ASCII. UECP (EBU SPB 490) : messages 0x02 (PS) et 0x0A (RadioText, bit A/B
basculé à chaque nouveau texte), trames avec CRC-CCITT et bourrage des octets FD/FE/FF, lettres accentuées dans la
table RDS. Les caractères de contrôle sont retirés : un titre ne peut pas injecter de commande au codeur.

**Sortie émetteur** : le mixeur pousse une copie du son antenne (après le limiteur, celui qui part aussi vers les
encodeurs) dans une file sans verrou vers une troisième sortie cpal, ouverte comme la sortie casque
(`open_secondary`) : rééchantillonnage linéaire vers la fréquence de la carte, retard rattrapé au-delà de 150 ms.
La pré-écoute et le retour micro restent sur la sortie locale. Une carte absente n'empêche pas le démarrage ; l'erreur
s'affiche dans l'onglet Antenne FM.

Le même mécanisme sert à **OBS / LENS** (M7b) : le mixeur garde une liste de sorties du son antenne (`attach_air_tap`),
chacune avec sa file et sa carte. OBS ou LENS capture cette sortie (câble virtuel sous Windows) au lieu du bureau :
le live entend exactement l'antenne, micro compris, sans la pré-écoute.

**Entrée virtuelle sous Linux** : choisir « Entrée virtuelle » met une sortie en tube ([ENG-28]) : le moteur
n'ouvre pas de carte et remet l'anneau du son antenne à l'application ([ENG-30]). `virtual_mic.rs` charge alors
deux modules PulseAudio par `pactl` (ils marchent aussi sous PipeWire, via pipewire-pulse) : une sortie fantôme
`blast_antenne` et une entrée `blast_antenne_micro`, nommée « BLAST — antenne », branchée sur son moniteur
([VMC-08]). Un fil envoie l'anneau à `pacat`, qui joue dans la sortie fantôme ; OBS ou LENS voit l'entrée comme
un micro. Les horloges de la carte et de PulseAudio dérivent un peu : au-delà de 250 ms d'attente, l'excédent est
jeté ([VMC-04]). En quittant, BLAST arrête `pacat` et décharge les modules ([VMC-09]) ; après un arrêt brutal, le
démarrage suivant retire les restes ([VMC-06]). Sous Windows, créer un micro demande un pilote signé : on reste sur
un câble virtuel.

## Blind test

Le panneau **Blind test** joue une liste d'extraits sur les platines, l'auto-mix suspendu ([BLT-15]). Chaque
extrait est chargé sur la platine libre, placé à son point de départ (choisi ou au hasard, [BLT-11]) puis
joué pendant la durée réglée, avant un fondu ([BLT-19]). Tant qu'une partie est en cours, `now_playing()` rend
le texte des sorties du blind test ([BLT-10]) au lieu du titre de la platine : Icecast, le titre glissé dans le
flux Opus / Vorbis, la source texte OBS, le titre envoyé à LENS par Aura, l'annonce dans le chat et le RDS
passent tous par là. Ils reçoivent donc le masque (« Qui chante ? ») pendant l'extrait et l'attente, puis
« Artiste - Titre » à la révélation, au bout du délai réglé pour suivre le retard des auditeurs. L'écran de BLAST,
lui, montre le vrai titre sur les platines. Les extraits ne vont pas dans l'historique ([CTL-70]). Entre
l'extrait et la réponse, un jingle d'attente peut tourner en boucle sur un pad de voix ([BLT-01]). À l'arrêt,
l'auto-mix est rétabli et les titres normaux reprennent ([BLT-22]). La liste est gardée dans `blindtest.json`.

Chaque extrait fait deviner l'artiste ou le titre ([EVA-03]), avec son propre texte de masque.

### Envoi à Eva (Discord)

Avec **Réglages → Chat → Eva**, BLAST envoie quatre signaux JSON à l'API d'Eva ([EVA-04]), avec la clé dans
l'en-tête `X-Eva-Cle` (rangée dans le trousseau, [SEC-11]) : `debut` au lancement, `manche` au démarrage du son de
l'extrait ([BLT-27]), `reveler` seulement sur **Révéler maintenant**, `fin` à l'arrêt. Eva attend elle-même le
retard de la webradio avant d'afficher les propositions ; le délai de la réponse de BLAST doit donc être au moins
égal à ce retard. Les envois passent par un seul fil avec une file d'attente ([BLT-28]) : l'ordre est gardé, le son
n'attend jamais le réseau (8 s au plus par envoi), et un échec s'affiche dans la pastille Eva sans être renvoyé.

Les trois mauvaises réponses sont tirées de la bibliothèque ([EVA-16]) : pour un titre, d'autres titres du même
artiste d'abord ; puis même genre, même décennie, puis au hasard. Les doublons sont écartés sans tenir compte de la
casse ni des accents ([EVA-10]), les artistes invités sont coupés ([EVA-11]) et les titres nettoyés des mentions
« Remastered », « Official Video »… ([EVA-13]). Les extraits sans artiste, sans titre ou sans trois mauvaises
réponses sont signalés dans la liste et retirés au lancement ([BLT-26]).

## Canal audio Aura vers LENS

Avec **Réglages → Aura → Son vers LENS**, le moteur ouvre une troisième sortie en tube (`Aura (LENS)`), lue par un
petit serveur TCP de `blast-cast` ([AUA-12]). LENS s'y connecte comme client ; BLAST n'accepte qu'un client à la
fois, le plus récent remplaçant l'ancien. Sans client, le son est jeté.

Protocole (version 1, entiers en petit-boutiste) :

| Étape | Sens | Contenu |
|---|---|---|
| Accueil | BLAST → LENS | `BLAU`, version, format (1 = f32, 2 = s16), canaux (2), authentification (0/1), fréquence (u32), défi (16 octets) |
| Réponse | LENS → BLAST | `BLAC`, version, SHA-256(défi ‖ mot de passe Aura) sur 32 octets (n'importe quoi si pas d'authentification) |
| Accord | BLAST → LENS | 1 octet : 0 accepté, 1 refusé |
| Trames | BLAST → LENS | type (1 = audio, 2 = titre), longueur (u32), contenu |

Sur ce PC, BLAST n'écoute que sur 127.0.0.1 et envoie des flottants 32 bits, sans perte et sans mot de passe. En
réseau local, il écoute sur toutes les interfaces, exige le mot de passe Aura (celui que LENS demande déjà pour
son serveur obs-websocket) et envoie de l'entier 16 bits, soit environ 1,5 Mb/s en stéréo à 48 kHz : rien de
trop pour un réseau local, Wi-Fi compris. La fréquence est celle du moteur de BLAST ; LENS rééchantillonne. Le
titre en cours part à la connexion puis à chaque changement ([CTL-94]). Si LENS lit trop lentement, le retard est
ramené à 40 ms dès qu'il dépasse 200 ms ([AUA-05]).

`AuraAudioClient` ([AUA-16]) est l'implémentation de référence du côté qui reçoit ; les tests l'utilisent.

## Contrôleurs MIDI (M12)

`midi.rs` ouvre l'entrée et la sortie choisies avec `midir` (ALSA sous Linux, WinMM sous Windows) et relaie à
l'interface les notes et contrôleurs (CC) reçus (`blast://midi`). Les liaisons sont dans `config.toml` et
interprétées dans l'interface (`midi.js`) : un bouton déclenche la même fonction que le raccourci clavier
correspondant, un CC déplace le curseur lié comme la souris (l'enregistrement attend 0,4 s de calme). Les voyants
reprennent la note du bouton lié (lecture, micro ouvert, auto-mix) et ne reçoivent que les changements.

## Voice FX et Sound FX (M5)

```
 micro (flux d'entrée cpal) ─▶ mono + rééchantillonnage linéaire ─▶ tampon rtrb ─▶ mixeur
 mixeur : (platines × crossfader × volume musique × ducking) + micro (coupe-bas, EQ, gain, rampe 20 ms) + pads
```

| Fichier | Rôle |
|---|---|
| `blast-core/src/dsp.rs` | Filtres biquad (coupe-bas, plateaux grave et aigu, cloche médium) |
| `blast-core/src/mixer.rs` | Jusqu'à 16 sons de pads simultanés, chaîne micro, ducking (descente 150 ms, remontée 600 ms) |
| `blast-core/src/engine.rs` | Flux d'entrée micro, retour des pistes terminées hors du thread audio |

Le mixeur produit deux mélanges : le mélange **antenne** (platines, pads et micro), envoyé aux encodeurs,
et le mélange **local** pour les enceintes et le casque, identique mais sans le micro, sauf si le retour est activé.

Le retard du micro est borné : si le tampon dépasse 80 ms (horloges d'entrée et de sortie différentes),
l'excédent est abandonné. Le micro s'ouvre et se ferme avec une rampe de 20 ms pour éviter les clics.
Les sons des pads sont décodés en arrière-plan et gardés en mémoire.

## Aura — pilotage d'OBS (M7)

`blast-aura/src/client.rs` ouvre une connexion obs-websocket v5 persistante dans son propre thread :
identification (avec mot de passe si OBS en demande), abonnement aux événements, puis boucle
commandes ↔ messages avec un délai de lecture de 50 ms. En cas de coupure, nouvelle tentative après
2 s, puis 4, 8… jusqu'à 30 s ; un mot de passe refusé arrête les tentatives.

| Requête OBS | Usage |
|---|---|
| `GetSceneList`, `SetCurrentProgramScene` | Grille de scènes (ordre de l'interface d'OBS) |
| `GetStreamStatus`, `ToggleStream` | Bouton STREAM, minuteur ▶ (reprend la durée réelle si le stream tournait déjà) |
| `GetRecordStatus`, `ToggleRecord`, `ToggleRecordPause` | Boutons REC et PAUSE REC, minuteur ⏺ |
| `SaveReplayBuffer`, `SaveSourceScreenshot` | REPLAY et SNAP (PNG de la scène en cours) |
| `GetInputList`, `GetInputMute`, `GetInputVolume`, `ToggleInputMute`, `SetInputVolume` | Sources audio de capture uniquement |
| `SetInputSettings` (`text`) | Titre en cours dans une source texte OBS |

Les événements `CurrentProgramSceneChanged`, `StreamStateChanged`, `RecordStateChanged`,
`InputMuteStateChanged`, `InputVolumeChanged` tiennent l'interface à jour quand on agit directement dans OBS.

## Grilles horaires (pilier 2)

La logique pure est dans `blast-library/src/rotation.rs` (testée sans interface ni audio) :
catégories à règles ([LIB-46]), grilles ([LIB-49]), planning 7 × 24 ([LIB-52]), poids ([LIB-53]) et tirage
pondéré ([LIB-54]). Le contrôleur (`controller/rotation.rs`) scanne les dossiers de la bibliothèque en
arrière-plan (seuls les fichiers dont la date de modification a changé sont relus, [CTL-140]), garde les
titres en mémoire, et, quand l'auto-mix est actif et qu'une grille couvre l'heure en cours, complète la
playlist jusqu'à 3 titres d'avance ([CTL-145]). Chaque titre tiré porte l'étiquette de sa catégorie.

Le tirage ([CTL-146]) exclut les titres déjà prévus ou sur une platine, applique les mêmes règles de
séparation que la playlist ([CTL-150]) et évite de prévoir deux fois de suite le même artiste. Si une
catégorie n'a plus aucun titre conforme, les règles sont assouplies pour elle (avertissement unique) ;
si elle est vide, la case est passée (avertissement unique).

**Critères détaillés (M10)** : une catégorie peut aussi exclure des genres et des artistes, borner la durée et
imposer un temps de repos ([LIB-64]) : un titre joué il y a moins de X heures n'est pas tiré, même si les règles
de séparation sont assouplies. Le compteur de l'éditeur donne les titres correspondants et ceux disponibles
maintenant.

**Heure pile (M10)** : une grille ou une émission peut démarrer à l'heure pile ([LIB-65]). Au changement
d'heure ([VTR-21]), le contrôleur retire de la file les titres tirés par la grille précédente, éjecte la platine
en attente si elle venait de la grille, et remplit avec la nouvelle ([VTR-22]). Le titre en cours finit
normalement s'il se termine dans les 30 s ; sinon BLAST enchaîne en fondu. Le jingle de l'heure part avec le
premier titre de la nouvelle heure, sur un pad de voix qui baisse la musique ([MIX-32]). Dans les 20 minutes
qui précèdent, le tirage préfère les titres qui tiennent dans le temps restant ([VTR-25]).

## Voice tracking (M10)

L'enregistrement passe par le mixeur : pendant qu'on enregistre, il copie le micro traité (filtre, effets, égaliseur,
gain), qu'il soit ouvert à l'antenne ou non, dans un anneau dédié ([MIX-34]). Un fil vide cet anneau dans un WAV
mono 16 bits ([VTR-11]) rangé dans un dossier `VOIX` ; c'est ce dossier qui fait reconnaître une voix
([VTR-05]), y compris après un redémarrage. La voix est placée en tête de la file À suivre.

Une voix en tête de file n'est jamais chargée sur une platine : l'auto-mix charge le titre suivant comme
d'habitude, mais le mixeur ne fait plus de transition automatique ([MIX-04] `HoldAutomix`) tant que la voix attend
ou joue. À chaque tick ([VTR-18]), le contrôleur décode la voix, la lance quand la fin audible du titre en cours
est à moins de N secondes (3 par défaut), sur un pad de voix qui baisse la musique, puis lance le titre suivant
M secondes (2 par défaut) avant la fin de la voix, en fondu si le titre précédent joue encore ([VTR-19]).

## Verre dépoli

Purement dans l'interface, donc identique sous Linux et Windows : l'image choisie est copiée dans le dossier
de réglages (`background-<horodatage>.<ext>`) et servie par le protocole de fichiers de Tauri, dont la
portée est limitée à ces fichiers (`assetProtocol.scope` dans `tauri.conf.json`). En mode verre, les couleurs
de fond du thème deviennent translucides ([UI-87]) et la barre du haut, les platines, le mix, les groupes de
panneaux et les menus floutent ce qui est derrière eux avec `backdrop-filter` ([STY-17]). Les panneaux eux-mêmes
restent transparents dans leur groupe, pour ne pas empiler deux flous. La fenêtre reste opaque : voir le bureau à travers demanderait une fenêtre
transparente et le flou du compositeur (Mica / Acrylic sous Windows, KWin sous KDE), non retenu pour l'instant.

## Bibliothèque et historique (M4)

`blast-library` sépare trois couches :

| Couche | Rôle |
|---|---|
| `HistoryStore` ([LIB-25]) | Interface de stockage. `SqliteStore` ([LIB-08]) l'implémente (`blast.db`, mode WAL) ; un pilote MariaDB / MySQL pourra s'y brancher pour une base externe partagée entre plusieurs postes |
| `HistoryCache` ([LIB-30]) | Tampons en mémoire : un flux global et un tampon par catégorie (morceaux, jingles, pubs), 200 passages chacun par défaut (réglable) |
| `History` ([LIB-36]) | Point d'entrée unique : chaque passage validé à l'antenne est écrit en base et dans les tampons en même temps ; au démarrage, les tampons sont pré-remplis depuis la base |

| Table | Contenu |
|---|---|
| `tracks` | Chemin, titre, artiste, album, genre, année, durée, type, nombre de passages, dernier passage |
| `historique_diffusion` | Chaque passage : type (`morceau`, `jingle`, `pub`), titre, artiste, heure de début, durée réellement diffusée, diffusion en direct ou non, auditeurs ; index par date, par type et date, par artiste et par fichier |

La base garde tout l'historique (purge réglable, désactivable). Les tampons servent l'onglet Historique
et ses filtres sans aucune requête. Les règles de séparation ([LIB-39]) s'appliquent aux morceaux
seulement : elles sont vérifiées en mémoire tant que le tampon des morceaux couvre la fenêtre des règles,
et ne passent par la base que pour des règles plus longues que ce qu'il contient (plusieurs jours).
L'export CSV lit la base, filtré par catégorie et par période.

**Types** : un fichier est jingle ou pub si l'un de ses dossiers porte un mot-clé réglable
(« JINGLE », « PUB », « PUBLICITE » par défaut ; singulier ou pluriel, accents ignorés) ([PL-09]).
Jingles et pubs ne changent pas le titre envoyé aux serveurs ni à OBS.

**Box à jingles** : les fichiers du dossier choisi sont décodés à l'avance et joués à la demande
par-dessus la musique, sur des voix « cart » du mixeur (numéros à partir de 1000, volume propre,
arrêt séparé des pads) ([MIX-16], [CTL-131]). Chaque lancement est un passage de type jingle.
Les sons de la Sound FX (pads) restent hors historique.

## Base partagée MariaDB / MySQL (M4d)

Toute la base passe par le trait `HistoryStore` ([LIB-25]) : `SqliteStore` pour le fichier local, `MysqlStore`
([LIB-74]) pour MariaDB. En mode MariaDB, le contrôleur ouvre un `FailoverStore` ([LIB-86]) qui enveloppe les
deux : il lit et écrit dans MariaDB, et dès qu'une connexion se rompt (erreur réseau, TLS ou protocole, pas une
simple erreur de requête) il passe sur le SQLite du poste ([LIB-88], [LIB-89]). Chaque minute, il retente la
connexion ; au retour, il recopie les diffusions faites en local depuis le début de la panne ([LIB-90]). Les
diffusions écrites en local reçoivent un identifiant décalé ([LIB-83]) pour que leur durée soit enregistrée au bon
endroit. Les titres scannés sont aussi écrits dans le SQLite du poste, qui garde les dates de modification
utilisées pour ne relire que les fichiers changés.

Une base partagée ne peut pas se fier au cache des derniers passages ([LIB-30]) : les autres postes y écrivent
aussi. Les règles de séparation interrogent donc toujours la base ([LIB-39]), et l'historique affiché est rechargé
toutes les 30 s ([DBS-04]).

Dans MariaDB, un chemin (TEXT) ne peut pas être indexé en entier : titres et diffusions sont identifiés par une
empreinte FNV-1a 64 bits du chemin ([LIB-66]), unique pour les titres et unique avec l'heure de départ pour les
diffusions. Deux postes qui enregistrent la même diffusion à la même seconde retombent donc sur une seule ligne
([LIB-80]), et la copie depuis un poste ignore ce qui existe déjà ([LIB-82]). Les tables sont en utf8mb4 avec une
collation insensible à la casse, comme les comparaisons `COLLATE NOCASE` de SQLite. Le script de création
([LIB-72]) ne crée que la base et l'utilisateur ; BLAST crée ses tables ([LIB-71]).

**Type par titre** : la colonne `kind_override` des titres garde un type forcé à la main ([LIB-67], [LIB-81]). Le
contrôleur charge ces corrections dans les réglages de catégories ([DBS-07]) ; `classify` les regarde avant le nom
des dossiers, si bien que playlist, file, rotation et historique suivent. Corriger un titre met aussi le bon type
sur ses diffusions passées.

## Traitement audio (M6)

Tout est écrit dans `blast-core/src/dsp.rs`, sans dépendance externe et sans allocation dans le thread audio.

```
 voix : coupe-bas → porte de bruit → filtres passe-haut/passe-bas → grave / présence / aigu
        → saturation (tanh, ou asymétrique façon lampe) → compresseur → de-esser → souffle et craquements
        → réverbération (Freeverb mono : pré-délai, 8 peignes amortis, 4 passe-tout)
        → égaliseur de l'utilisateur → gain
 antenne : (platines + pads + micro) → AGC (vise un niveau RMS, ±9 à 12 dB, gelée sous -50 dB)
           → compresseur (genou doux) ou trois bandes → limiteur à anticipation de 3 ms (plafond -0,5 à -1 dBFS)
```

**Trois bandes** : le signal est coupé à 200 Hz et 3 kHz par des filtres Linkwitz-Riley 24 dB/octave
(deux Butterworth en série). Les graves passent aussi par un passe-tout à 3 kHz, pour que la somme des trois bandes
reste plate et en phase. Chaque bande a son compresseur, piloté par l'antenne et appliqué au local.

**Égalisation EBU R128** : à la fin du décodage d'un titre pour une platine (fil de décodage, jamais dans le
thread audio), `integrated_lufs` mesure son volume perçu (pondération K, blocs de 400 ms, portes -70 LUFS et
-10 LU) et `normalize_track` corrige les échantillons vers le niveau visé, ±12 dB au plus, sans pousser
la crête au-dessus de 0 dBFS. Les pads et jingles ne sont pas corrigés.

**Voix** : la porte et le compresseur d'un effet peuvent être remplacés par un seuil et une dose réglés à la main
(`voice_dynamics`) ; un preset perso garde son effet de base, son égaliseur et sa dynamique.

Le gain de la chaîne antenne est calculé sur le mélange antenne et appliqué aussi au mélange local
(enceintes, casque) : les deux restent alignés, et l'animateur entend le même son que les auditeurs, micro en moins.

| Préréglage antenne | AGC | Compresseur | Plafond |
|---|---|---|---|
| Aucun traitement | — | — | -0,3 dBFS |
| Doux | — | 2:1 à -16 dB | -1 dBFS |
| Radio FM | cible -17 dB | 3,5:1 à -20 dB | -0,8 dBFS |
| Puissant | cible -14 dB | 5:1 à -22 dB | -0,5 dBFS |
| Radio FM multibande | cible -17 dB | 3 bandes, 3:1 à 3,5:1 | -0,8 dBFS |
| Puissant multibande | cible -14 dB | 3 bandes, 4:1 à 5:1 | -0,5 dBFS |

## Dépendances envisagées

| Besoin | Crate / bibliothèque | Licence |
|---|---|---|
| Sortie audio multi-OS | `cpal` | Apache-2.0 |
| Décodage MP3/AAC/FLAC/Vorbis/WAV | `symphonia` | MPL-2.0 |
| Encodage Opus / Vorbis / FLAC | libopus / libvorbis / libFLAC | BSD |
| Rééchantillonnage | `rubato` | MIT |
| Interface | Tauri 2, tauri-plugin-dialog | MIT / Apache-2.0 |
| Mise à jour intégrée | tauri-plugin-updater (signature minisign) | MIT / Apache-2.0 |
| Raccourcis globaux | tauri-plugin-global-shortcut | MIT / Apache-2.0 |
| Thèmes | `toml`, `serde_json` | MIT / Apache-2.0 |
| Base de données | `rusqlite` (SQLite intégré) | MIT, SQLite domaine public |
| Dates de l'export | `chrono` | MIT / Apache-2.0 |
| WebSocket (OBS, chat) | `tokio-tungstenite` | MIT |
| Files temps réel | `crossbeam-channel`, `rtrb` | MIT / Apache-2.0 |
| Encodage MP3 | `mp3lame-encoder` (LAME compilé avec le projet) | LGPL (LAME), MIT |
| Encodage Opus | `opus` (libopus compilé avec le projet) | MIT / Apache-2.0, BSD-3 (libopus) |
| Encodage Vorbis | `vorbis_rs` (libvorbis aoTuV compilé avec le projet) | BSD-3 |
| Conteneur Ogg, rééchantillonnage | `ogg`, `rubato` | BSD-3, MIT |
| Trousseau | `keyring` | MIT / Apache-2.0 |
| icecast.xml | `xmltree`, `xml-rs` | MIT |
| Mots de passe aléatoires | `getrandom` | MIT / Apache-2.0 |
| OBS | `tungstenite`, `sha2`, `base64` | MIT / Apache-2.0 |
| Ligne de commande, WAV | `clap`, `hound` | MIT / Apache-2.0 |
| Codeur RDS sur port série | `serialport` (sans libudev) | MPL-2.0 |
| Contrôleurs MIDI | `midir` | MIT |
| Icecast distant | client OpenSSH du système (aucune crate) | — |

## Règle de licence des dépendances

Le code étant sous PolyForm Noncommercial, **aucune dépendance GPL ne doit être liée au binaire**
(la GPL interdit d'ajouter une restriction non commerciale). LGPL en liaison dynamique, MIT, Apache, BSD et MPL sont acceptées.
FFmpeg n'est envisageable qu'en compilation LGPL, sans `--enable-gpl`.
LAME est compilé dans le binaire : c'est compatible avec la LGPL tant que le code source complet de BLAST
reste disponible, ce qui permet à chacun de recompiler avec une autre version de LAME.
L'encodage AAC (fdk-aac) a une licence de redistribution particulière : à traiter au jalon M9.
La vérification des mises à jour utilise ureq, rustls, ring et rustls-platform-verifier (MIT, Apache 2.0, ISC) ;
l'ouverture des liens et dossiers utilise open (MIT).
Le pilote MariaDB / MySQL est la crate mysql (MIT / Apache 2.0) en version 100 % Rust, chiffrement par rustls et
ring ; les certificats racines viennent de webpki-roots (CDLA-Permissive-2.0).

## Thèmes

Les thèmes sont des fichiers TOML dans `themes/`. L'interface n'utilise jamais de couleur en dur,
uniquement les tokens définis dans le thème, exposés en variables CSS (`--bg`, `--accent`, `--deck-a`…).
Les couleurs de mesure (`meter_*`) et d'alerte de saturation (`clip`) sont séparées de l'accent
pour rester lisibles quel que soit le thème.
