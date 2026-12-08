# ReVIved 0.0.62 multi-player tests

Host = the player running the server (and the world host: joins first). Joiners = everyone else. Everybody starts
from a free-roam save past the prologue (the host's Chapter 3 save works). Meet up first: F8 -> Players -> pick a
player -> F11.

## T1. Characters (repeat)
Everyone sees everyone else's own character and clothes, one body and one name tag each.

## T2. Guns (new)
1. One player draws a pistol, then a rifle, then a shotgun. Others: is it the **right gun** each time?
2. Aim at a wall, then up at the sky, then at the ground. Others: does the body **point the gun the same way**?
3. Fire 5 shots at one spot on a wall. Others: do the bullet marks land **on that spot**?
4. Known: the body does not play the firing animation yet.

## T3. Cars and players near them (changed, please look closely)
1. Player A parks a car and stays in it. Player B walks around it, bumps into it, climbs on the roof.
   Is B **pushed or thrown** at any point? Does A's car twitch?
2. B presses enter at A's **driver door** while A sits there. Expected: B is not allowed to pull A out; B goes
   to a free seat or nothing happens. What happened?
3. A gets out; B gets in and drives A's car away. What does A see?
4. A drives past B at speed. Does the car pass smoothly?

## T4. World sync (new; only when the host switched it on)
1. Stand together at a street. Pick one pedestrian and one moving car: does **everyone see the same one**
   (same model, same clothes, same place)? Count how many pedestrians each of you sees in front of you.
2. Find pedestrians **standing in a group, on a phone, sitting or leaning**. Do they do the same on every screen?
3. A **joiner** shoots a pedestrian. Does it die on the host's screen and on a third player's screen?
   Then the **host** shoots one. Does it die for the joiners?
4. Everyone drives to a busy road and stays 5 minutes. Any freeze, any player's game closing?
5. Time of day and weather: compare the in-game clocks and the sky. When the weather changes for the host,
   does it change for everyone within about 10 seconds?

## T4b. Splitting up and meeting again (new in 0.0.62)
The world now has one host **per place**, not one for the whole session. Players who are together (within
about 100 m) see one player's traffic and pedestrians; a player who ends up more than about 160 m from that
player keeps the pedestrians and cars around him and runs them on his own PC from then on.
1. Stand together at a busy street. One player (A) notes 3 pedestrians and 2 parked cars near player B, then
   drives 300 m away. B: do the **same pedestrians and cars stay**, and do they keep walking and driving?
2. A comes back. Expected: A now sees **B's** pedestrians and cars (the ones that stayed). Do A's and B's
   screens match again after about 10 seconds?
3. Two players start in different parts of the map. Does each have a normal, full street? Then meet.
4. Cars: open a car door and leave it open, burst a tyre, break a window. Does the other player see it?
   Cars should **not** look wrecked on one screen and fine on the other (that was a bug in a test build).

## T5. Jumping and climbing (new)
Jump, climb a wall, stand on a car. Others: does the body go up and stay up (not sink into the car)?

## T6. Death, leave and rejoin (repeat)
1. One player dies: the body stays down, then one new body on respawn; nobody else is slowed down.
2. A joiner closes larp and rejoins with the same name: exactly one body, one tag.
3. The **host** (world host) leaves and rejoins: traffic and pedestrians switch to another player's and back.

## Report format (one per test)
```
Test: T3.2
PC: host | joiner      Name: <player name>
Result: pass | fail | partly
What I saw: <one or two sentences>
Time: <clock time>
F9 snapshot taken: yes | no
```
After the session: everyone sends `Larp\mods\revived-lan-client.log`; the host also the newest
`server\server-*.log`. Screenshots are fine in Discord, but never commit screenshots, logs or game files to the repo.
