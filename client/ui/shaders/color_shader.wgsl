struct CameraUniform {
    ortho: mat4x4<f32>,
};
@group(0) @binding(0)
var<uniform> camera: CameraUniform;

struct GpuColor4 {
    stops: array<vec4<f32>, 16>,
    locations: array<f32, 16>,
    n_stops: u32,
    tag: u32,
    _pad: array<u32, 2>
};

@group(1) @binding(0)
var<storage, read> colors: array<GpuColor4>;

struct VertexIn {
    @location(0) uv: vec2<f32>, // unit quad corner, 0..1
};

struct InstanceIn {
    @location(1) position: vec2<f32>,
    @location(2) size: vec2<f32>,
    @location(3) corners: vec4<f32>, //TL, TR, BR, BL
    @location(4) fill_color_index: u32,
    @location(5) border_color_index: u32,
    @location(6) border_thickness: f32,
    @location(7) border_placement: u32, //inside, outside, center
    @location(8) rotation: f32,
};

struct VertexOut {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) size: vec2<f32>,
    @location(2) corners: vec4<f32>,
    @location(3) @interpolate(flat) fill_color_index: u32,
    @location(4) @interpolate(flat) border_color_index: u32,
    @location(5) border_thickness: f32,
    @location(6) @interpolate(flat) border_placement: u32,
    @location(7) @interpolate(flat) worldpos: vec2<f32>,
};

@vertex
fn vs_main(vert: VertexIn, inst: InstanceIn) -> VertexOut {
    var size = inst.size;

    switch inst.border_placement {
        case 1u: {
            size += vec2(inst.border_thickness * 2);
        }
        case 2u: {
            size += vec2(inst.border_thickness);
        }
        default: {}
    }
    
    let local = (vert.uv - vec2<f32>(0.5, 0.5)) * size;

    let c = cos(inst.rotation);
    let s = sin(inst.rotation);
    let rotated = vec2<f32>(
        local.x * c - local.y * s,
        local.x * s + local.y * c
    );

    let center = inst.position + size * 0.5;
    let world_pos = center + rotated;

    var out: VertexOut;
    out.clip_position = camera.ortho * vec4<f32>(world_pos, 0.0, 1.0);
    out.uv = vert.uv;
    out.size = size;
    out.corners = inst.corners;
    out.fill_color_index = inst.fill_color_index;
    out.border_color_index = inst.border_color_index;
    out.border_thickness = inst.border_thickness;
    out.border_placement = inst.border_placement;
    out.worldpos = world_pos;
    return out;
}

fn sample_stops(c: GpuColor4, t: f32) -> vec4<f32> {
    var below: u32 = 0;
    var above: u32 = 0;
    for (var i: u32 = 0; i < c.n_stops; i++) {
        if i == c.n_stops - 1 {
            above = i;
            below = i;
            break;
        }
        if c.locations[i + 1] >= t && c.locations[i] <= t {
            below = i;
            above = i + 1;
            break;
        }
    }
    if below == above {
        return c.stops[below];
    }
    let tween = (t - c.locations[below]) / (c.locations[above] - c.locations[below]);
    return mix(c.stops[below], c.stops[above], tween);
}

fn resolve_color(c: GpuColor4, uv: vec2<f32>) -> vec4<f32> {
    switch c.tag {
        case 0u: { return c.stops[0]; } // Static
        case 1u: { // Box: TL, TR, BR, BL
            let top = mix(c.stops[0], c.stops[1], uv.x);
            let bottom = mix(c.stops[3], c.stops[2], uv.x);
            return mix(top, bottom, uv.y);
        }
        case 2u: {
            return sample_stops(c, uv.x);
        } //linear
        case 3u: {
            let dist = distance(uv, vec2<f32>(0.5, 0.5));
            let t = clamp(dist / 0.70710678, 0.0, 1.0); // max distance from center to a corner is sqrt(0.5) :)
            return sample_stops(c, t);
        }
        default: { return vec4<f32>(1.0, 0.0, 1.0, 1.0); } // TODO radial
    }
}

fn sdf_rounded_box(p: vec2<f32>, half_size: vec2<f32>, r: vec4<f32>) -> f32 {
    var rad: f32;
    if (p.x < 0.0) {
        rad = select(r.w, r.x, p.y < 0.0); // left side: BL if below center, TL if above
    } else {
        rad = select(r.z, r.y, p.y < 0.0); // right side: BR if below center, TR if above
    }
    let q = abs(p) - half_size + vec2<f32>(rad, rad);
    return length(max(q, vec2<f32>(0.0, 0.0))) + min(max(q.x, q.y), 0.0) - rad;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let border_position = (in.uv - vec2<f32>(0.5, 0.5)) * in.size;
    var border_removed_size = in.size;
    switch in.border_placement {
        case 1u: {
            border_removed_size -= in.border_thickness * 2;
        }
        case 2u: {
            border_removed_size -= in.border_thickness;
        }
        default: {}
    }
    
    let inner_dst = sdf_rounded_box(border_position, border_removed_size * 0.5, in.corners);
    let border_dst = sdf_rounded_box(border_position, in.size * 0.5, in.corners);

    let fill_color = resolve_color(colors[in.fill_color_index], in.uv);
    let border_color = resolve_color(colors[in.border_color_index], in.uv);

    let inner_aa = fwidth(inner_dst) * 0.5; //magic shader derivative math :O
    let outer_aa = fwidth(border_dst) * 0.5;

    let inner_alpha = 1.0 - smoothstep(-inner_aa, inner_aa, inner_dst);  // 1 is fully fill color and fades out past the inner edge
    let outer_alpha = 1.0 - smoothstep(-outer_aa, outer_aa, border_dst); // 1 is fully covered (fill or border color) and fades out past the outer edge

    var out_color = mix(border_color, fill_color, inner_alpha);
    out_color.a = out_color.a * outer_alpha;

    if (out_color.a <= 0.001) {
        discard;
    }
    return out_color;
}