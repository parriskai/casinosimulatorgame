struct VSOutput {
    @builtin(position) position: vec4<f32>,

    @location(0) @interpolate(flat)
    uv_min: vec2<f32>,

    @location(1) @interpolate(flat)
    uv_max: vec2<f32>,

    @location(2)
    coord_uv: vec2<f32>,
};

@group(0) @binding(0)
var atlas_texture: texture_2d<f32>;

@group(0) @binding(1)
var atlas_sampler: sampler;

@vertex
fn vs_main(
    @location(0) position: vec2<f32>,

    @location(1) transform0: vec4<f32>,
    @location(2) transform1: vec4<f32>,
    @location(3) transform2: vec4<f32>,
    @location(4) transform3: vec4<f32>,

    @location(5) uv_min: vec2<f32>,
    @location(6) uv_max: vec2<f32>,
    @location(7) repeat: vec2<f32>,
) -> VSOutput {
    var out: VSOutput;

    let transform = mat4x4<f32>(
        transform0,
        transform1,
        transform2,
        transform3,
    );

    // Convert [-1.0, 1.0] -> [0, 1].
    let base_uv = position / 2.0 + vec2(0.5);

    out.position = transform * vec4(position, 0.0, 1.0);

    out.uv_min = uv_min;
    out.uv_max = uv_max;
    out.coord_uv = base_uv * repeat;

    return out;
}

@fragment
fn fs_main(
    in: VSOutput,
) -> @location(0) vec4<f32> {
    let uv = mix(
        in.uv_min,
        in.uv_max,
        fract(in.coord_uv),
    );

    return textureSample(atlas_texture, atlas_sampler, uv);
}