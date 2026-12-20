# Night Lighting V3

These enhancements run in the native renderer. The game reads the lamp geometry and
rain textures from the installed game. The F8 lighting panel has three controls under
**Night Lighting V3**, enabled by default in the game.

## Streetlamp flares, rain and haze

The visible light follows the triangles of each recognized lens. Only the spotlight
that illuminates the road uses the downward offset for shadow clearance. The glass
alignment remains in effect when the optional flares are off.

An upright streak follows the projected light. A faint internal reflection moves
across the opposite side of the image. Both fade at the edge of the view and sample
depth at the source so a wall can hide the entire effect. The camera effects stay
out of reflection captures.

Nearby powered lamps tint falling rain. The extra mist stays within 3.5 metres of
downward lights and fades with distance. Local scattering fades near the camera so
passing a lamp does not brighten the whole view. The fog strength control still sets
the overall gain.

## Headlight flares and tail glow

Working headlights get directional glare that fades with distance and viewing angle.
Tail lights get a red halo. Glossy paint picks up compact highlights from local lights.

## Road drainage and puddles

With enhanced wet surfaces enabled, water collects in uneven patches along wheel
paths and road edges. Wet asphalt stretches lamp reflections toward the viewer.
Deeper pools hold sharper highlights and drain more slowly. This affects rendering
only. Tire physics and the world-space spray approximation remain unchanged.

The thin film between pools can carry a lamp highlight even without a geometry
reflection. Its anisotropic GGX profile follows the projected view direction.
The film smooths the fine grain while larger variations in the road normal break
up the highlight. Its strength follows the wet light setting, lamp colour, shadow
visibility and distance. Both the screen and hardware ray paths use the same
local light pass. No additional rays, light lists or frame history are required.
