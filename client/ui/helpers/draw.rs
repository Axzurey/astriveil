use std::{collections::HashMap, mem};
use cosmic_text::{Align, Attrs, Buffer, FontSystem, Metrics};

use super::super::{atlas::GlyphInstance, components::element::{RenderInfo, TextObject}, helpers::color4::Color4, pipelines::Vertex};

pub struct RectDrawData {
    pub position: [f32; 2],
    pub size: [f32; 2],
    pub color: Color4,
    pub border_color: [f32; 4],
    pub rotation: f32,
    pub corners: [f32; 4],
    pub thickness: f32
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct GpuColor4 {
    stops: [[f32; 4]; 16],
    locations: [f32; 16],
    n_stops: u32,
    tag: u32,
    _pad: [u32; 2]
}

impl From<Color4> for GpuColor4 {
    fn from(c: Color4) -> Self {
        match c {
            Color4::Box(stops, locations, n) 
            | Color4::Linear(stops, locations, n) 
            | Color4::Radial(stops, locations, n) 
            | Color4::Static(stops, locations, n) => {
                GpuColor4 {
                    tag: c.into(),
                    stops,
                    locations,
                    n_stops: n,
                    _pad: [0, 0]
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct QuadVertex {
    pub uv: [f32; 2],
}

impl QuadVertex {
    pub fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<QuadVertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[wgpu::VertexAttribute {
                offset: 0,
                shader_location: 0,
                format: wgpu::VertexFormat::Float32x2,
            }],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct ColorKey([u32; size_of::<GpuColor4>()]);

impl From<GpuColor4> for ColorKey {
    fn from(c: GpuColor4) -> Self {
        let bytes: &[u8] = bytemuck::bytes_of(&c);
        let mut key = [0u32; size_of::<GpuColor4>()];
        for (i, chunk) in bytes.chunks_exact(4).enumerate() {
            key[i] = u32::from_ne_bytes(chunk.try_into().unwrap());
        }
        ColorKey(key)
    }
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, Debug)]
pub struct GpuQuadInstance {
    position: [f32; 2],
    size: [f32; 2],
    corners: [f32; 4],
    fill_color_index: u32,
    border_color_index: u32,
    border_thickness: f32,
    border_placement: u32,
    rotation: f32,
    _pad: [f32; 3],
}

impl Vertex for GpuQuadInstance {
    fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: mem::size_of::<GpuQuadInstance>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &[
                wgpu::VertexAttribute {
                    offset: 0,
                    shader_location: 1,
                    format: wgpu::VertexFormat::Float32x2,
                },
                wgpu::VertexAttribute {
                    offset: mem::size_of::<[f32; 2]>() as u64,
                    shader_location: 2,
                    format: wgpu::VertexFormat::Float32x2,
                },
                wgpu::VertexAttribute {
                    offset: mem::size_of::<[f32; 4]>() as u64,
                    shader_location: 3,
                    format: wgpu::VertexFormat::Float32x4,
                },
                wgpu::VertexAttribute {
                    offset: mem::size_of::<[f32; 8]>() as u64,
                    shader_location: 4,
                    format: wgpu::VertexFormat::Uint32,
                },
                wgpu::VertexAttribute {
                    offset: mem::size_of::<[f32; 9]>() as u64,
                    shader_location: 5,
                    format: wgpu::VertexFormat::Uint32,
                },
                wgpu::VertexAttribute {
                    offset: mem::size_of::<[f32; 10]>() as u64,
                    shader_location: 6,
                    format: wgpu::VertexFormat::Float32,
                },
                wgpu::VertexAttribute {
                    offset: mem::size_of::<[f32; 11]>() as u64,
                    shader_location: 7,
                    format: wgpu::VertexFormat::Uint32,
                },
                wgpu::VertexAttribute {
                    offset: mem::size_of::<[f32; 12]>() as u64,
                    shader_location: 8,
                    format: wgpu::VertexFormat::Float32,
                },
            ],
        }
    }
}

fn add_color(colors: &mut Vec<GpuColor4>, seen: &mut HashMap<ColorKey, u32>, color: Color4) -> u32 {
    let gpu_color = GpuColor4::from(color);
    let key = ColorKey::from(gpu_color);
    *seen.entry(key).or_insert_with(|| {
        let idx = colors.len() as u32;
        colors.push(gpu_color);
        idx
    })
}

#[derive(Debug)]
pub struct TextLayoutData<'a> {
    pub text: &'a TextObject,
    pub content_pos: [f32; 2],
    pub inner_size: [f32; 2],
    pub text_size: f32,
    pub line_height: f32,
    pub align_x: Align,
    pub align_y: Align,
    pub color: Color4,
}

//for single line
pub fn measure_text_width(buffer: &mut Buffer, font_system: &mut FontSystem, text: &str, text_size: f32, line_height: f32) -> f32 {
    buffer.set_size(None, None);
    buffer.set_metrics(Metrics::new(text_size, line_height));
    buffer.set_text(text, &Attrs::new(), cosmic_text::Shaping::Advanced, None);

    buffer.shape_until_scroll(font_system, false);

    buffer.layout_runs()
        .map(|run| run.line_w)
        .fold(0.0_f32, f32::max)
}

pub enum DrawCall {
    Rect(GpuQuadInstance),
    Glyphs(Vec<GlyphInstance>),
}

impl DrawCall {
    pub fn create_glyphs(renderinfo: &mut RenderInfo, buffer: &Buffer, data: TextLayoutData) -> Self {
        let color_index = add_color(renderinfo.colors, renderinfo.seen, data.color);

        // first pass is to compute each text span's own bounding box, for spans that want a local gradient
        let mut span_bounds: Vec<Option<([f32; 2], [f32; 2])>> = match &data.text {
            TextObject::Rich(content) => vec![None; content.len()],
            TextObject::Text(_) => Vec::new(),
        };

        if let TextObject::Rich(content) = &data.text {
            for run in buffer.layout_runs() {
                for glyph in run.glyphs.iter() {
                    if let Some((_, _, local)) = content.get(glyph.metadata) {
                        if *local {
                            let entry = span_bounds[glyph.metadata].get_or_insert((
                                [f32::MAX, run.line_top],
                                [f32::MIN, run.line_top + run.line_height],
                            ));
                            entry.0[0] = entry.0[0].min(glyph.x);
                            entry.1[0] = entry.1[0].max(glyph.x + glyph.w);
                        }
                    }
                }
            }
        }

        let mut instances = Vec::new();

        for run in buffer.layout_runs() {
            for glyph in run.glyphs.iter() {
                let physical_glyph = glyph.physical((data.content_pos[0], data.content_pos[1]), 1.0);

                let (this_color_index, gradient_pos, gradient_size) = match &data.text {
                    TextObject::Text(_) => (color_index, data.content_pos, data.inner_size),
                    TextObject::Rich(content) => match content.get(glyph.metadata) {
                        Some((_, color, local)) => {
                            let idx = add_color(renderinfo.colors, renderinfo.seen, *color);
                            if *local {
                                let (min, max) = span_bounds[glyph.metadata].unwrap();
                                (
                                    idx,
                                    [data.content_pos[0] + min[0], data.content_pos[1] + min[1]],
                                    [max[0] - min[0], max[1] - min[1]],
                                )
                            } else {
                                (idx, data.content_pos, data.inner_size)
                            }
                        }
                        None => (color_index, data.content_pos, data.inner_size),
                    },
                };

                if let Some(entry) = renderinfo.atlas.get_or_insert(
                    renderinfo.device,
                    renderinfo.queue,
                    renderinfo.font_system,
                    renderinfo.swash,
                    physical_glyph.cache_key,
                ) {
                    instances.push(GlyphInstance {
                        position: [
                            physical_glyph.x as f32 + entry.offset[0],
                            physical_glyph.y as f32 - entry.offset[1] + run.line_y,
                        ],
                        size: entry.size,
                        uv_min: entry.uv_min,
                        uv_max: entry.uv_max,
                        color_index: this_color_index,
                        rotation: 0.0,
                        label_pos: gradient_pos,
                        label_size: gradient_size,
                    });
                }
            }
        }

        DrawCall::Glyphs(instances)
    }
    pub fn create_rect(renderinfo: &mut RenderInfo) -> Self {
        DrawCall::Rect(GpuQuadInstance {
            position: renderinfo.absolute_position,
            size: renderinfo.absolute_size,
            corners: renderinfo.style.corners,
            fill_color_index: add_color(renderinfo.colors, renderinfo.seen, renderinfo.style.background_color),
            border_color_index: add_color(renderinfo.colors, renderinfo.seen, renderinfo.style.border_color),
            border_thickness: renderinfo.style.border_thickness,
            rotation: renderinfo.style.rotation,
            border_placement: renderinfo.style.border_placement as u32,
            _pad: [0., 0., 0.]
        })
    }
}