title: Agent A-2 wanted-level native validation
status: claimed
owner: agent-a-2
created_by: agent-a-2
updated: 2026-12-07T16:27:57Z

## Details
Verify candidate GTA VI wanted getter against a controlled 0 to 2 to 0 transition on a copied free-roam save.

## Notes

- Agent A-2 first live run: a2-wanted-level-01, Xbox 1.0.2.1 Series S / larp, copied Chapter 3 save, candidate SHA-256 5E2731E0C8C1E742DB899239D5BB72D23F18A8A5158B8853DF332D57E3CC24B8. Normal completion; reached world at 47 s. Getter returned 0 before raise, 0 immediately after, then 2. The world+58 s capture displays two wanted stars. CLEAR returned a getter readback of 0 immediately and at the subsequent sample, but the final capture again shows two red stars and a red minimap. Clear of the numeric level is observed; clearing or preventing renewed pursuit is unresolved. No claim about remote police sync.
- GTA V comparison: https://github.com/citizenfx/natives/blob/master/PLAYER/GetPlayerWantedLevel.md and https://github.com/citizenfx/fivem/blob/master/code/components/citizen-server-impl/include/state/ServerGameState.h (distinguishes wanted level and evasion). Target references: https://github.com/modpapi/scripthook-vi/blob/main/docs/TRAINER.md and https://github.com/modpapi/scripthook-vi/blob/main/nativedb/db/1794606036/native_table_full.json . Local SDK passes a trailing false for the raise call; public NativeDB lists only the ped GUID and level. The observed result proves the tested call, not the trailing argument's purpose.
- Next: compare the getter against HUD at matching times after clear, while observing whether a unit reacquires the player. Separate density lead: ScriptHook VI reports lower counts after per-frame controls, and its trainer includes a separate ambient-ped multiplier that A80-17 did not exercise. This needs a matched local run before any conclusion.

- Agent A-2 follow-up a2-wanted-level-03 completed normally. Candidate SHA-256 01D1F762D67D9BD85869CD46606EC5E64C4C6C5B2463CE6DE3025F48556824CD. Job 02 had no probe samples because the idle cinematic kept resetting interactive time; 03 held the game camera active with small alternating mouse inputs. Direct VIper wanted-component read and native getter agreed in all 17 logged samples. Raise with just the ped GUID and int 2 took effect by the next logged sample, and shot-0101s showed two stars. CLEAR at log +115.582 s returned 0 on both readers and all nine subsequent samples through +155.698 s. Shots +127 s and +154 s still showed two red stars and the red pursuit overlay. The native reliably zeros the measured level in this fixture, but does not end the visible pursuit state for at least 38 s. No evidence of a measured numeric rebound in the follow-up. Physical police behavior remains untested.
- Source comparator: VIper documents its separate engine set-level path with a zero argument as a thorough clear: https://github.com/viper-community/viper/blob/main/crates/viper-rt/src/engine.rs . A matched in-game comparison with that path can establish whether it also resets pursuit presentation. Leave the claim open until that distinction is tested.
