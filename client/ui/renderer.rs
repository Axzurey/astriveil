use std::{collections::HashMap, mem::discriminant};

use cosmic_text::{FontSystem, SwashCache};
use itertools::Itertools;
use slotmap::SlotMap;
use wgpu::{RenderPipeline, util::DeviceExt};

use super::{atlas::{GlyphAtlas, GlyphInstance}, components::element::{ElementEvent, RenderInfo, UIElement, UIElementHandle}, helpers::draw::{ColorKey, DrawCall, GpuColor4, GpuQuadInstance, QuadVertex}, pipelines::{create_color_pipeline, create_glyph_pipeline}, state::ElementStore};

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct CameraUniform {
    pub ortho: [[f32; 4]; 4],
}

fn ortho(width: f32, height: f32) -> [[f32; 4]; 4] {
    [
        [2. / width, 0., 0., 0.],
        [0., -2. / height, 0., 0.],
        [0., 0., 1., 0.],
        [-1., 1., 0., 1.]
    ]
}

pub struct Renderer {
    color_pipeline: RenderPipeline,
    glyph_pipeline: RenderPipeline,
    camera_bindgroup: wgpu::BindGroup,
    camera_layout: wgpu::BindGroupLayout,
    camera_buffer: wgpu::Buffer,
    unit_quad_vertex_buffer: wgpu::Buffer,
    unit_quad_index_buffer: wgpu::Buffer,
    instance_buffer: wgpu::Buffer,
    glyph_buffer: wgpu::Buffer,
    color_storage_buffer: wgpu::Buffer,
    color_bindgroup: wgpu::BindGroup,
    color_bindgroup_layout: wgpu::BindGroupLayout,
}

