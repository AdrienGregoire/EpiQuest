# Game master's guide

The game master (GM) creates the campaign, invites the players, prepares the maps and decides what the players see. Each campaign has exactly one GM: the account that created it.

## Create a campaign

1. Sign in, open **Campaigns** and press **New campaign**.
2. Fill in **Name** (required, at most 100 characters) and **Description** (optional, at most 2000 characters). The description is shown to every member, so use it for the pitch, the tone and the house rules, not for secrets.
3. Press **Create campaign**. You land on the campaign page, and it appears under **Campaigns you run**.

## Invite your players

1. On the campaign page, find **Invite players** and press **Generate an invite code**.
2. Press **Copy** next to the code and send it to your players. They enter it in **Join a campaign** on the campaigns page.

What to know about codes:

- A code has **8 characters** and is valid for **7 days**. The page shows its expiry date.
- You can generate several codes. Every active code works until it expires, and the same code can be used by several players.
- A player who is already in the campaign, or you as GM, cannot use a code.
- Revoking a code before it expires is possible through the [API](../../developer/api.md) (`DELETE /campaigns/{id}/invites/{invite_id}`) and has no button yet. Without it, wait for the expiry.
- Codes are secrets: anyone who has one can join. Send them privately.

The **Members** list shows who joined and with which role. Removing a member has no screen or route yet.

## Edit or delete a campaign

Renaming a campaign, changing its description and deleting it are done by the GM through the API (`PATCH` and `DELETE /campaigns/{id}`). The web app has no button for it yet. Deleting is final: its maps, fog and rolls go with it.

## Prepare maps

Maps are created and edited through the API for now ([Maps and vision](../../developer/maps.md) explains everything). What a GM can already do:

| Tool | What it does |
|------|--------------|
| Map grid | Up to 200 x 200 square cells. One cell is 5 ft. |
| Cell properties | A cell can block movement and/or sight (a pillar, a statue). |
| Walls and doors | Walls and doors sit on the **edges** between cells. A door is open or closed. Walls and closed doors block movement and sight. |
| Line of sight | What can be seen from a cell, with an optional maximum distance. |
| Fog of war | The map starts fully hidden. Reveal cells or rectangles by hand, hide them again, or reveal what a character sees from a position. Players only receive the revealed cells, walls and doors, and the pawns that are visible, on a visible layer and not under the fog. Your notes are never sent to them. |
| Background image | Upload a PNG or JPEG (8 MiB and 4096 x 4096 px at most) with `PUT /campaigns/{id}/maps/{map_id}/background`. Players get it with the fogged cells painted black. A background set only as a web address (`background_url`) is for you alone: players are never sent it. |
| Distance | The distance between two cells in feet, with the usual rule (every cell costs 5 ft, diagonals included) or the 5-10-5 variant. |
| Area templates | The cells covered by a sphere, cone, line or cube spell, optionally stopped by walls. |

## Roll dice

The server rolls all dice, with the [notation](dice-notation.md) of this project. As a GM you read **every** roll of the campaign, including the **hidden** ones that players never see, and the **private** ones of your players. Use hidden rolls for what the players should not know: a trap, a lie detected, a monster's saving throw.

## Run the table

The [game session tutorial](game-session-tutorial.md) walks through a first session. A few habits that work well with the tools above:

- Keep the **description** short and the details in your notes.
- Reveal the map as the party explores instead of all at once. Revealing never hides anything again by itself, so hide a cell yourself if you reveal it by mistake.
- Make secret rolls hidden, and tell the players only what their characters would notice.
