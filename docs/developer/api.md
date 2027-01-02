# Backend API

The backend exposes an HTTP/JSON API from the Rust `api` crate. It is the boundary between clients and the application: it authenticates accounts, enforces campaign permissions, validates requests, and reads or writes PostgreSQL data. The default local address is `http://127.0.0.1:8080`; `HOST` and `PORT` can override it.

Authentication uses an HTTP-only session cookie. Registration creates an account but does not log the new account in; call the login route to establish a session. Campaign routes additionally distinguish the game master from players who joined the campaign. Permissions are checked by the API, not delegated to the client.

## Typical first-use flow

The following examples use `curl` and a cookie jar to demonstrate the HTTP contract. Start the API and PostgreSQL first using the [local setup guide](../developer/build.md). These are example credentials only; use disposable local accounts when testing.

`session-cookies.txt` and `player-cookies.txt` are example filenames, not files supplied by the project. When you run the commands from the repository root, `curl -c <file>` creates or overwrites that file with cookies returned by the server; `curl -b <file>` reads it for later requests. This is how these separate `curl` calls reuse the login session. The jar contains a live session credential. The `.gitignore` excludes `*-cookies.txt`; still do not share the file, and remove it when finished. Cookie jars are only a convenience for these command-line examples, not a project requirement or a file the app needs to be installed with.

The route examples below use placeholders such as `{campaign_id}` and `{map_id}`. Replace each placeholder with the UUID returned by the earlier request before running the command; do not include the braces.

## Authentication

| Method | Route | Access | Purpose |
|---|---|---|---|
| `POST` | `/auth/register` | Public | Create an account. |
| `POST` | `/auth/login` | Public | Log in and create a session. |
| `GET` | `/auth/me` | Authenticated | Get the current account. |
| `POST` | `/auth/logout` | Authenticated | End the current session. |
| `POST` | `/auth/logout-all` | Authenticated | End all sessions for the account. |

## Campaigns and invitations

| Method | Route | Access | Purpose |
|---|---|---|---|
| `POST` | `/campaigns` | Authenticated | Create a campaign. |
| `GET` | `/campaigns` | Authenticated | List campaigns owned by the game master. |
| `GET` | `/campaigns/joined` | Authenticated | List campaigns joined as a player. |
| `POST` | `/campaigns/join` | Authenticated | Join a campaign with an invite code. |
| `GET` | `/campaigns/{id}` | Campaign member | Read a campaign. |
| `PATCH` | `/campaigns/{id}` | Game master | Update a campaign. |
| `DELETE` | `/campaigns/{id}` | Game master | Delete a campaign. |
| `GET` | `/campaigns/{id}/members` | Campaign member | List campaign members. |
| `GET` | `/campaigns/{id}/ws` | Campaign member | Open the real-time WebSocket (see [Real-time connection](../project/realtime.md)). |
| `POST` | `/campaigns/{id}/invites` | Game master | Create an invite. |
| `GET` | `/campaigns/{id}/invites` | Game master | List campaign invites. |
| `DELETE` | `/campaigns/{id}/invites/{invite_id}` | Game master | Revoke an invite. |

## Maps and dice

| Method | Route | Access | Purpose |
|---|---|---|---|
| `GET` | `/campaigns/{id}/maps` | Campaign member | List campaign maps. |
| `POST` | `/campaigns/{id}/maps` | Game master | Create a map. |
| `GET` | `/campaigns/{id}/maps/{map_id}` | Campaign member | Read a map. Players get it filtered like the player view; the game master gets it whole. |
| `GET` | `/campaigns/{id}/maps/{map_id}/player-view` | Campaign member | What a player may see of a map: `{ map, fog, pawns }`, with only the revealed cells, walls and doors, and only the visible pawns. Nothing hidden is sent. |
| `PUT` | `/campaigns/{id}/maps/{map_id}/background` | Game master | Upload the map background (raw PNG or JPEG, at most 8 MiB). |
| `GET` | `/campaigns/{id}/maps/{map_id}/background` | Campaign member | Read the background. Players get it with the fogged cells painted black. |
| `DELETE` | `/campaigns/{id}/maps/{map_id}/background` | Game master | Remove the background. |
| `PATCH` | `/campaigns/{id}/maps/{map_id}` | Game master | Update map details, cells, walls, and door states. |
| `DELETE` | `/campaigns/{id}/maps/{map_id}` | Game master | Delete a map. |
| `GET` | `/campaigns/{id}/maps/{map_id}/fog` | Campaign member | Read the revealed cells of a map as `{ map_id, width, height, revealed: [{ y, x1, x2 }] }`. A map is fully hidden until the game master reveals cells. |
| `POST` | `/campaigns/{id}/maps/{map_id}/fog/reveal` | Game master | Reveal `cells`, `rects` (two opposite corners) or `all`. Returns the new fog. |
| `POST` | `/campaigns/{id}/maps/{map_id}/fog/hide` | Game master | Hide `cells`, `rects` or `all` again. Returns the new fog. |
| `POST` | `/campaigns/{id}/maps/{map_id}/fog/reveal-from-sight` | Game master | Reveal what `viewpoints` (`x`, `y`, optional `max_distance`) see, walls and doors included. |
| `POST` | `/campaigns/{id}/maps/{map_id}/measure` | Campaign member | Distance between squares `from` and `to`, with `diagonals` set to `simple` (default) or `alternate` (5-10-5). Returns `{ squares, feet }`. |
| `POST` | `/campaigns/{id}/maps/{map_id}/template` | Campaign member | Squares covered by an area of effect: `shape` (`sphere`, `cone`, `line`, `cube`) with its sizes in feet, `origin`, `target` (not needed for a sphere) and `respect_walls` (default `true`). Returns `{ count, runs }`. |
| `POST` | `/campaigns/{id}/rolls` | Campaign member | Roll dice in a campaign. |
| `GET` | `/campaigns/{id}/rolls` | Campaign member | Read visible campaign rolls. |
| `POST` | `/dice/probability` | Authenticated | Calculate a dice notation's probability distribution. |
| `GET` | `/campaigns/{id}/characters/{character_id}/pdf` | Owner or game master | Export a character sheet as a downloadable A4 PDF (`application/pdf`, `Content-Disposition: attachment`, `Cache-Control: no-store`, `X-Content-Type-Options: nosniff`). |

