const ALL_SIDES: u32 = 15u;
const TURNED: f32 = 1.0;
const TURNED_JOINED: f32 = 2.0;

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
    // x: radius, y: border sides to draw, z: 1 for glyphs, 2 for images,
    // w: 1 for turned boxes, 2 for turned pieces that touch the next one
    @location(4) params: vec4<f32>,
    @location(5) clip: vec4<f32>,
    @location(6) linear: vec4<f32>,
    @location(7) offset: vec4<f32>,
    @location(8) screen_clip: vec4<f32>,
};

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) local: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) @interpolate(flat) color: vec4<f32>,
    @location(3) @interpolate(flat) border_color: vec4<f32>,
    @location(4) @interpolate(flat) params: vec4<f32>,
    @location(5) @interpolate(flat) size: vec2<f32>,
    @location(6) @interpolate(flat) clip: vec4<f32>,
    @location(7) @interpolate(flat) uv_bounds: vec4<f32>,
    @location(8) @interpolate(flat) widths: vec4<f32>,
    // Where it is before it turns.
    @location(9) at: vec2<f32>,
    @location(10) @interpolate(flat) screen_clip: vec4<f32>,
    // Of a picture, along each side of a screen pixel.
    @location(11) @interpolate(flat) texels: vec2<f32>,
};

@vertex
fn vs(@builtin(vertex_index) vi: u32, inst: Instance) -> VsOut {
    var corners = array<vec2<f32>, 6>(
        vec2(0.0, 0.0), vec2(1.0, 0.0), vec2(0.0, 1.0),
        vec2(0.0, 1.0), vec2(1.0, 0.0), vec2(1.0, 1.0),
    );
    let c = corners[vi];
    // A pixel more around a turned box holds its smooth edge.
    let grow = select(0.0, 1.0, inst.params.w == TURNED);
    let size = inst.rect.zw;
    let local = c * size + (c * 2.0 - 1.0) * grow;
    let at = inst.rect.xy + local;
    let turned = mat2x2(inst.linear.xy, inst.linear.zw) * at + inst.offset.xy;
    let p = select(at, turned, inst.params.w > 0.5);
    var out: VsOut;
    out.pos = vec4(p.x / globals.viewport.x * 2.0 - 1.0, 1.0 - p.y / globals.viewport.y * 2.0, 0.0, 1.0);
    out.local = local;
    out.size = size;
    out.at = at;
    out.screen_clip = inst.screen_clip;
    out.uv = (inst.uv.xy + local / max(size, vec2(1e-6)) * inst.uv.zw) / globals.atlas;
    out.color = inst.color;
    out.border_color = inst.border_color;
    out.params = inst.params;
    out.clip = inst.clip;
    // Pictures stop at their last texel; glyphs reach the empty one around them.
    let inset = select(-0.5, 0.5, inst.params.z > 1.5);
    out.uv_bounds = vec4(inst.uv.xy + vec2(inset), inst.uv.xy + inst.uv.zw - vec2(inset)) / globals.atlas.xyxy;
    out.widths = inst.uv;
    let stretch = select(vec2(1.0), vec2(length(inst.linear.xy), length(inst.linear.zw)), inst.params.w > 0.5);
    out.texels = inst.uv.zw / max(size * stretch, vec2(1e-6));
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

fn inside(p: vec2<f32>, rect: vec4<f32>) -> bool {
    return p.x >= rect.x && p.y >= rect.y && p.x < rect.x + rect.z && p.y < rect.y + rect.w;
}

// Far from the corners and borders of a box, where only its fill shows: most of its pixels.
fn deep_inside(in: VsOut) -> bool {
    let borders = max(max(in.widths.x, in.widths.y), max(in.widths.z, in.widths.w));
    let rim = max(in.params.x, borders) + 1.0;
    return all(min(in.local, in.size - in.local) > vec2(rim));
}

// How much of a pixel of a turned box its clip leaves.
fn clip_cover(p: vec2<f32>, clip: vec4<f32>) -> f32 {
    let room = min(p - clip.xy, clip.xy + clip.zw - p) + 0.5;
    return clamp(room.x, 0.0, 1.0) * clamp(room.y, 0.0, 1.0);
}

@fragment
fn fs(in: VsOut) -> @location(0) vec4<f32> {
    let turned = in.params.w > 0.5;
    if !inside(in.pos.xy, select(in.clip, in.screen_clip, turned)) {
        discard;
    }
    let cover = select(1.0, clip_cover(in.at, in.clip), turned);
    return paint(in) * cover;
}

// Each texel is a flat square, and only the pixel its edge crosses mixes two: the linear sampler
// moves to the middle of the texel, except half a pixel around its edges.
fn flat_texel(uv: vec2<f32>, texels: vec2<f32>) -> vec2<f32> {
    let atlas = vec2<f32>(textureDimensions(image_tex));
    let at = uv * atlas;
    let edge = floor(at + 0.5);
    return (edge + clamp((at - edge) / texels, vec2(-0.5), vec2(0.5))) / atlas;
}

fn paint(in: VsOut) -> vec4<f32> {
    if in.params.z > 1.5 {
        let half = in.size * 0.5;
        let r = min(in.params.x, min(half.x, half.y));
        let edge = clamp(0.5 - rounded_box(in.local - half, half, r), 0.0, 1.0);
        let mask = select(edge, 1.0, in.params.w == TURNED_JOINED);
        let at = select(in.uv, flat_texel(in.uv, in.texels), in.params.z > 2.5);
        let uv = clamp(at, in.uv_bounds.xy, in.uv_bounds.zw);
        return textureSampleLevel(image_tex, image_sampler, uv, 0.0) * vec4(in.color.rgb, 1.0) * (in.color.a * mask);
    }
    if in.params.z > 0.5 {
        let a = textureSampleLevel(atlas_tex, atlas_sampler, clamp(in.uv, in.uv_bounds.xy, in.uv_bounds.zw), 0.0).r * in.color.a;
        return vec4(in.color.rgb * a, a);
    }
    if deep_inside(in) {
        return vec4(in.color.rgb * in.color.a, in.color.a);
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