impl Renderer {
    pub fn resize(&mut self, _device: &wgpu::Device, queue: &wgpu::Queue, new_size: [f32; 2]) {
        let camera_uniform = CameraUniform {
            ortho: ortho(new_size[0], new_size[1]),
        };

        queue.write_buffer(&self.camera_buffer, 0, bytemuck::cast_slice(&[camera_uniform]));
    }
    fn ensure_buffer_capacity(&mut self, device: &wgpu::Device, instance_count: usize, glyph_count: usize, color_count: usize) {
        {
            let needed_instance_bytes = (instance_count * std::mem::size_of::<GpuQuadInstance>()) as u64;
            if needed_instance_bytes > self.instance_buffer.size() {
                self.instance_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("quad instances"),
                    size: needed_instance_bytes.next_power_of_two(),
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
            }
        }
        {
            let needed_instance_bytes = (glyph_count * std::mem::size_of::<GlyphInstance>()) as u64;
            if needed_instance_bytes > self.glyph_buffer.size() {
                self.glyph_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("glyph quad instances"),
                    size: needed_instance_bytes.next_power_of_two(),
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
            }
        }
        {
            let needed_instance_bytes = (color_count * std::mem::size_of::<GpuColor4>()) as u64;
            if needed_instance_bytes > self.color_storage_buffer.size() {
                self.color_storage_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("color4 buffer"),
                    size: needed_instance_bytes.next_power_of_two(),
                    usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                self.color_bindgroup = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("color4 bind group"),
                    layout: &self.color_bindgroup_layout,
                    entries: &[wgpu::BindGroupEntry {
                        binding: 0,
                        resource: self.color_storage_buffer.as_entire_binding(),
                    }],
                });
            }
        }
    }
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, atlas: &GlyphAtlas, texture_format: wgpu::TextureFormat, width: f32, height: f32) -> Self {
        const UNIT_QUAD_VERTICES: [QuadVertex; 4] = [
            QuadVertex { uv: [0.0, 0.0] },
            QuadVertex { uv: [1.0, 0.0] },
            QuadVertex { uv: [1.0, 1.0] },
            QuadVertex { uv: [0.0, 1.0] },
        ];
        const QUAD_INDICES: [u16; 6] = [0, 1, 2, 2, 3, 0];

        let unit_quad_vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Unit Quad Vertex Buffer"),
            contents: bytemuck::cast_slice(&UNIT_QUAD_VERTICES),
            usage: wgpu::BufferUsages::VERTEX,
        });

        let unit_quad_index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Quad Index Buffer"),
            contents: bytemuck::cast_slice(&QUAD_INDICES),
            usage: wgpu::BufferUsages::INDEX,
        });

        let color_bindgroup_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Color4 BGL"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT, // color is read in the fragment shader
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let initial_color_capacity = 64 * std::mem::size_of::<GpuColor4>() as u64;
        let color_storage_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Color4 Buffer"),
            size: initial_color_capacity,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let color_bindgroup = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Color4 BG"),
            layout: &color_bindgroup_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: color_storage_buffer.as_entire_binding(),
            }],
        });

        let initial_instance_capacity = 64 * std::mem::size_of::<GpuQuadInstance>() as u64;
        let instance_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Quad Instance Buffer"),
            size: initial_instance_capacity,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let initial_glyph_capacity = 64 * std::mem::size_of::<GlyphInstance>() as u64;
        let glyph_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Glyph Instance Buffer"),
            size: initial_glyph_capacity,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let camera_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Camera BGL"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let camera_uniform = CameraUniform {
            ortho: ortho(width as f32, height as f32),
        };

        let camera_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Camera Buffer"),
            contents: bytemuck::cast_slice(&[camera_uniform]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let camera_bindgroup = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Camera BG"),
            layout: &camera_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: camera_buffer.as_entire_binding(),
            }],
        });

        let color_pipeline = create_color_pipeline(
            device,
            queue,
            texture_format,
            vec![Some(&camera_layout), Some(&color_bindgroup_layout)],
        );

        let glyph_pipeline = create_glyph_pipeline(
            device,
            queue, 
            texture_format,
            vec![Some(&camera_layout), Some(&color_bindgroup_layout), Some(&atlas.layout)]
        );

        Self {
            camera_bindgroup,
            camera_buffer,
            camera_layout,
            color_pipeline,
            unit_quad_vertex_buffer,
            unit_quad_index_buffer,
            color_storage_buffer,
            color_bindgroup,
            color_bindgroup_layout,
            instance_buffer,
            glyph_pipeline,
            glyph_buffer
        }
    }

    pub fn draw<E: ElementEvent>(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        _output_texture: &mut wgpu::SurfaceTexture,
        output_view: &wgpu::TextureView,
        encoder: &mut wgpu::CommandEncoder,
        _screen_dims: [f32; 2],
        elements: &mut SlotMap<UIElementHandle, ElementStore<E>>,
        top: &mut Vec<UIElementHandle>,
        font_system: &mut FontSystem,
        swash_cache: &mut SwashCache,
        atlas: &mut GlyphAtlas,
        tree: &taffy::TaffyTree<UIElementHandle>
    ) {
        let mut renderpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("ui renderpass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: output_view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store
                },
                depth_slice: None
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None
        });

        let mut drawcalls: Vec<DrawCall> = vec![];
        let mut seen: HashMap<ColorKey, u32> = HashMap::new();
        let mut colors: Vec<GpuColor4> = vec![];

        for handle in top {
            if let Some(element) = elements.get(*handle) {
                self.recursive_draw(device, queue, &mut drawcalls, &mut seen, &mut colors, &element, elements, font_system, swash_cache, atlas, tree);
            }
        }

        let binding = drawcalls.into_iter().chunk_by(|a| discriminant(a));
        let instances = binding.into_iter();

        queue.write_buffer(&self.color_storage_buffer, 0, bytemuck::cast_slice(&colors));

        let mut instance_offset = 0;
        let mut glyph_offset = 0;

        renderpass.set_bind_group(0, &self.camera_bindgroup, &[]);
        renderpass.set_bind_group(1, &self.color_bindgroup, &[]);
        renderpass.set_vertex_buffer(0, self.unit_quad_vertex_buffer.slice(..));

        instances.for_each(|(_k, v)| {
            let mut group = v.peekable();
            match group.peek().unwrap() {
                DrawCall::Rect(_) => {
                    let rects = group.map(|v| match v {DrawCall::Rect(u) => u, _ => unreachable!()}).collect::<Vec<_>>();
                    let byte_offset = (instance_offset * std::mem::size_of::<GpuQuadInstance>()) as wgpu::BufferAddress;

                    self.ensure_buffer_capacity(device, instance_offset + rects.len(), glyph_offset, colors.len());

                    queue.write_buffer(&self.instance_buffer, byte_offset, bytemuck::cast_slice(&rects));

                    renderpass.set_bind_group(0, &self.camera_bindgroup, &[]);
                    renderpass.set_bind_group(1, &self.color_bindgroup, &[]);
                    renderpass.set_pipeline(&self.color_pipeline);
                    renderpass.set_vertex_buffer(0, self.unit_quad_vertex_buffer.slice(..));
                    renderpass.set_vertex_buffer(1, self.instance_buffer.slice(byte_offset..));
                    renderpass.set_index_buffer(self.unit_quad_index_buffer.slice(..), wgpu::IndexFormat::Uint16);
                    renderpass.draw_indexed(0..6, 0, 0..rects.len() as u32);

                    instance_offset += rects.len();
                },
                DrawCall::Glyphs(_) => {
                    let glyphs = group.map(|v| match v {DrawCall::Glyphs(u) => u, _ => unreachable!()}).flatten().collect::<Vec<_>>();

                    let byte_offset = (glyph_offset * std::mem::size_of::<GlyphInstance>()) as wgpu::BufferAddress;

                    self.ensure_buffer_capacity(device, instance_offset, glyph_offset + glyphs.len(), colors.len());

                    queue.write_buffer(&self.glyph_buffer, byte_offset, bytemuck::cast_slice(&glyphs));

                    renderpass.set_bind_group(0, &self.camera_bindgroup, &[]);
                    renderpass.set_bind_group(1, &self.color_bindgroup, &[]);
                    renderpass.set_bind_group(2, &atlas.bindgroup, &[]);
                    renderpass.set_pipeline(&self.glyph_pipeline);
                    renderpass.set_vertex_buffer(0, self.unit_quad_vertex_buffer.slice(..));
                    renderpass.set_vertex_buffer(1, self.glyph_buffer.slice(byte_offset..));
                    renderpass.set_index_buffer(self.unit_quad_index_buffer.slice(..), wgpu::IndexFormat::Uint16);
                    renderpass.draw_indexed(0..6, 0, 0..glyphs.len() as u32);

                    glyph_offset += glyphs.len();
                }
            }
        });
    }
    fn recursive_draw<'a, E: ElementEvent>(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        drawcalls: &mut Vec<DrawCall>, 
        seen: &mut HashMap<ColorKey, u32>, 
        colors: &mut Vec<GpuColor4>, 
        element: &'a ElementStore<E>, 
        elements: &'a SlotMap<UIElementHandle, ElementStore<E>>,
        font_system: &mut FontSystem,
        swash: &mut SwashCache,
        atlas: &mut GlyphAtlas,
        tree: &taffy::TaffyTree<UIElementHandle>
    ) {
        let mut renderinfo = RenderInfo {
            style: element.element.element_style(),
            absolute_position: element.element.absolute_position(),
            absolute_size: element.element.absolute_size(),
            colors,
            seen,
            font_system,
            atlas,
            swash,
            device,
            queue,
            layout: tree.layout(element.taffy_node).expect("Element in slotmap but not in taffy tree")
        };

        let mut draw_call = element.element.component().render(&mut renderinfo);
        drawcalls.append(&mut draw_call);
        for child in element.element.get_children() { //TODO: zindex sorting
            if let Some(e) = elements.get(*child) {
                self.recursive_draw(device, queue, drawcalls, seen, colors, &e, elements, font_system, swash, atlas, tree);
            }
        }
    }
}