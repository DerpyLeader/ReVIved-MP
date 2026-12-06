//! Client core (Agent B, B92): DLL entry under larp, hooks, game-thread tick, mailboxes, config,
//! log, frame-time budget counter. So far only the `GameApi` mock; the rest lands with B92.

pub mod mock;
