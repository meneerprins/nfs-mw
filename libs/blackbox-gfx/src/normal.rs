//! Tangent-space lit scenery material inputs, independent of game effect indices.

use crate::TextureHandle;

/// Arithmetic used by a tangent-space surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum NormalModel {
    #[default]
    Bump,
    /// Doubled highlights, projected reflection masked by texture and vertex alpha.
    Reflective,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NormalMaterialDesc {
    pub model: NormalModel,
    pub diffuse: TextureHandle,
    pub normal: TextureHandle,
    pub specular: TextureHandle,
    /// Optional perceptual roughness for enhanced direct highlights.
    pub roughness: Option<f32>,
    /// Explicit projected texture, or the live projected scene for reflective materials.
    /// Without either source the backend binds black, never an unrelated environment cube.
    pub reflection: Option<TextureHandle>,
    /// Shared UV translation for all three texture samples.
    pub uv_offset: [f32; 2],
    /// What the surface is, for the optional road surface detail and road paint (`RenderExperiments::road_detail`,
    /// `RenderExperiments::road_paint`). [`RoadSurface::Other`] keeps the material as authored with both on.
    pub surface: RoadSurface,
}

/// A road material the caller identified, for the enhanced road surface options. The backend only uses it while
/// those options are on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RoadSurface {
    /// Not a road surface: no detail layer, no paint response.
    #[default]
    Other,
    /// Plain asphalt: the close-range detail layer.
    Asphalt,
    /// Asphalt with painted lines in its diffuse (edge and centre lines, crosswalk bars): the detail layer on the
    /// asphalt and the paint response where the diffuse shows paint.
    Marking,
    /// A road strip whose diffuse alpha is its paint coverage (0 asphalt, 1 paint) instead of a reflection mask: the
    /// backend reads the paint there and puts a stand-in reflection mask in its place, whatever the options.
    MaskedMarking,
}

impl RoadSurface {
    /// The value the backend's material data carries: 0 other, 1 asphalt, 2 painted asphalt, 3 painted asphalt with a
    /// paint mask in the diffuse alpha.
    pub fn code(self) -> f32 {
        match self {
            Self::Other => 0.0,
            Self::Asphalt => 1.0,
            Self::Marking => 2.0,
            Self::MaskedMarking => 3.0,
        }
    }
}

/// The tiling detail texture of the road surface detail (`RenderBackend::set_surface_detail`): a zero-mean
/// (high-passed) height and roughness field of `size` x `size` texels that repeats across its edges.
#[derive(Debug, Clone, PartialEq)]
pub struct SurfaceDetail {
    pub size: u32,
    /// One byte per texel, rows top to bottom; 128 is the mean height.
    pub height: Vec<u8>,
    /// One byte per texel; 128 is the mean roughness.
    pub roughness: Vec<u8>,
    /// Surface slope (rise over run) of one height step across one texel.
    pub slope_per_step: f32,
    /// Perceptual roughness of one roughness step.
    pub roughness_per_step: f32,
}
