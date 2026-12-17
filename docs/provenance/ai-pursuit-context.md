# Pursuit context integration

- Date: 2026-10-23.
- Spec: [ai-pursuit-context.md](../specs/ai-pursuit-context.md), complementing
  [ai-pursuit-heat.md](../specs/ai-pursuit-heat.md) sections 1 and 3.
- Reference: [dbalatoni13/nfsmw](https://github.com/dbalatoni13/nfsmw), CC0-1.0,
  decompiled. `AIPursuit.cpp` constructor and growth update, `GRaceStatus.h`
  heat/bin accessors, `AIVehicle.cpp` heat table selection, generated `gameplay`
  declarations. Read for facts only.
- Implementation: authored Rust data readers and event-lifetime integration;
  no reference implementation copied or ported.

The runtime selects the race table for non-pursuit races before construction and restores the
open-world table when leaving the race. Wave, backup, growth and rep data use
the selected table. Heat bounds distinguish career events, quick races,
challenges and the final pursuit. Challenge limits come from the event's actual
bin fields; special heat levels do not identify an event by themselves.

Automatic pursuit starts obey context bounds. Development console heat starts
can raise the ordinary cap. The final pursuit fixes heat at six and cannot end
through ordinary cooldown. Growth adds a bucket multiplier only with a loaded
career profile; challenges use the last bucket.

Synthetic checks cover event maximum precedence, absent `MaxRaceHeatLevel`,
career/quick-race/challenge/final bounds, profile-dependent growth and explicit
development overrides. Installed checks inspect all ten rows of both tables and
keep wave size distinct from engagement budget. These are code and data checks,
not matched original/remake gameplay acceptance. No new original-game recording
was used. The unavailable PC `MaxRaceHeatLevel` field retains the bin maximum;
its getter implementation remains an evidence gap.

The generated `pursuitlevels` declarations identify `CollapseInnerRadius` as
`Int32`, unlike the floating-point outer radius. The reader preserves this
distinction; installed tests check the selected collection, field and decoded
type for every heat row before testing the resulting runtime tables.

## Race HUD and restart checks

PC v1.3 DetermineHudFeatures (0x57ca60), SetHudFeatures (0x57cdb0) and
PursuitBoard::Update (0x57aee0). The first routine branches on racing play
mode and the event's pursuit flag. An ordinary race selects position and
leaderboard features. The other branch enables the pursuit and milestone
boards. The cooldown meter belongs to the pursuit board. The ground radar
and separate busted warning have independent gates. The release HUD timer
still uses the pursuit's time remaining and the required time minus the
seven second sight window (0x4338e0 and 0x4338f0).

Checked Game_ResetCopsForRestart (0x60ab10) and the cop manager's reset
(0x43a200). The manager removes roadblocks, pursuits and active police, clears
suppression and sets the restart lockout. The challenge exception removes the
ordinary 60 second hold. World-only lockouts and pursuit outcomes are separate.
Cross-checks used the existing local CC0 reference for FEPkg_Hud, FePursuitBoard
and AICopManager. Installed gameplay data mark 16.2.3 as an ordinary event.
