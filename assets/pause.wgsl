
struct Settings {
    texel_size: vec2<f32>,

    blur_radius: f32,
    blur_sigma: f32,

    vignette_strength: f32,
    chromatic_aberration: f32,
    brightness: f32,

    _padding: f32,
};

@group(0) @binding(0)
var source: texture_2d<f32>;

@group(0) @binding(1)
var source_sampler: sampler;

@group(0) @binding(2)
var<uniform> settings: Settings;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(
    @builtin(vertex_index) index: u32
) -> VertexOutput {
    let positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 3.0, -1.0),
        vec2<f32>(-1.0,  3.0)
    );

    var out: VertexOutput;

    let pos = positions[index];

    out.position = vec4<f32>(pos, 0.0, 1.0);

    out.uv = vec2<f32>(
        pos.x * 0.5 + 0.5,
        0.5 - pos.y * 0.5
    );

    return out;
}

fn gaussian_weight(x: f32, sigma: f32) -> f32 {
    return exp(
        -(x * x) / (2.0 * sigma * sigma)
    );
}

fn blur_pixel(
    uv: vec2<f32>,
    direction: vec2<f32>
) -> vec4<f32> {
    let sigma = max(settings.blur_sigma, 0.001);

    let radius = i32(clamp(
        ceil(settings.blur_radius),
        0.0,
        16.0
    ));

    var result = vec4<f32>(0.0);
    var weight_sum = 0.0;

    for (var i = -radius; i <= radius; i++) {
        let offset = f32(i);

        let weight = gaussian_weight(offset, sigma);

        let sample_uv =
            uv + direction * settings.texel_size * offset;

        result += textureSample(
            source,
            source_sampler,
            sample_uv
        ) * weight;

        weight_sum += weight;
    }

    return result / weight_sum;
}

@fragment
fn fs_blur_horizontal(
    in: VertexOutput
) -> @location(0) vec4<f32> {
    let distance = length(in.uv * 2.0 - 1.0);
    return blur_pixel(
        in.uv,
        vec2<f32>(smoothstep(0.2, 1.414, distance)*1.5 + 0.5, 0.0)
    );
}

@fragment
fn fs_blur_vertical(
    in: VertexOutput
) -> @location(0) vec4<f32> {
    let distance = length(in.uv * 2.0 - 1.0);
    return blur_pixel(
        in.uv,
        vec2<f32>(0.0, smoothstep(0.2, 1.414, distance)*1.5 + 0.5)
    );
}


@fragment
fn fs_composite(
    in: VertexOutput
) -> @location(0) vec4<f32> {
    let uv = in.uv;
    let centered = uv * 2.0 - 1.0;

    // Chromatic aberration
    let offset = centered
        * settings.chromatic_aberration
        * settings.texel_size;

    let r = textureSample(
        source,
        source_sampler,
        uv + offset * 0.5
    ).r;

    let g = textureSample(
        source,
        source_sampler,
        uv
    ).g;

    let b = textureSample(
        source,
        source_sampler,
        uv + offset.yx
    ).b;

    var color = vec3<f32>(r, g, b);

    // Vignette
    let dist = length(centered);

    let vignette = 1.0
        - settings.vignette_strength
        * smoothstep(0.4, 1.414, dist);

    color *= vignette;

    // Brightness
    color *= settings.brightness;

    return vec4<f32>(color, 1.0);
}


// ============================================================
// Blit
// ============================================================

@fragment
fn fs_blit(
    in: VertexOutput
) -> @location(0) vec4<f32> {
    return textureSample(
        source,
        source_sampler,
        in.uv
    );
}