## Bestiary

The bestiary lists the monsters imported from the SRD. Only the game master can read it, so players never see a creature's exact statistics.

| Method | Route | Access | Purpose |
|---|---|---|---|
| `GET` | `/campaigns/{id}/monsters` | Game master | Search monsters. Returns `{ monsters, total }`, weakest first, where `total` counts every match regardless of the page. |
| `GET` | `/campaigns/{id}/monsters/filters` | Game master | Values the filters can take: `monster_types`, `sizes` (smallest first) and `challenge_ratings`. |
| `GET` | `/campaigns/{id}/monsters/{slug}` | Game master | Full stat block of a monster: its summary plus `hit_dice`, `source_document` and the imported SRD `data` (actions, traits, senses…). |

Search parameters, all optional:

| Parameter | Meaning |
|---|---|
| `q` | Part of the name, case ignored. `%` and `_` match literally. |
| `monster_type` | Exact type, case ignored, such as `Dragon`. |
| `size` | `Tiny`, `Small`, `Medium`, `Large`, `Huge` or `Gargantuan`, case ignored. |
| `cr_min`, `cr_max` | Challenge rating range, both included, from `0` to `30`. Fractions are decimals: `0.125`, `0.25`, `0.5`. |
| `limit`, `offset` | Page size (1 to 100, default 50) and number of matches to skip (default 0). |

```bash
curl -b session-cookies.txt \
  "http://127.0.0.1:8080/campaigns/{campaign_id}/monsters?monster_type=humanoid&cr_max=1&limit=20"
```

An invalid filter returns `422 Unprocessable Entity`; a value that is not a number, such as `cr_min=abc`, returns `400 Bad Request`.

## Encounters

An encounter is a list of bestiary monsters the game master prepares for a fight, rated against the party. Only the game master can read or change encounters.

| Method | Route | Access | Purpose |
|---|---|---|---|
| `POST` | `/campaigns/{id}/encounters/evaluate` | Game master | Rate `monsters` against `party_levels` without saving anything, for a live preview while building. |
| `GET` | `/campaigns/{id}/encounters` | Game master | List the campaign's encounters, oldest first. |
| `POST` | `/campaigns/{id}/encounters` | Game master | Create an encounter from a `name`, `monsters` and `party_levels`. |
| `GET` | `/campaigns/{id}/encounters/{encounter_id}` | Game master | Read an encounter. |
| `PATCH` | `/campaigns/{id}/encounters/{encounter_id}` | Game master | Change any of `name`, `monsters` and `party_levels`; the others are kept. |
| `DELETE` | `/campaigns/{id}/encounters/{encounter_id}` | Game master | Delete an encounter. |
| `POST` | `/campaigns/{id}/encounters/{encounter_id}/place` | Game master | Drop every monster of the encounter on a map around a square, in one request. Returns `201 Created` with `{ encounter_id, map_id, pawns }`. |

Request fields:

| Field | Meaning |
|---|---|
| `name` | 1 to 100 characters, trimmed. Required on create. |
| `monsters` | Up to 20 `{ "slug": "goblin", "count": 4 }` entries, a count from 1 to 50, each monster listed once. Unknown slugs are rejected. |
| `party_levels` | Up to 10 levels from 1 to 20, such as `[3, 3, 4]`. Leave it empty to use the levels of the characters created in the campaign. |

```bash
curl -b session-cookies.txt -X POST \
  -H "Content-Type: application/json" -H "Origin: http://localhost:5173" \
  -d '{"monsters":[{"slug":"goblin","count":4}],"party_levels":[1,1,1,1]}' \
  http://127.0.0.1:8080/campaigns/{campaign_id}/encounters/evaluate
```

