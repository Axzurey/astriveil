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

@group(2) @binding(0)
var glyph_texture: texture_2d<f32>;

@group(2) @binding(1)
var glyph_sampler: sampler;

struct VertexIn {
    @location(0) uv: vec2<f32>,
};

struct InstanceIn {
    @location(1) position: vec2<f32>,
    @location(2) size: vec2<f32>,
    @location(3) uv_min: vec2<f32>,
    @location(4) uv_max: vec2<f32>,
    @location(5) color_index: u32,
    @location(6) rotation: f32,
    @location(7) label_position: vec2<f32>,
    @location(8) label_size: vec2<f32>
};

struct VertexOut {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) atlas_uv: vec2<f32>,
    @location(1) gradient_uv: vec2<f32>,
    @location(2) @interpolate(flat) color_index: u32,
};

@vertex
fn vs_main(vert: VertexIn, inst: InstanceIn) -> VertexOut {
    let local = (vert.uv - vec2<f32>(0.5, 0.5)) * inst.size;

    let c = cos(inst.rotation);
    let s = sin(inst.rotation);
    let rotated = vec2<f32>(
        local.x * c - local.y * s,
        local.x * s + local.y * c
    );

    let center = inst.position + inst.size * 0.5;
    let world_pos = center + rotated;

    var out: VertexOut;
    out.clip_position = camera.ortho * vec4<f32>(world_pos, 0.0, 1.0);
    out.atlas_uv = mix(inst.uv_min, inst.uv_max, vert.uv); //for atlas sampling
    out.gradient_uv = (world_pos - inst.label_position) / inst.label_size; //will be 0-1 across the WHOLE label for color (gradient) sampling
    out.color_index = inst.color_index;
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

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let fill_color = resolve_color(colors[in.color_index], in.gradient_uv);
    
    let coverage = textureSample(glyph_texture, glyph_sampler, in.atlas_uv).r;

    return vec4(fill_color.rgb, fill_color.a * coverage);
}