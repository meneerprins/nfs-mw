# Road surface detail, road variation and road paint

Independent enhancement of the native renderer; not original-game parity. Three F8 options on the Materials tab, all
off by default and saved with the appearance lighting: **Asphalt detail**, **Road variation** and **Road paint
material**. With all off, no new shader arithmetic runs and every pixel is as before. The original road textures keep
their colour, cracks, patches and markings; the options only add to them.

## Measured inputs

**[verified]** on the stock `TRACKS/STREAML2RA.BUN` of an unmodded install (all map tiles, first scenery LOD, normal-
mapped groups of effect 1 and 3), with a private diagnostic that is not part of the repository.

- **Strip mapping.** On the lane strips (`TRNS_ALL_LA_PAVEMENT*_Y`, `LB_PAVEMENT*_N`, `LB_PAVEMENT*_W`,
  `LZ_PAVEMENT*_W`, `LZ_PAVEMENT*_Y`) one unit of the texture's u spans **4.00 m across the road** (median and
  quartiles 4.00 m of the per-triangle UV Jacobian; 5th-95th percentile 3.7-4.8 m) and one unit of v **40 m along
  it**. Strip vertices sit on whole values of u (median share 100 %), and a group covers one or two units of u. So u
  runs edge to edge across exactly one 4 m lane, and the 128 texels across a strip are 3.1 cm each (1024 along, 3.9
  cm each). The exceptions are the wide intersection strips (`LW_PAVEMENT*_I`, about 10 m per unit and fractional
  edges) and the crosswalks (`LZ_PAVEMENT*_P`, 4 m across but 16-32 m along).
- **Paint colour.** In the display-encoded diffuse of the marking strips the darkest channel of asphalt stays below
  0.33 (99.9th percentile 0.32); white paint reaches 0.45-0.68. Yellow paint has red and green 0.2-0.4 above blue,
  asphalt at most 0.06 (99th percentile of the plain strips). Paint is not in a separate texture: it is painted into
  the strip, in fixed texel columns (2-4 of 128 for the edge and centre lines) or bars (crosswalks).
- **Reflectivity mask.** The diffuse alpha (the authored reflection mask) of paint averages 0.3-0.5, like or above
  the asphalt around it (0.2-0.25), so wet paint takes part in the wet road response.

## Which materials

Only normal-mapped world materials (`Shading::WorldNormal`) with an identified diffuse texture take part. The game
classifies each group by the **diffuse identifier its solid names** (`scenes/world/materials/road_surface.rs`), so a
texture mod that replaces the picture under the same identifier keeps the classification:

| Class | Diffuse textures |
|---|---|
| Asphalt | `TRNS_ALL_LAB_PAVEMENT*_`, `LB_PAVEMENT*_N`, `LW_PAVEMENT*_I` |
| Marking (asphalt with paint) | `TRNS_ALL_LB_PAVEMENT*_W`, `LZ_PAVEMENT*_W`, `LA_PAVEMENT*_Y`, `LZ_PAVEMENT*_Y` (hazard stripes), `LZ_PAVEMENT*_P` (crosswalks) |

Sidewalks, the grass-to-pavement transitions (`TRNS_GRASSA_LC_PAVEMENT`), concrete, the prelit fallback and every
other material are left as they are. The renderer receives the class as `NormalMaterialDesc::surface`
(`RoadSurface`) and uses it only while an option is on.

## Asphalt detail

A world-space detail field adds close-range relief and roughness variation to both classes:

- **Field.** A 512 x 512 tiling field (`assets/road/asphalt-detail.png`): the height and roughness of Poly Haven's
  CC0 "Asphalt 03", high-passed so nothing broader than about 4 cm remains (provenance and bake in that folder's
  README). The renderer derives slopes from the height (central differences across the wrapping edges) into a
  mipmapped signed RGBA8 texture: slope x and y, roughness offset, height. Zero is the mean, so the field is high-pass
  by construction and the texture of a renderer that was never given a field is flat.
- **Mapping.** World x and y divided by the **tile size** (default 1 m, 0.25-4 m; the source covers 2.05 m). The
  field does not follow the strips' UV: one field covers every lane, strip seam and texture family alike.