Every answer carries the monsters with their bestiary summary and `count`, the `party_levels` used, `party_from_campaign`, and a `rating`:

```json
{ "total_xp": 200, "budget": { "easy": 200, "medium": 300, "hard": 400 }, "difficulty": "easy" }
```

`rating` is `null` while the party is empty. The difficulty comes from the SRD 5.2 XP budget per character: each character adds its low, moderate and high budget for its level. An encounter worth up to the low budget is `easy`, up to the moderate one `medium`, up to the high one `hard`, and `deadly` beyond it. Saved encounters are rated when read, so they follow the party as it levels up.

### Placing an encounter on a map

The placement body holds the `map_id`, the square the game master clicked (`x`, `y`), and optionally a `layer_id` and `visible_to_players` (default `false`, so players only see the monsters once the game master reveals them).

```bash
curl -b session-cookies.txt -X POST \
  -H "Content-Type: application/json" -H "Origin: http://localhost:5173" \
  -d '{"map_id":"{map_id}","x":12,"y":8}' \
  http://127.0.0.1:8080/campaigns/{campaign_id}/encounters/{encounter_id}/place
```

- One pawn is created per monster, named after it and numbered when there are several (`Goblin 1`, `Goblin 2`…), and linked to its bestiary entry.
- A pawn covers 1 square for a Tiny, Small or Medium creature, 2 x 2 for Large, 3 x 3 for Huge and 4 x 4 for Gargantuan.
- The pawns fill the nearest free squares the clicked square leads to, biggest creatures first. They never cross a wall, a closed door or a blocking cell, never overlap a pawn already on the map, and a wall never runs through a large creature.
- Placement is all or nothing: if the squares reachable from the click cannot hold every pawn, or the clicked square is outside the map or blocked, the request returns `422 Unprocessable Entity` and nothing is created.
- The encounter then has `status` `placed` and the map's id in `map_id`. Placing it again adds a new set of pawns.
- Each new pawn goes to the live room like a pawn created by hand, so players get only the pawns they may see.

## Game master notes

The game master keeps private records of the campaign: free `note`s, `npc`s, `place`s and `quest`s. Every route is for the game master only; players get `403 Forbidden`, and no player route or live event carries these records.

| Method | Route | Access | Purpose |
|---|---|---|---|
| `GET` | `/campaigns/{id}/notes` | Game master | List records, most recently changed first, without their body. |
| `POST` | `/campaigns/{id}/notes` | Game master | Create a record. |
| `GET` | `/campaigns/{id}/notes/{note_id}` | Game master | Read a record with its `links` and the records pointing to it (`linked_from`). |
| `PATCH` | `/campaigns/{id}/notes/{note_id}` | Game master | Change any of `title`, `body`, `tags`, `data` and `links`; the others are kept. `tags`, `data` and `links` replace the previous values. The kind never changes. |
| `DELETE` | `/campaigns/{id}/notes/{note_id}` | Game master | Delete a record and the links to it. |

Fields:

| Field | Meaning |
|---|---|
| `kind` | `note`, `npc`, `place` or `quest`. Required on create. |
| `title` | 1 to 150 characters, trimmed. Required on create. |
| `body` | Free text, up to 20,000 characters. |
| `tags` | Up to 20 tags of 1 to 30 characters, stored in lowercase without duplicates. |
| `data` | Fields of the kind, each optional: an `npc` has a `role` and an `attitude` (`friendly`, `neutral` or `hostile`), a `place` a `region`, a `quest` a `status` (`planned`, `active`, `completed` or `failed`; `planned` when missing) and a `reward`. A free `note` has none, and unknown fields are rejected. |
| `links` | Up to 50 ids of other records of the same campaign, such as the place where an NPC lives or the NPC giving a quest. |

List filters, all optional: `kind`, `q` (part of the title or the body, case ignored), `tag`, and `status` (quests with that status).

```bash
curl -b session-cookies.txt -X POST \
  -H "Content-Type: application/json" -H "Origin: http://localhost:5173" \
  -d '{"kind":"quest","title":"Stolen relic","data":{"status":"active","reward":"200 gp"},"links":["{npc_id}"]}' \
  http://127.0.0.1:8080/campaigns/{campaign_id}/notes
```

## Responses and errors

Successful requests return JSON when a response object or collection is expected. Creates generally return `201 Created`; deletes return `204 No Content`. Error responses use a JSON object with an `error` field.
Current application-level status codes include:

| Status | Meaning |
|---|---|
| `401 Unauthorized` | No valid authenticated session. |
| `403 Forbidden` | Authenticated, but not a member or not permitted to perform the action. |
| `404 Not Found` | Resource not found, including invalid or expired invite codes. |
| `409 Conflict` | Duplicate account details, joining twice, or another conflicting operation. |
| `422 Unprocessable Entity` | Invalid or incomplete request data. |
| `500 Internal Server Error` | Unexpected server-side failure. |

This list reflects the routes currently registered in `crates/api/src/lib.rs`. It does not describe frontend screens, client routes, or future endpoints. Authentication and campaign permissions are enforced by the API.
