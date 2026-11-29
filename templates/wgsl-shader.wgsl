struct Globals {
    view_projection: mat4x4f,
    model: mat4x4f,
};

@group(0) @binding(0)
var<uniform> globals: Globals;

struct VertexOutput {
    @builtin(position) position: vec4f,
    @location(0) normal: vec3f,
    @location(1) uv: vec2f,
};

@vertex
fn vs_main(
    @location(0) position: vec3f,
    @location(1) normal: vec3f,
    @location(2) uv: vec2f,
) -> VertexOutput {
    var out: VertexOutput;
    out.position = globals.view_projection * globals.model * vec4f(position, 1.0);
    out.normal = normalize((globals.model * vec4f(normal, 0.0)).xyz);
    out.uv = uv;
    return out;
}

@group(0) @binding(1)
var albedo_texture: texture_2d<f32>;

@group(0) @binding(2)
var linear_sampler: sampler;

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4f {
    let albedo = textureSample(albedo_texture, linear_sampler, in.uv).rgb;
    let light = normalize(vec3f(0.4, 0.8, 0.5));
    let diffuse = max(dot(normalize(in.normal), light), 0.0);
    return vec4f(albedo * (0.2 + 0.8 * diffuse), 1.0);
}
