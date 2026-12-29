# Game session tutorial

A first session, from the empty app to the first roll, with one game master (GM) and one or more players. Allow about ten minutes for the setup.

## Before you start

- Everyone needs an account: see the [player's guide](player-guide.md#get-an-account).
- Decide who is the GM. Only the GM creates the campaign.

## Step 1: The GM creates the campaign

1. Sign in, go to **Campaigns**, press **New campaign**.
2. Enter a name (for example *The Lost Crypt*) and a short description, then **Create campaign**.

## Step 2: The GM invites the players

1. On the campaign page, press **Generate an invite code**.
2. Copy the 8-character code and send it privately to each player. It is valid for 7 days.

## Step 3: The players join

1. Each player signs in, opens **Campaigns** and types the code in **Join a campaign**, then presses **Join**.
2. The campaign page opens. The **Members** list shows everyone present, with their role.

If a player gets "Invalid or expired invite code", generate a new one.

## Step 4: Build the characters

Each player prepares a level 1 character with the [character creation tutorial](character-creation-tutorial.md). There is no creation screen yet: write the character on paper or in a note, and the GM checks it against the same choices.

## Step 5: The GM prepares a map (API)

1. Create a map with the API: `POST /campaigns/{id}/maps` with a `name`, a `width` and a `height` in cells (the grid size in pixels and a background image are optional).
2. Add walls and doors on the edges with `PATCH /campaigns/{id}/maps/{map_id}`.
3. The map starts **hidden**. Reveal the starting room with a rectangle:

```sh
curl -b session-cookies.txt -X POST \
  http://127.0.0.1:8080/campaigns/{campaign_id}/maps/{map_id}/fog/reveal \
  -H 'content-type: application/json' \
  -d '{"rects": [{"x1": 0, "y1": 0, "x2": 9, "y2": 7}]}'
```

The exact bodies are in [Maps and vision](../../developer/maps.md).

## Step 6: Play a scene

Describe the scene out loud or in your usual chat. When the rules ask for a roll:

1. The player says what the character does, and the GM names the roll ("Roll Perception, DC 13").
2. The player rolls on the server with the [notation](dice-notation.md), here `1d20+3` for a +3 bonus **(API)**:

```sh
curl -b player-cookies.txt -X POST http://127.0.0.1:8080/campaigns/{campaign_id}/rolls \
  -H 'content-type: application/json' \
  -d '{"notation": "1d20+3"}'
```

3. Everyone can read a public roll with `GET /campaigns/{campaign_id}/rolls`. The GM compares the `total` with the difficulty and tells what happens.

The GM can roll in secret with `"visibility": "hidden"`: only the GM will read it.

## Step 7: Explore, measure, reveal

- When the party opens a door, update the door state on the map and reveal what they now see. `POST .../fog/reveal-from-sight` does it from a position and respects walls and closed doors.
- To check a spell's reach, use `POST .../measure` (distance between two cells) and `POST .../template` (the cells a fireball or a cone covers).

## Step 8: Wrap up

Nothing needs saving: campaigns, maps, fog and rolls are stored by the server. Sign out from the app header if you share the device. Next session, open the campaign again, and the roll history and fog are as you left them.

## A short checklist for the GM

- The campaign exists and every player is in the **Members** list.
- Every player has a character ready.
- The first map is created and its starting area revealed.
- You know which rolls you will make hidden.
