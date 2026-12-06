# ReVIved 0.0.30 two-PC tests

Do them in order. For each one, write down what you saw using the report format at the bottom.
**Host** = the player running the server. **Joiner** = the other player. Both play.

## T1. Join, see each other (most important)
1. Both join (START-HERE step 4) and reach free roam.
2. Check: server shows 2 joins; game shows `2/16 players`.
3. Joiner: F8 → Players → pick host → F11 (teleport). Wait for "Teleported".
4. Both: do you see the other player's **body** with their **name tag** (name + distance) over the head?
5. Walk around each other, run, stop. Does the other body walk/run smoothly, in the right direction, without
   sliding or jumping? How far behind (roughly) is it?
6. Walk out of sight and back: off-screen players show an arrow at the screen edge.

## T2. Leave and rejoin
1. Joiner closes larp. Host: does the body and tag disappear within ~10 s? Any leftover body?
2. Joiner rejoins with the **same name** (if refused with NameTaken, note how long until it works). Host: exactly **one** body, one tag?
3. Swap roles for the leave (host's game, not the server window).

## T3. Falls, ragdoll, death, respawn
1. One player jumps off something tall while the other watches. Observer: fall, ragdoll, getting up, walking again?
2. One player dies (fall from height, drown, traffic). Observer: does the body die where it should, and stay down?
   **Slow motion:** the dying player's death slow-mo must **not** slow down anything for the observer (their game,
   their movement, their view of the world). Note any slowdown on either PC.
3. The dead player respawns. Observer: one new body at the respawn point, old one gone?
4. Observer keeps their own health, position and control the whole time?

## T4. Connection errors (quick)
1. Joiner tries a wrong password (if one is set): clear refusal?
2. Joiner uses a wrong host address: nothing crashes; it just doesn't join.

## Not in this build yet (don't test, just note if you try)
Vehicles (driving together), fighting/damage, flying, chat. Ambient traffic is never synced.

## Report format (one per test; paste into the GitHub issue or Discord)

```
Test: T1.4
PC: host | joiner      Name: <player name>
Result: pass | fail | partly
What I saw: <one or two sentences>
Other PC saw: <if you know>
Time: <clock time, so we can find it in the logs>
F9 snapshot taken: yes | no
```

After the session, both players send `Larp\mods\revived-lan-client.log`, and the host also sends the newest
`server\server-*.log`. Screenshots are fine in Discord, but never commit screenshots, logs or game files to the repo (words, numbers and hashes only).
