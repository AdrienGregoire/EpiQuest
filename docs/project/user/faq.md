# Frequently asked questions

## Account

**I created an account but I am not signed in.**
That is normal: creating an account does not sign you in. Go to **Sign in** and use the same email and password.

**Which password rules are there?**
At least 8 characters. Nothing else is required, so prefer a long passphrase.

**I forgot my password.**
There is no password reset yet. Ask the project team, or create another account with a different email.

**Why do I sign in with my email and not my username?**
The email identifies your account. The username is what the other members of a campaign see.

**What does "Stay signed in" do?**
With it, your session lasts 7 days on this browser. Without it, you are signed out when you close the browser. Do not tick it on a shared computer. **Sign out** in the header ends the session on this device.

**The Google button does nothing.**
Correct: it is a placeholder. Sign-in with Google is not available.

## Campaigns

**What is the difference between a GM and a player?**
The GM created the campaign and is the only one who can change it, invite people, edit maps and reveal the fog. Players read the campaign and take part in it. One account can be the GM of one campaign and a player in another.

**My invite code says "Invalid or expired invite code".**
Codes last 7 days and can be revoked. Check the code (capital letters or not, it does not matter) and ask for a new one if needed.

**Can several players use the same code?**
Yes, until it expires.

**Can I leave a campaign, or remove a player?**
Not yet. There is neither a screen nor a route for it.

**Can I change the name or description of my campaign, or delete it?**
Only through the API, by the GM. The web app has no button for it yet.

**Can I be GM and player in the same campaign?**
No. The GM of a campaign cannot join it as a player.

## Dice

**Can I roll dice in the app?**
Not on screen yet. Rolls work through the [API](../../developer/api.md); the [dice reference](dice-notation.md) has the syntax and an example.

**Is the roll really random? Can the GM or a player cheat?**
Dice are rolled on the server, not in the browser, and the result is stored. The person who rolls only sends the notation.

**What is the difference between public, private and hidden?**
Public: everyone reads it. Private: you and the GM. Hidden: the GM only. The GM reads all rolls.

**Why does `2d6*2` not work?**
Only `+` and `-` exist. See [Dice notation](dice-notation.md#adding-things-up).

**How do I roll with advantage?**
`2d20kh1` keeps the higher d20, `2d20kl1` keeps the lower one for disadvantage.

**Can I see the odds before rolling?**
Yes, with `POST /dice/probability`. It returns the minimum, maximum, average and the chance of each total.

## Maps and the fog of war

**Is there a map screen?**
Not yet. Maps, walls, doors, line of sight, fog, distances and area templates exist on the server and in the API. See the [GM guide](gm-guide.md#prepare-maps).

**How are distances counted?**
One cell is 5 ft. By default every step costs 5 ft, diagonals included. A variant counts diagonals as 5 ft, then 10 ft, then 5 ft again, and so on.

**What shapes can a spell cover?**
Sphere, cone, line and cube. The area stops at walls and closed doors unless the request says otherwise. A sphere includes its centre; the other shapes start next to the caster.

**Will the fog really hide the map from players?**
Yes for the data: the map starts hidden, only the GM reveals cells, and the server only sends players the revealed cells, walls and doors, and the pawns they can see. Pawns under the fog, hidden pawns and the GM notes are never sent to players. The background image is hidden too when the GM uploads it: players receive it with the cells under the fog painted black. A background given only as a web address is never shown to players, because the server cannot hide it.

## Characters

**Is there a character sheet?**
Not on screen yet. The rules engine validates a level 1 character and computes the sheet. See the [character creation tutorial](character-creation-tutorial.md).

**Which rules does the game use?**
The SRD 5.2 (the 2024 free rules). Backgrounds give the ability score bonuses, not species.

**Can I roll my ability scores?**
Yes: with the *rolled* method, the **server** rolls them (`4d6`, drop the lowest, six times) and you assign the results.

**How far can a character go?**
The level up rules cover levels 1 to 5 for now.

## Something does not work

**A page says "Something went wrong".**
Reload the page. If it comes back, the server may be down or restarting. Try again in a minute.

**A campaign says "Campaign not found" or "Something went wrong".**
You may not be a member of it, or it was deleted. The link of a campaign works only for its members.

**I am sent back to the sign-in page.**
Your session ended (it lasts 7 days at most, or you signed out on this device). Sign in again.

**Where do I report a bug or suggest a feature?**
On the project's GitHub page, in the issues. See [Contributing](../../CONTRIBUTING.md).

## About the project

**Is it free?**
The code is under the MIT license, and the game content comes from the SRD 5.2 under a Creative Commons license. See the [attribution](../../ATTRIBUTION.md).

**Can I help?**
Yes: read [Contributing](../../CONTRIBUTING.md) and the [developer introduction](../../developer/introduction.md).
