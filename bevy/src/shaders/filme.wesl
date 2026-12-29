// O último passo da imagem, já em cores de tela: o vermelho do perigo e o grão.

import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

struct Film {
    danger: f32,
    time: f32,
    lit: f32,
    grain: f32,
}

@group(0) @binding(0) var screen: texture_2d<f32>;
@group(0) @binding(1) var smooth_sampler: sampler;
@group(0) @binding(2) var<uniform> film: Film;

fn hash(at: vec3<f32>) -> f32 {
    var p = fract(at * vec3(0.1031, 0.1030, 0.0973));
    p += dot(p, p.yzx + 33.33);
    return fract((p.x + p.y) * p.z);
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let t = film.time;
    var color = textureSampleLevel(screen, smooth_sampler, in.uv, 0.0).rgb;
    let grey = dot(color, vec3(0.2126, 0.7152, 0.0722));
    // Mais nas bordas, e um pouco em tudo.
    let edge = smoothstep(0.28, 0.82, distance(in.uv, vec2(0.5)));
    let red = vec3(grey * 1.35 + 0.012 * edge, grey * 0.62, grey * 0.6);
    color = mix(color, red, film.danger * (0.35 + 0.65 * edge));
    // Grão do tamanho de um pixel de 720 linhas, em qualquer tela.
    let size = vec2<f32>(textureDimensions(screen));
    let cell = floor(in.uv * size * 720.0 / size.y);
    let grain = (hash(vec3(cell, floor(t * 24.0))) - 0.5) * film.grain;
    let bright = sqrt(max(grey, 0.0));
    color += color * grain * 0.16 * (1.0 - 0.6 * bright) + grain * 0.0011;
    return vec4(max(color, vec3(0.0)), 1.0);
}
