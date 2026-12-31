# Real-time connection

Clients keep a WebSocket open on the campaign they are playing, so the server can push information without being asked. This page describes the connection layer. The game updates sent through it (player views, live state, approximate creatures) are added by the next real-time tickets.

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
| `event` | When the server broadcasts a game update | `kind`, `data` |
| `resync` | When the client was too slow and missed events | none: reload the state over HTTP |

`users` is a list of `{ "user_id", "username", "role" }`, one entry per connected user.

## Keeping the connection healthy

- The server sends a ping every 30 seconds and closes the connection if no pong came back since the previous one. Browsers and Ktor answer pings by themselves.
- At the same moment it checks that the session is still valid and that the user is still part of the campaign. After a logout, an expired session or a deleted campaign, the connection is closed with code `1008`.

## How it works

`realtime::Hub` is an in-memory map `campaign id -> room`. A room holds a `tokio::sync::broadcast` channel and the list of its connections. Joining a room returns a `Subscription`; dropping it (disconnect, error, task cancelled) removes the connection, announces the departure and deletes the room once empty.

The hub is shared with the routes as an `Extension<Hub>`. A route that changes the game state will call `hub.broadcast(campaign_id, ServerEvent::Event { .. })` after it saved the change.

Limits of this first version: the hub lives in the memory of one API process, so several API instances would not see each other's rooms, and every event goes to everybody in the room (filtering per role comes with the player view).
