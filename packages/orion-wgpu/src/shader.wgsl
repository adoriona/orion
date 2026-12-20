struct Globals {
    viewport: vec2<f32>,
    atlas: vec2<f32>,
};

@group(0) @binding(0) var<uniform> globals: Globals;
@group(0) @binding(1) var atlas_tex: texture_2d<f32>;
@group(0) @binding(2) var atlas_sampler: sampler;

struct Instance {
    @location(0) rect: vec4<f32>,
    @location(1) uv: vec4<f32>,
    @location(2) color: vec4<f32>,
    @location(3) border_color: vec4<f32>,
    // x: radius, y: border width, z: 1 for glyphs
    @location(4) params: vec4<f32>,
    @location(5) clip: vec4<f32>,
};

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) local: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
    @location(3) border_color: vec4<f32>,
    @location(4) params: vec4<f32>,
    @location(5) size: vec2<f32>,
    @location(6) @interpolate(flat) clip: vec4<f32>,
};

@vertex
fn vs(@builtin(vertex_index) vi: u32, inst: Instance) -> VsOut {
    var corners = array<vec2<f32>, 6>(
        vec2(0.0, 0.0), vec2(1.0, 0.0), vec2(0.0, 1.0),
        vec2(0.0, 1.0), vec2(1.0, 0.0), vec2(1.0, 1.0),
    );
    let c = corners[vi];
    let p = inst.rect.xy + c * inst.rect.zw;
    var out: VsOut;
    out.pos = vec4(p.x / globals.viewport.x * 2.0 - 1.0, 1.0 - p.y / globals.viewport.y * 2.0, 0.0, 1.0);
    out.local = c * inst.rect.zw;
    out.size = inst.rect.zw;
    out.uv = (inst.uv.xy + c * inst.uv.zw) / globals.atlas;
    out.color = inst.color;
    out.border_color = inst.border_color;
    out.params = inst.params;
    out.clip = inst.clip;
    return out;
}

fn rounded_box(p: vec2<f32>, half: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - half + vec2(r);
    return length(max(q, vec2(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

@fragment
fn fs(in: VsOut) -> @location(0) vec4<f32> {
    let p = in.pos.xy;
    if p.x < in.clip.x || p.y < in.clip.y || p.x >= in.clip.x + in.clip.z || p.y >= in.clip.y + in.clip.w {
        discard;
    }
    if in.params.z > 0.5 {
        let a = textureSampleLevel(atlas_tex, atlas_sampler, in.uv, 0.0).r * in.color.a;
        return vec4(in.color.rgb * a, a);
    }
    let half = in.size * 0.5;
    let r = min(in.params.x, min(half.x, half.y));
    let d = rounded_box(in.local - half, half, r);
    let outer = clamp(0.5 - d, 0.0, 1.0);
    var inner = outer;
    if in.params.y > 0.0 {
        inner = clamp(0.5 - (d + in.params.y), 0.0, 1.0);
    }
    let ring = outer - inner;
    let rgb = in.color.rgb * in.color.a * inner + in.border_color.rgb * in.border_color.a * ring;
    return vec4(rgb, in.color.a * inner + in.border_color.a * ring);
}
