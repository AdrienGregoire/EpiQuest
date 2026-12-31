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
| `GET` | `/campaigns/{id}/maps/{map_id}` | Campaign member | Read a map. |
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
