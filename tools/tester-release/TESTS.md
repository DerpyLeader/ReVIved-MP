# ReVIved 0.0.37 two-PC tests (session 2)

Host = the player running the server. Joiner = the other player. Both start from a free-roam save past the
prologue (the host's Chapter 3 save works). Meet up first: F8 -> Players -> pick the other player -> F11.

## T1. Each other's character (new)
1. Look at each other. Do you see the **other player's own character and clothes** (not a copy of yours)?
2. If you change outfit (or character), does the other player see the change within ~10 s?

## T2. Driving (new) - the main test
1. Joiner gets into an ordinary car and drives slowly around the host, then a sharp turn, then a stop.
   Host: is the joiner **sitting in the driver's seat** of a car, and does the car **follow smoothly** (no sliding
   sideways, no jumping, no driving through walls)? How far behind does it feel (rough seconds)?
2. Joiner gets out. Host: does the joiner **climb out and walk**, and does the car **stay parked** where it was left?
3. Swap: host drives, joiner watches. Same questions.
4. Joiner drives fast down a long road for ~30 s while the host follows on foot or in a car.
   Any warping or the car disappearing?
5. Not built yet (just note what happens): riding as a passenger in the other player's car, motorbikes, boats,
   planes.

## T3. Death (repeat from session 1)
1. One player dies. Other: does the body die and stay down, then one new body appears on respawn?
2. **Slow motion:** does the dying player's death slow-mo slow down anything on the **other** PC?

## T4. Leave and rejoin (repeat)
Joiner closes larp, then rejoins with the same name: exactly one body, one tag?

## Still not synced (don't test, just note if you notice)
Weapons and shots (being built), damage/kills between players, traffic and pedestrians (approved, after
driving), chat.

## Report format (one per test)
```
Test: T2.1
PC: host | joiner      Name: <player name>
Result: pass | fail | partly
What I saw: <one or two sentences>
Time: <clock time>
F9 snapshot taken: yes | no
```
After the session: both send `Larp\mods\revived-lan-client.log`; host also the newest `server\server-*.log`.
Screenshots are fine in Discord, but never commit screenshots, logs or game files to the repo.
