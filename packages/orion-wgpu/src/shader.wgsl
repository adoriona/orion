const ALL_SIDES: u32 = 15u;

struct Globals {
    viewport: vec2<f32>,
    atlas: vec2<f32>,
};

@group(0) @binding(0) var<uniform> globals: Globals;
@group(0) @binding(1) var atlas_tex: texture_2d<f32>;
@group(0) @binding(2) var atlas_sampler: sampler;
@group(0) @binding(3) var image_tex: texture_2d<f32>;
@group(0) @binding(4) var image_sampler: sampler;

struct Instance {
    @location(0) rect: vec4<f32>,
    // Border widths for boxes: top, right, bottom, left.
    @location(1) uv: vec4<f32>,
    @location(2) color: vec4<f32>,
    @location(3) border_color: vec4<f32>,
    // x: radius, y: border sides to draw, z: 1 for glyphs, 2 for images
    @location(4) params: vec4<f32>,
    @location(5) clip: vec4<f32>,
};

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) local: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
    @location(3) border_color: vec4<f32>,
    @location(4) @interpolate(flat) params: vec4<f32>,
    @location(5) size: vec2<f32>,
    @location(6) @interpolate(flat) clip: vec4<f32>,
    @location(7) @interpolate(flat) uv_bounds: vec4<f32>,
    @location(8) @interpolate(flat) widths: vec4<f32>,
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
    out.uv_bounds = vec4(inst.uv.xy + vec2(0.5), inst.uv.xy + inst.uv.zw - vec2(0.5)) / globals.atlas.xyxy;
    out.widths = inst.uv;
    return out;
}

fn rounded_box(p: vec2<f32>, half: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - half + vec2(r);
    return length(max(q, vec2(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

// Distance to an ellipse centred on the origin; exact when both radii are equal.
fn ellipse(p: vec2<f32>, r: vec2<f32>) -> f32 {
    let scaled = length(p / r);
    return scaled * (scaled - 1.0) / length(p / (r * r));
}

// Distance to the edge between border and padding; each corner is as round as its widths leave it.
fn inner_edge(p: vec2<f32>, size: vec2<f32>, widths: vec4<f32>, radius: f32) -> f32 {
    let near = vec2(select(widths.y, widths.w, p.x < size.x * 0.5), select(widths.z, widths.x, p.y < size.y * 0.5));
    let edge = near - min(p, size - p);
    let r = vec2(radius) - near;
    if all(r > vec2(0.0)) && all(edge + r > vec2(0.0)) {
        return ellipse(edge + r, r);
    }
    return max(edge.x, edge.y);
}

// Two sides meet on the line from the outer corner to the inner one.
fn draws_side(p: vec2<f32>, size: vec2<f32>, widths: vec4<f32>, sides: u32) -> bool {
    let depths = select(vec4(1e9), vec4(p.y, size.x - p.x, size.y - p.y, p.x) / max(widths, vec4(1e-6)), widths > vec4(0.0));
    let least = min(min(depths.x, depths.y), min(depths.z, depths.w));
    let nearest = select(select(select(3u, 2u, depths.z == least), 1u, depths.y == least), 0u, depths.x == least);
    return ((sides >> nearest) & 1u) == 1u;
}

@fragment
fn fs(in: VsOut) -> @location(0) vec4<f32> {
    let p = in.pos.xy;
    if p.x < in.clip.x || p.y < in.clip.y || p.x >= in.clip.x + in.clip.z || p.y >= in.clip.y + in.clip.w {
        discard;
    }
    if in.params.z > 1.5 {
        let half = in.size * 0.5;
        let r = min(in.params.x, min(half.x, half.y));
        let mask = clamp(0.5 - rounded_box(in.local - half, half, r), 0.0, 1.0);
        let uv = clamp(in.uv, in.uv_bounds.xy, in.uv_bounds.zw);
        return textureSampleLevel(image_tex, image_sampler, uv, 0.0) * vec4(in.color.rgb, 1.0) * (in.color.a * mask);
    }
    if in.params.z > 0.5 {
        let a = textureSampleLevel(atlas_tex, atlas_sampler, in.uv, 0.0).r * in.color.a;
        return vec4(in.color.rgb * a, a);
    }
    let half = in.size * 0.5;
    let r = min(in.params.x, min(half.x, half.y));
    let d = rounded_box(in.local - half, half, r);
    let outer = clamp(0.5 - d, 0.0, 1.0);
    var edge = 0.0;
    if any(in.widths > vec4(0.0)) {
        let sides = u32(in.params.y);
        if sides == ALL_SIDES || draws_side(in.local, in.size, in.widths, sides) {
            let inner = clamp(0.5 - inner_edge(in.local, in.size, in.widths, r), 0.0, 1.0);
            edge = in.border_color.a * max(outer - inner, 0.0);
        }
    }
    let fill = in.color.a * outer * (1.0 - edge);
    return vec4(in.color.rgb * fill + in.border_color.rgb * edge, fill + edge);
}
