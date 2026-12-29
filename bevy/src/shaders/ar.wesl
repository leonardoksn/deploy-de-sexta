// Poeira e espuma: cada quadrado é posto pelo número dele e pela hora.

import bevy_pbr::render::mesh_view_bindings::view;
import bevy_pbr::render::view_transformations::{position_world_to_clip, depth_ndc_to_view_z};
@if(DEPTH_PREPASS)
import bevy_pbr::prepass::utils::prepass_depth;

struct Air {
    light_at: array<vec4<f32>, 8>,
    light_color: array<vec4<f32>, 8>,
    torch_at: vec4<f32>,
    torch_axis: vec4<f32>,
    fog: vec4<f32>,
    lights: u32,
    kind: u32,
    time: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> air: Air;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var clouds: texture_3d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var clouds_sampler: sampler;

const DUST = 0u;
const STEAM = 1u;

struct Speck {
    @builtin(position) clip: vec4<f32>,
    @location(0) at: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) age: f32,
    @location(3) seed: f32,
}

fn h(n: f32) -> f32 {
    return fract(sin(n * 127.1) * 43758.5453);
}

fn wrapped(a: vec3<f32>, b: vec3<f32>) -> vec3<f32> {
    return a - b * floor(a / b);
}

@vertex
fn vertex(@location(0) corner: vec3<f32>, @location(5) own: vec4<f32>) -> Speck {
    let i = corner.z;
    let t = air.time;
    let eye = view.world_position;
    let seed = h(i + 0.5);
    var age = 0.0;
    var at: vec3<f32>;
    var size: f32;
    if air.kind == STEAM {
        at = own.xyz;
        size = own.w;
        age = clamp((own.w - 0.07) / 0.42, 0.0, 1.0);
    } else {
        // Uma caixa em volta de quem olha: o que sai por um lado entra pelo outro.
        let box = vec3(7.0, 2.8, 7.0);
        var place = vec3(h(i), h(i + 311.0), h(i + 617.0)) * box;
        place += vec3(
            sin(t * 0.31 + i) * 0.35 + t * 0.05,
            sin(t * 0.23 + i * 1.7) * 0.2 - t * 0.025,
            cos(t * 0.27 + i * 2.3) * 0.35,
        );
        at = eye + wrapped(place - eye, box) - box * 0.5;
        size = 0.0022 + 0.004 * h(i + 41.0) * h(i + 43.0);
    }
    let turned = corner.xy;
    var out: Speck;
    out.at = at + (view.world_from_view[0].xyz * turned.x + view.world_from_view[1].xyz * turned.y) * size;
    out.clip = position_world_to_clip(out.at);
    out.uv = corner.xy;
    out.age = age;
    out.seed = seed;
    return out;
}

fn falloff(d: f32, reach: f32, decay: f32) -> f32 {
    let part = d / reach;
    let edge = max(1.0 - part * part * part * part, 0.0);
    return edge * edge * pow(d, -decay);
}

/// A luz que chega a um ponto do ar, nas unidades do jogo.
fn light_at(at: vec3<f32>) -> vec3<f32> {
    var light = vec3(0.0);
    for (var i = 0u; i < air.lights; i++) {
        let d = distance(air.light_at[i].xyz, at);
        light += air.light_color[i].rgb * falloff(max(d, 0.35), air.light_at[i].w, air.light_color[i].a);
    }
    let gap = at - air.torch_at.xyz;
    let d = max(length(gap), 0.05);
    let edge = smoothstep(air.torch_axis.w, mix(air.torch_axis.w, 1.0, 0.6), dot(gap / d, air.torch_axis.xyz));
    return light + vec3(1.0, 0.76, 0.44) * air.torch_at.w * edge * 1.6 / (1.0 + d * d * 0.35);
}

@fragment
fn fragment(in: Speck) -> @location(0) vec4<f32> {
    // Macia contra o que é sólido.
    var gap = 1.0;
    @if(DEPTH_PREPASS)
    {
        gap = depth_ndc_to_view_z(in.clip.z) - depth_ndc_to_view_z(prepass_depth(in.clip, 0u));
    }
    let round_ = max(1.0 - dot(in.uv, in.uv), 0.0);
    let away = distance(in.at, view.world_position);
    let light = light_at(in.at);
    if air.kind == DUST {
        let near = smoothstep(0.6, 1.3, away) * (1.0 - smoothstep(2.6, 3.5, away));
        let strong = round_ * round_ * near * (0.45 + 0.55 * sin(air.time * (0.6 + in.seed) + in.seed * 40.0));
        return vec4(min(light * 0.10, vec3(0.5)), max(strong, 0.0) * step(0.0, gap));
    }
    let puff = textureSample(clouds, clouds_sampler, vec3(in.uv * 0.22 + in.seed * 7.0, in.seed + in.age * 0.2)).r;
    let alpha = round_ * smoothstep(0.1, 0.7, puff + round_ * 0.4) * (1.0 - in.age * in.age * in.age) * smoothstep(0.0, 0.25, gap);
    return vec4(vec3(0.03) + light * 0.30, alpha * 0.75);
}
