# The police in Carbon's city

Part of [Carbon's city beside Rockport](carbon-world.md). The police of this game work in Palmont as they do in Rockport: the
same code, the same tables of the install, and what Palmont's own track file adds. Nothing here changes Rockport's tables, so
with the city off, and in Rockport with it on, the police are as before.

## What needs nothing **[built]**

The police read the world through its road network, its collision and its track path zones. Palmont's roads join the network
([Joining the tables](carbon-world.md#joining-the-tables)), so with no code of their own:

- **Patrols** come from the traffic's cop share on Palmont's roads, once the start-of-session lockout ends, and start a chase on
  an offence as anywhere.
- **A chase** places its cops along the cop roads round the player, calls backup and support, forms up, and ends busted or
  evaded with the cool-down. The levels, waves, formations and support tables are the install's, which name no place.
- **The helicopter** follows at its heights above the player. Carbon's stream file has no height sheet (`HeliSheet`), so in
  Palmont the helicopter has no floor of its own: where no triangle of Rockport's sheet lies under it, it keeps the heights
  of its rules.
- **The arrest** returns the car to the last respawn marker the career has, which is in Rockport: Palmont has no safe
  houses.

## The road between the cities **[built]**

A chase places its cops only on segments open to cops (`NO_TRAFFIC` and `COPS_XOR_TRAFFIC` both set or both clear). Those of
the exit, the canyon road and the bridge have both clear, so traffic and cops use the whole way. Its tunnel is a zone of type
3 of its own.

## Track path zones **[built]**

Carbon's `TrackPathZones` records have this game's layout ([road-network](../formats/road-network.md#track-path-zones-0x3414a-decomp--verified)),
and the types both games have mean the same. The zones of the joined parts that are of these types are moved with their part
and added after Rockport's:

| Type | Name | Read by |
| --- | --- | --- |
| 3 | Tunnel | the helicopter, which cannot see into one; the shelters below |
| 4, 5, 7 | Overpass, small overpass, garage | the shelters of the cameras and the weather, which test their height; the speech's enclosures |
| 8 | Hidden | the hiding spots |
| 10 | Dynamic | the speech's enclosures |

Carbon gives zero as the height of its hiding spots; a zone without a height holds the player at any height, as in this game.
Its hiding spots name no scope (data word 0 is 0), so they hide from cars and the helicopter alike.

Left out: the streaming predictions (6), which name Carbon's own section numbers; the traffic patterns (9), which name patterns
this game does not have (Palmont's traffic takes the pattern it has); and Carbon's own types above 14. Carbon has no no-cop-spawn
(13) or pursuit-start (14) zones in the city.

## Street names **[built]**

A road's speech id names its street in the cops' radio. Carbon's ids are its own, and the same numbers here name streets of
Rockport, so Palmont's roads lose theirs: the cops there name no street and call no district, which the radio already does on
any unnamed road.

## Not done

- A chase forced with the console on the bridge does not always get a first cop: it was seen both with and without one.
  Chases that come from the city keep their cops there.
- No height sheet for the helicopter over Palmont; it can cut through tall buildings when it turns with the player.
- No street or district names on the radio in Palmont.
- No safe houses in Palmont: an arrest there returns the car to Rockport.
- Some of Palmont's pursuit breakers open their zone without falling pieces or without the cut: see
  [its breakers](carbon-breakers.md#what-differs).
