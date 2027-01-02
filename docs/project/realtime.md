# Real-time connection

Clients keep a WebSocket open on the campaign they are playing, so the server can push information without being asked. This page describes the connection layer. It also lists the game updates pushed through it (live state sync).

## Connecting

```
GET /campaigns/{id}/ws        (WebSocket upgrade)
```

| Rule | Behaviour |
|---|---|
| Authentication | The session cookie is sent with the handshake. No cookie: `401`. |
| Access | Same as every campaign route: members and the game master. Others: `403`. |
| Origin | A browser handshake carries an `Origin` header, which must be in `ALLOWED_ORIGINS` (`403` otherwise). The normal CSRF check only covers `POST`, `PUT`, `PATCH` and `DELETE`, so the route does it itself. Clients that are not browsers (the mobile app) send no `Origin` and are accepted; they still need the cookie. |
| Limit | 100 connections per campaign (`409` beyond). |

In development, the Vite proxy forwards `/api/*` WebSockets too (`ws: true`), so the browser keeps using one origin.

## Messages from the server

Every frame is a JSON text frame with a `type` field. Clients do not send anything yet; frames from the client are ignored, and a frame larger than 4 KiB closes the connection.

| `type` | Sent | Fields |
|---|---|---|
| `welcome` | Once, right after connecting, to the new client only | `campaign_id`, `role` (`gm` or `player`), `users` |
| `presence` | When a user arrives or leaves (a second tab of the same user does not count) | `users` |
| `event` | When the server pushes a game update (see [Live state](#live-state)) | `kind`, `data` |
| `resync` | When the client was too slow and missed events | none: reload the state over HTTP |

`users` is a list of `{ "user_id", "username", "role" }`, one entry per connected user.

## Keeping the connection healthy

- The server sends a ping every 30 seconds and closes the connection if no pong came back since the previous one. Browsers and Ktor answer pings by themselves.
- At the same moment it checks that the session is still valid and that the user is still part of the campaign. After a logout, an expired session or a deleted campaign, the connection is closed with code `1008`.

## How it works

`realtime::Hub` is an in-memory map `campaign id -> room`. A room holds a `tokio::sync::broadcast` channel and the list of its connections. Joining a room returns a `Subscription`; dropping it (disconnect, error, task cancelled) removes the connection, announces the departure and deletes the room once empty.

The hub is shared with the routes as an `Extension<Hub>`. A route that changes the game state calls `hub.publish(campaign_id, Audience, ServerEvent::Event { .. })` after it saved the change (`broadcast` is `publish` to `Audience::Everyone`). Each connection knows its user and role, and skips the events that are not addressed to it, so a hidden piece of information never reaches a player's socket.

| `Audience` | Who receives it |
|---|---|
| `Everyone` | every connection |
| `Gm` | the game master |
| `Players` | players only |
| `User(id)` | every tab of one user |

## Live state

The helpers live in `crates/api/src/live.rs`. The payloads are the same ones the HTTP routes return, so a client can reuse its parsers. Events are sent **after** the change is saved and **best effort**: a failure is logged, never turned into an error for the request, and a client that missed something reloads over HTTP (`resync`, reconnection).

| `kind` | To | `data` |
|---|---|---|
| `pawn_upserted` | GM | `{ map_id, pawn }` (full pawn) |
| `pawn_upserted` | players | `{ map_id, pawn }` (player pawn), only if the pawn is visible to them after the change |
| `pawn_removed` | GM | `{ map_id, pawn_id }` |
| `pawn_removed` | players | `{ map_id, pawn_id }`, only if they could see it before (deleted, hidden, moved under the fog, layer hidden) |
| `fog_changed` | GM | the fog (as `GET .../fog`) |
| `map_changed` | GM | `{ map_id }` after a map, wall, door, layer or background change: reload it |
| `map_view` | players | the whole player view (`map`, `fog`, `pawns`), sent after a fog, map, door, layer or background change. `map.background_url` changes with the fog: download the image again when it does |
| `roll` | see below | the roll, as `POST /rolls` returns it |

Rolls follow their visibility: `public` goes to everybody; `private` goes to the GM (full) and to the roller; `hidden` goes to the GM (full) and the roller only gets the redacted trace (no notation, total or result). A GM's own private or hidden roll only goes to the GM.

Nothing is sent when the request is refused, and nothing is computed when nobody is connected to the campaign.

### Not synced yet

Initiative, hit points and revealed documents are part of the ticket, but the server has no model or route for them yet (the `combats` tables exist, nothing uses them). When they arrive, their routes must call `live::…` or `hub.publish` with the right `Audience`, the same way the pawn routes do.

## Limits

The hub lives in the memory of one API process, so several API instances would not see each other's rooms.
