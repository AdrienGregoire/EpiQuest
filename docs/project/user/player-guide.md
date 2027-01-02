# Player's guide

You play a character in a campaign that a game master (GM) runs. This page covers what you can do today and what is coming.

## Get an account

1. Open the app and choose **Create one** under the sign-in form.
2. Fill in **Username** (at most 50 characters), **Email** and **Password** (at least 8 characters), then press **Create account**.
3. Creating an account does not sign you in. Go to **Sign in**, enter your email and password, and press the round sign-in button.

Tick **Stay signed in** if you use your own device and do not want to sign in again each time. The Google button is a placeholder and does not work yet.

## Join a campaign

Your GM gives you an **invite code**: 8 characters made of capital letters and digits (the letters I and O and the digits 0 and 1 are never used, so the code is hard to misread).

1. Open **Campaigns**.
2. In the **Join a campaign** card, type the code in **Invite code**. Capital letters are not required.
3. Press **Join**. You land on the campaign page.

The campaign now appears under **Campaigns you play in**. Things that can go wrong:

| Message | Meaning |
|---------|---------|
| Invalid or expired invite code | The code is wrong, was revoked, or is older than 7 days. Ask your GM for a new one. |
| You already joined this campaign | You are already a member. Open it from your list. |
| You are the game master of this campaign | A GM cannot join their own campaign as a player. |

## What you see in a campaign

The campaign page shows its name, its description and the list of **members** with their role (game master or player). That is all the web app shows today.

## What the rules give you

Even though the screens are not there yet, the server already enforces these rules, so you know what to expect:

- **You see what the GM lets you see.** A player reads the campaign, its members and its maps. Only the GM changes a campaign, creates invites, edits maps, and reveals or hides the fog of war.
- **Dice are rolled by the server**, so nobody can choose their result. Each roll has a visibility: **public** (everyone reads it), **private** (only you and the GM) or **hidden** (only the GM, you will not see the result of your own hidden roll). See the [dice reference](dice-notation.md).
- **The fog of war** is kept by the server: the map starts fully hidden and only the GM reveals or hides cells. The server only sends you what is revealed: cells, walls, doors and the pawns you can see. Anything under the fog, and the GM notes, are never sent to you. The background image of a map comes with the fogged cells painted black.
- **You can measure** distances and area-of-effect shapes on a map, since these answers reveal nothing secret. Use the [FAQ](faq.md) for the details.

## Not in the app yet

Rolling dice on screen, viewing a map, the character sheet and the character wizard. Rolls and maps already work through the [API](../../developer/api.md) for the curious or for testing. Your character is built with the rules in the [character creation tutorial](character-creation-tutorial.md).

## Good manners at the table

The project follows a [code of conduct](../../CODE_OF_CONDUCT.md). In short: be kind, let others play, and tell your GM if something makes you uncomfortable.
