# Aura : protocole entre BLAST et OBS ou LENS

BLAST pilote OBS Studio par **obs-websocket 5** (`rpcVersion` 1). Black-Lab LENS se branche de la même façon :
il lui suffit d'exposer un serveur WebSocket qui parle le sous-ensemble décrit ici. Côté BLAST, on choisit le logiciel
dans **Réglages → Aura** ; seuls le port proposé (4455 pour OBS, 4456 pour LENS) et les libellés changent.

Toutes les trames sont du JSON texte `{"op": N, "d": {...}}`.

## Connexion

| Étape | Sens | Contenu attendu |
|---|---|---|
| Hello (`op` 0) | LENS → BLAST | `obsWebSocketVersion` (ex. `"5.5.0"`), `rpcVersion: 1`, et `authentication: {challenge, salt}` seulement si un mot de passe est exigé |
| Identify (`op` 1) | BLAST → LENS | `rpcVersion: 1`, `eventSubscriptions: 2047` (tous les événements courants), `authentication` si demandé |
| Identified (`op` 2) | LENS → BLAST | `negotiatedRpcVersion: 1` |

Authentification identique à obs-websocket :
`secret = base64(sha256(motdepasse + salt))`, puis `authentication = base64(sha256(secret + challenge))`.
Si elle échoue, fermer la connexion avec le code **4009** ; BLAST n'insiste pas.

## Requêtes (`op` 6 → réponse `op` 7)

La réponse reprend `requestType` et `requestId`, avec `requestStatus: {result, code, comment?}` (100 = succès)
et `responseData`. Un refus est affiché tel quel avec son `comment`.

| `requestType` | `requestData` envoyé | `responseData` lu par BLAST |
|---|---|---|
| `GetVersion` | — | `obsVersion` **ou** `application` + `applicationVersion`, `platformDescription` |
| `GetSceneList` | — | `scenes: [{sceneName}]` (ordre OBS : la dernière scène en premier), `currentProgramSceneName` |
| `SetCurrentProgramScene` | `sceneName` | — |
| `GetStreamStatus` | — | `outputActive`, `outputDuration` (ms) |
| `GetRecordStatus` | — | `outputActive`, `outputPaused`, `outputDuration` (ms) |
| `ToggleStream`, `ToggleRecord`, `ToggleRecordPause` | — | — |
| `SaveReplayBuffer` | — | — |
| `SaveSourceScreenshot` | `sourceName`, `imageFormat: "png"`, `imageFilePath` | — |
| `GetInputList` | — | `inputs: [{inputName, inputKind, unversionedInputKind?}]` |
| `GetInputMute` / `ToggleInputMute` | `inputName` | `inputMuted` |
| `GetInputVolume` / `SetInputVolume` | `inputName` (+ `inputVolumeMul` de 0 à 1) | `inputVolumeMul` |
| `SetInputSettings` | `inputName`, `inputSettings: {text}` | — (source texte « Now Playing ») |

**Pour LENS** : répondre à `GetVersion` avec `"application": "Black-Lab LENS"` et `"applicationVersion": "x.y.z"`.
BLAST affiche alors « Connecté — LENS x.y.z », quel que soit le choix fait dans ses réglages.
Seules les entrées audio apparaissent dans les tranches de BLAST : en plus des types OBS (PulseAudio, PipeWire,
WASAPI, CoreAudio…), il reconnaît `lens_audio_input` et `lens_audio_output`.

## Événements (`op` 5)

| `eventType` | `eventData` lu |
|---|---|
| `CurrentProgramSceneChanged` | `sceneName` |
| `SceneListChanged`, `SceneCreated`, `SceneRemoved`, `SceneNameChanged` | — (BLAST redemande la liste) |
| `StreamStateChanged` | `outputActive` |
| `RecordStateChanged` | `outputActive`, `outputState` (`OBS_WEBSOCKET_OUTPUT_STARTED`, `…_PAUSED`…) |
| `InputMuteStateChanged` | `inputName`, `inputMuted` |
| `InputVolumeChanged` | `inputName`, `inputVolumeMul` |
| `InputCreated`, `InputRemoved`, `InputNameChanged` | — (BLAST redemande la liste) |
| `ReplayBufferSaved` | `savedReplayPath` |

Les autres événements sont ignorés : LENS peut en envoyer d'autres sans gêner BLAST.

## Comportement de BLAST

- Reconnexion automatique après une coupure : 2 s, puis le double à chaque échec, jusqu'à 30 s.
- Les requêtes partent sans attendre leur réponse ; les `requestId` sont de la forme `préfixe#n`.
- Tout texte reçu (noms de scènes, de sources) est affiché comme du texte brut, jamais interprété.