- **Hex tiling.** A triangular lattice of 2.5 points per tile repeat. Each point turns the field by its own random
  angle and shifts it by a random offset; the three points around a pixel each read the field (three filtered reads
  with the pixel's turned derivatives) and the turned slopes turn back. Their barycentric weights, cubed and
  normalised, blend the zero-mean reads divided by the weights' length (variance-preserving), so neither the repeat
  nor the cell seams show and the blend does not flatten the relief.
- **Normal.** The world slope tilts the tangent-space normal along the surface (its components along the tangent and
  binormal), scaled by **strength** and the fades. Strength 1 is the field as stored; its 4 mm texels keep an RMS
  slope of 0.083, where the photographed surface has 0.149 at 2 mm and 0.206 at 1 mm, so the default is 1.5 (0-3). The authored normal map, its parallax relief and
  the colour are unchanged. With parallax relief on, the field's lookup moves by the same world distance the
  relief moved the authored textures.
- **Roughness.** The field's roughness offset is added to the material roughness, clamped to 0.3-1. It shows only
  with Roughness-based world highlights.
- **Fades.** The detail fades to nothing (1) between 4 and 24 detail texels per pixel (area footprint; anisotropic
  filtering already covers a pixel's long axis), (2) between half and all of the **fade distance** (default 30 m,
  5-120 m), and (3) on geometry steeper than about 18-37 degrees, where a top-down projection would stretch. The
  slope variance finer than a texel (0.206^2 - 0.083^2 = 0.0356 at strength 1) always widens the highlight's GGX
  alpha squared, and as the field fades its own mean squared slope (0.0069) is added too, so the average gloss stays
  the same. The existing World highlight anti-aliasing sees the detailed normal and widens
  highlights where it varies within a pixel. The mipmaps average slopes, so distant relief also flattens in the
  texture itself.

## Road variation

Every lane drawn with the same strip diffuse looks the same, and each strip repeats every 40 m along the road; a
texture cannot change that, so the shader adds world-anchored, low-frequency, zero-mean changes to road materials
(both classes). Value noise (the wet surfaces' lattice hash with smooth interpolation, no texture) at the **size**
L (default 40 m, 10-120 m), scaled by **strength** s (default 0.75, 0-2; 0 is off):

- **Tone.** Octaves of L, L/3 and L/9 about their mean (standard deviation about 0.13) scale the asphalt colour by
  1 + 0.5 s tone; a field at 0.7 L shifts it warm or cool by ±0.12 s in red and blue (about ±2.5 %).
- **Grime.** smoothstep(0.6, 0.8, noise(L/4)) less its mean 0.203 darkens patches by up to 20 % and lifts the rest
  by 5 %, so the average stays.
- **Gloss.** A field at L/3 and the grime move roughness by s (0.12 gloss + 0.08 grime) and scale the specular
  texture (the highlight and wet reflection mask) by 1 - s (1.2 gloss + 0.5 grime), clamped to 0.3-1.7. With
  Asphalt detail on, a field at L/5 scales the detail strength by 0.3-1.7.
- **Paint wear.** On paint (the mask above, read before any variation, on Marking materials with or without the paint
  option) a field at L/6 makes stretches crisper (up to 8 % brighter) or worn: worn paint moves up to 60 % of the way
  to a dark grey of 0.36 times its own luminance (the asphalt under it), in 0.35 m spots, and gets rougher.
- **Wheel paths** (on by default). Only where the UV Jacobian says one unit of u is 4 m (±0.3 m, fading out by
  0.6 m): the lane strips of "Measured inputs". Two bands at u 0.27 and 0.73 of the lane are polished (5 % lighter,
  roughness -0.08) and the lane centre darker by 4 % (oil), varying along the road with a field at L/2. The bands fade
  once a pixel covers more than 2-8 % of the lane.

Octaves fade once a pixel covers a tenth to a quarter of their size, so distant roads do not shimmer. The changes are
balanced over many patches; one view sees only a few of the largest, so its average can move. Measured with the
procedural CC0 road set at the three reference views, strength 1: mean luma -1.2 %, +4.6 % and +7.0 %; a synthetic
200 m road in the GPU test stays within 3 %. The default of 0.75 keeps the patches readable and the wheel paths
subtle (strength 2 makes the wheel paths obvious).

## Paint mask channel

A replacement road texture can say exactly where its paint is, so that the paint response does not depend on paint
being bright and clean. This is the contract for texture authors.

- **Where.** The **alpha channel of the replacement diffuse** of a road strip. The diffuse is the only map unique to a
  strip: its normal map (slot 1) and specular map (slot 3) are shared with other strips of the same family (for
  example TRNS_ALL_LA_PAVEMENTB_Y 961C1AEF and TRNS_ALL_LB_PAVEMENTB_W 28D1CBEE share normal 21C5161C and specular
  10F7A61E), so a mask there would paint every strip that shares them. Specular alpha and normal alpha (the parallax
  height) are therefore not used.
- **How it is declared.** On the [[texture]] entry of a replacement set (docs/modding/api-replace.md) that
  replaces the strip's diffuse: lpha = "paint". The default, lpha = "authored", keeps the stock meaning. Only
  the entry that wins a conflict for the target counts.
- **Encoding.** 0-255 (0-1) linear coverage, not gamma-encoded: 0 asphalt, 255 full paint, values between for
  antialiased edges and partly worn paint. Use straight (not premultiplied) filtering for the mip chain. The file
  needs an alpha channel: BC2, BC3 or RGBA8 DDS or an RGBA PNG (ormat = "auto" keeps it, "bc3" forces it);
  BC1 has none and reads as full paint everywhere, so do not declare BC1.
- **What it replaces.** In the stock strips the diffuse alpha is the authored reflection mask. A declared texture no
  longer has one: the shader uses 0.25 on asphalt and 0.45 on paint (the stock strips' averages, mixed by the mask)
  wherever it reads that mask (the original projected reflection, the wet surfaces and the output alpha). This holds
  whenever the texture is drawn on a road material, with the F8 road options on or off, because the alpha is no
  longer a reflection mask.
- **What uses it.** Road paint material, paint wear and the dirt and crack response on paint read the mask instead of
  the colour test, on any road material (asphalt or marking class). The colour is free: paint may be grey, dirty or
  faded.
- **Fallback.** Without lpha = "paint" (the stock install, the AI-enhanced set B, every other texture mod) nothing
  changes: alpha is the reflection mask and paint is found by colour (below).
- **Oil and tar.** No channel; they come from shading heuristics (Material response). A later contract revision may add
  one; until then, leave oil and tar in the colour.

The class of a material is decided when the material is made; a replacement set switched in the menus with the world
open applies to newly streamed sections.

## Road paint

On Marking materials a paint coverage is derived per pixel from the diffuse: `max(white, yellow)` with
`white = smoothstep(0.34, 0.44, min(r, g, b))` and
`yellow = smoothstep(0.10, 0.18, min(r, g) - b) * smoothstep(0.30, 0.40, max(r, g))`, thresholds from the measured
colours above. On paint:

- **No aggregate.** The asphalt detail is scaled by `1 - paint`.
- **Smoother.** Roughness moves towards 0.70 (never rougher than the material).
- **Wet.** In the enhanced wet surfaces, paint holds a continuous film: the wet sheen moves 70 % of the way to 1
  (sharper, brighter highlights and reflections), and water darkens paint at most to 92 % instead of the asphalt's
  58-72 %, as paint is not porous.
- **Retroreflection.** Road paint carries glass beads that return light towards its source. EN 1436 gives the
  coefficient of retroreflected luminance of dry white markings as about 0.15-0.3 cd m^-2 lx^-1, which equals a
  white diffuse surface lit head-on and is many times what a diffuse surface lit at a headlight's grazing angle
  gives. Each local light adds `colour * cone * falloff * shadow * lobe` to the paint, without the cosine of diffuse
  light, where `lobe = exp(-(1 - L.V) / (1 - cos 4 degrees))`: only a light seen from near its own direction (the
  car's own headlights) contributes. The sum is scaled by **retroreflection** (default 1, 0-3) and by
  `mix(1, 0.35, dampness)` (water floods the beads), compressed like the other local light terms, and multiplied by
  twice the paint colour and coverage. Lights are walked again only on paint pixels.

## Off state and cost

- All options off: the lighting uniform's three new rows are zero, `shade` skips every new branch on a uniform value,
  and the detail texture is bound but not read. Material classification is computed on the CPU in every case.
- Detail on: three filtered texture reads and three sine/cosine pairs per road pixel; paint on: one extra walk of
  the local light list on paint pixels only. Measured at 3840 x 2160 native on an RTX 5070 Ti (Vulkan, hardware RT
  on, a bumper view with road over half the frame, 20 s each): frame time p50 by day 11.10-11.15 ms off, 11.34 ms
  detail, 11.45 ms both; at night 11.31-12.09 ms off, 11.61 ms detail, 11.45 ms paint, 11.59 ms both. That is at most
  about 0.3 ms, within the spread of repeated off runs. Memory: 1.4 MiB for the detail texture and its mips.
- The detail texture is one more sampled texture of the normal material group (binding 16). The ordinary pipelines
  stay within the 17 per stage the renderer asks for; the Vulkan wet-road RT pass, which adds its scene's two
  textures, asks for 18, and hardware RT stays off on an adapter that has fewer.

## Limits

- The detail is one field for all asphalt: it does not follow the age, patching or wear the strips paint.
- The paint mask comes from colour, so a texture mod with very different paint colours needs other thresholds.
  Replaced pictures of the 2012 content mod keep paint and asphalt brightness close to the stock strips.
- Retroreflection uses the local light list (headlights and lamps that the renderer turns into local lights) and
  is a one-bounce estimate; it is not a measured bead distribution, and the observation angle of a chase camera is
  larger than a driver's.
- Not drawn in reflections, RT hit shading or the prelit fallback.
