# NFS: Carbon's city beside Rockport

An option of this project: the player points the game at an install of NFS: Carbon (2006), and that game's city, Palmont, joins
Rockport as one world that can be driven through without a load. Neither original game has this. Nothing of Carbon is shipped;
its files are read from the player's install and changed in memory.

## Turning it on **[built]**

The F5 panel, Places, "NFS Carbon's city": the folder of the install and a switch. They are kept in the config file:

```toml
[carbon]
enabled = true
folder = "D:/Games/Need for Speed Carbon"
```

The environment variable `NFSC_GAME_DIR` turns it on for one run and wins over the file. It is read when a world loads. Only
`TRACKS/L5RA.BUN` and `TRACKS/STREAML5RA.BUN` are needed, so any release of the PC game will do. When the folder is wrong or a
file cannot be read, the reason is logged and the game plays in Rockport as always. Off is the default.

## Joining the tables

Carbon's track has the same chunks as this game's. Its layouts differ where [the formats](#format-differences) say so.

- **Place.** Palmont moves by (-9500, 0, 0), which puts it west of Rockport with water between them.
- **Numbers.** Its section numbers rise by 10,000 (`JOINED`), so a section keeps its letter and no number is taken twice. Its
  scenery override indices have bit 15 set.
- **Tables.** Sections, zones, loading sections, prop shapes, prop hierarchies and roads are appended to Rockport's. No index,
  number or place of Rockport's changes, so races, triggers, speed traps and the career are as they were. Where both games
  have a prop by the same name, Rockport's shape and parts stay.
- **What is kept.** The zones whose centre lies in the free-roam city. The canyons, the test tracks and the prologue's
  district are left out, with every section only they list.
- **The ocean** (`I99`) is added to what every zone of Palmont shows. Few of Carbon's zones list it, and the bottom of this
  game's sky would show there.
- **Collision.** Carbon keeps the packs of all tiles in one section (`Z0`). A pack belongs to the tile whose number is its own
  plus the LOD offset. The collision grid grows west and lists each pack's instances from their own bounds.
- **Weather.** Rockport's cloud and rain maps do not reach Palmont. Its places read them 8,000 m further east.

## Looks

Carbon is always night and has the light of its street lamps in the vertex colours. By day that light is wrong, so on roads,
ground and walls (effects 1 and 3) brightness above 72 keeps 35% of its excess, and every colour keeps half its tint. Effects 4,
5, 25 and 26 have no counterpart by number here and are drawn as plain world surfaces. Water has its waves in the vertex
colours; it gets one dark colour instead.

## The bridge **[built]**

Rockport's highway past the broken bridge ends in the air. The connection starts there, so the way to Palmont is the one players
know as the closed road: over the jump of the broken bridge.

- **Line.** 2,903 m: a left-hand bend of 120 m radius, a straight of 2,200 m, a right-hand bend of 500 m, down from 211 m to
  82 m, onto the north-east corner of Palmont's park road. The first 60 m ease out of the slope of Rockport's road.
- **Section.** The bridge is a section of its own, made in memory: spans of 60 m with six lanes, parapets and piers in
  Carbon's own textures; a collision instance per span with a wall along each parapet; the sea below; and the hillside under
  the park, which Carbon leaves open.
- **Zone.** One zone along the bridge shows what both ends show. Zones within 1,500 m list the bridge's section.
- **Road.** Nodes every 100 m, with the lanes of Rockport's last node, link the two road networks.
- **The landing.** Props in the way are hidden. The ground there is cut finely and pressed to 1 m under the deck, drawn and
  collision alike, and the walls across the road are taken out.
- **The start.** Rockport's collision has a wall, 64 m high and not drawn, across the end of its road. The parts of it on the road
  are taken out as the section is read; the game's files stay as they are.
- **The floor.** A dark plane 12 m under the sea lies below the bridge and all of Palmont. Its zones all list the bridge's
  section for it: without it the sky under the horizon shows through the water, bright orange at night.

## Not done

- No minimap, world map or GPS drawing of Palmont.
- Carbon's emitters, event sequences, track zones, scenery groups and drift or canyon areas are not read. Its props use this
  game's reactions only where the names match.
- No races, police districts or shops in Palmont.
- The far city lights of Carbon's backdrop show by day as well.

## Format differences

Read from the files of one PC install; every record of the city parses with them (`install_tests.rs`).

| Record | This game | Carbon |
| --- | --- | --- |
| `SceneryInstance` | 64 B, fixed-point rotation | 96 B, `f32` rotation; info index at 0x54, an object id at 0x50 |
| Object spawner list | count at its own offset | count at 10; model 28, collision 32, attributes 36, override 40, id 44, flags 48 |
| Shading group | 104 B | 144 B: vertices 0x40, triangles 0x60, first index 0x64, indices 0x7C |
| Vertex data alignment | 128 B | 16 B |
| Vertices with tangents | 60 B, second UV | 52 B, no second UV |
| Effects 5, 25, 26 | - | the normal is stored after the UV |
| Vertex colour | B, G, R, A | R, G, B, A |
| Texture pack | version 5 | version 8: records of variable length with the name last |
