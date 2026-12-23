// The surface output of `contact_prepass.wgsl` with the texture colour and the roughness of the material class, which
// DLSS Ray Reconstruction uses to tell texture detail from noise.
override roughness: f32 = 1.0;
struct Surface { @location(0) normal: vec4<f32>, @location(1) material: vec4<f32> };
fn surface(normal: vec4<f32>, uv: vec2<f32>) -> Surface {
    return Surface(normal, vec4<f32>(textureSampleBias(image, image_sampler, uv, camera.bias.x).rgb, roughness));
}
