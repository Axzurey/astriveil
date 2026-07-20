use glyphon::{Color, Edit, Editor, FontSystem, Metrics, TextArea, TextBounds, cosmic_text::{Align, BufferRef, Motion, Scroll}};
use nalgebra::Vector2;
use wgpu::{RenderPass, util::DeviceExt};
use winit::{event::{ElementState, MouseButton}, keyboard::{Key, NamedKey}};
use getset::{Getters, MutGetters, Setters, WithSetters};
use crate::plantain::{elements::{element::{ElementStyle, EventProcessResult, InputElement, Padding, Timer, UiElement, is_point_in_rect}, screen::{self, DrawInfo, UiLayer}}, render_queue::PipelineRefs, vertices::ui_vertex::UiVertex};

#[derive(Getters, Setters, WithSetters, MutGetters)]
pub struct TextBox {
    #[getset(get = "pub", set = "pub", get_mut = "pub")]
    max_text_length: usize,
    #[getset(get = "pub", set = "pub", get_mut = "pub")]
    text_size: f32,
    #[getset(get = "pub", set = "pub", get_mut = "pub")]
    line_height: f32,
    pub style: ElementStyle,
    pub hover_style: ElementStyle,
    pub focus_style: ElementStyle,

    blink_on: bool,
    blink_timer: Timer,
    #[getset(get = "pub", set = "pub", get_mut = "pub")]
    text_align_x: Align,
    #[getset(get = "pub", set = "pub", get_mut = "pub")]
    text_align_y: Align,
    #[getset(get = "pub", set = "pub", get_mut = "pub")]
    padding: Padding,
    editor: Editor<'static>,
    multiline: bool
}

impl TextBox {
    pub fn set_base_style(&mut self, style: ElementStyle) {
        self.hover_style = style.clone();
        self.focus_style = style.clone();
        self.style = style;
    }
    
    pub fn new(font_system: &mut FontSystem) -> Box<Self> {
        let mut buffer = glyphon::Buffer::new(font_system, Metrics::new(12., 14.));
        buffer.set_wrap(font_system, glyphon::Wrap::None);
        Box::new(Self {
            style: ElementStyle::default(),
            hover_style: ElementStyle::default(),
            focus_style: ElementStyle::default(),
            padding: Padding::default(),
            max_text_length: usize::MAX,
            text_size: 12.,
            line_height: 14.,
            blink_on: false,
            blink_timer: Timer::new(500., true),
            text_align_y: Align::Center,
            text_align_x: Align::Left,
            editor: Editor::new(buffer),
            multiline: false
        })
    }

    pub fn get_style(&mut self, draw_info: &DrawInfo) -> &mut ElementStyle {
        if draw_info.is_focused {
            &mut self.focus_style
        }
        else if draw_info.is_hovered {
            &mut self.hover_style
        }
        else {
            &mut self.style
        }
    }
    pub fn get_style_ref_flat(&self) -> &ElementStyle {
        &self.style
    }

    fn create_gpu_rect(device: &wgpu::Device, position: &[f32; 2], size: &[f32; 2], color: &[f32; 4], border_color: &[f32; 4], rotation: f32, corners: &[f32; 4], thickness: f32) -> (wgpu::Buffer, wgpu::Buffer, usize) {
        let (vertices, indices) = UiVertex::create_rect(position, size, color, border_color, rotation, corners, thickness);
        let index_length = indices.len();
        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("ui vertex buffer"),
            contents: bytemuck::cast_slice(&vertices),
            usage: wgpu::BufferUsages::VERTEX
        });
        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("ui index buffer"),
            contents: bytemuck::cast_slice(&indices),
            usage: wgpu::BufferUsages::INDEX
        });
        (vertex_buffer, index_buffer, index_length)
    }

    fn get_cursor_offset_for_singleline(&self, inner_width: f32) -> f32 {
        let (cx, _cy, _ch) = self.get_cursor_info();
        
        if cx > inner_width - 4.0 {
            inner_width - cx - 4.0
        }
        else {
            0.0
        }
    }

    // x-offset, y-offset, height
    fn get_cursor_info(&self) -> (f32, f32, f32) {
        let (cursorx, cursory) = self.editor.cursor_position().unwrap_or((0, 0));
        let height = self.text_size;

        (cursorx as f32, cursory as f32, height)
    }

    fn draw_rect(render_pass: &mut RenderPass, vertex_buffer: &wgpu::Buffer, index_buffer: &wgpu::Buffer, index_length: usize) {
        render_pass.set_index_buffer(index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        render_pass.set_vertex_buffer(0, vertex_buffer.slice(..));
        render_pass.draw_indexed(0..index_length as u32, 0, 0..1);
    }
}

impl InputElement for TextBox {
    fn key_event(&mut self, event: &winit::event::KeyEvent, draw_info: DrawInfo, font_system: &mut FontSystem) -> super::element::EventProcessResult {
        if !draw_info.is_focused || event.state != ElementState::Pressed {
            return super::element::EventProcessResult::Nothing;
        }

        match event.logical_key {
            Key::Named(NamedKey::Backspace) => {
                self.editor.action(font_system, glyphon::Action::Backspace);
                super::element::EventProcessResult::Sink
            },
            Key::Named(NamedKey::ArrowLeft) => {
                self.editor.action(font_system, glyphon::Action::Motion(Motion::Left));
                super::element::EventProcessResult::Sink
            },
            Key::Named(NamedKey::ArrowRight) => {
                self.editor.action(font_system, glyphon::Action::Motion(Motion::Right));
                super::element::EventProcessResult::Sink
            },
            Key::Named(NamedKey::Enter) => {
                super::element::EventProcessResult::FocusDrop
            },
            _ => {
                if let Some(text) = &event.text {
                    let printable: String = text.chars().filter(|c| !c.is_control()).collect();
                    for ch in printable.chars() {
                        self.editor.action(font_system, glyphon::Action::Insert(ch));
                    }
                    return super::element::EventProcessResult::Sink;
                }
                super::element::EventProcessResult::Nothing
            }
        }
    }

    fn mouse_move(&mut self, mouse_pos: &Vector2<f32>, screen_dims: [f32; 2], draw_info: DrawInfo) -> super::element::EventProcessResult {
        let is_hovered = draw_info.is_hovered;
        let style = self.get_style(&draw_info);
        let abs_size = style.size.get().calculate_absolute(screen_dims);
        let abs_pos = style.position.get().calculate_absolute_anchored(screen_dims, style.anchor_point, abs_size);

        let expanded_size = [abs_size[0] + style.border_thickness.get() * 2.0, abs_size[1] + style.border_thickness.get() * 2.0];
        let center = [abs_pos[0] + abs_size[0] / 2.0, abs_pos[1] + abs_size[1] / 2.0];

        let inside = is_point_in_rect(&[mouse_pos.x, mouse_pos.y], &center, &expanded_size, *style.rotation.get(), style.corner_radius.get());

        if inside && is_hovered {
            EventProcessResult::Nothing
        }
        else if inside && !is_hovered {
            EventProcessResult::HoverTake
        }
        else if !inside && is_hovered {
            EventProcessResult::HoverDrop
        }
        else {
            EventProcessResult::Nothing
        }
    }

    fn mouse_event(&mut self, button: &winit::event::MouseButton, state: &winit::event::ElementState, draw_info: DrawInfo, screen_dims: [f32; 2], mouse_pos: &Vector2<f32>) -> super::element::EventProcessResult {
        let style = self.get_style(&draw_info);
        let abs_size = style.size.get().calculate_absolute(screen_dims);
        let abs_pos = style.position.get().calculate_absolute_anchored(screen_dims, style.anchor_point, abs_size);

        let expanded_size = [abs_size[0] + style.border_thickness.get() * 2.0, abs_size[1] + style.border_thickness.get() * 2.0];
        let center = [abs_pos[0] + abs_size[0] / 2.0, abs_pos[1] + abs_size[1] / 2.0];

        let inside = is_point_in_rect(&[mouse_pos.x, mouse_pos.y], &center, &expanded_size, *style.rotation.get(), style.corner_radius.get());

        if inside && *button == MouseButton::Left && state.is_pressed() {
            super::element::EventProcessResult::Focus
        } else if !inside && *button == MouseButton::Left && draw_info.is_focused && state.is_pressed() {
            super::element::EventProcessResult::FocusDrop
        } else {
            super::element::EventProcessResult::Nothing
        }
    }
}

impl UiElement for TextBox {
    fn as_input_element(&self) -> Option<&dyn InputElement> {
        Some(self)
    }
    fn as_input_element_mut(&mut self) -> Option<&mut dyn InputElement> {
        Some(self)
    }

    fn draw<'a>(&'a mut self, device: &wgpu::Device, _queue: &wgpu::Queue, render_pass: &mut RenderPass, pipeline_refs: &mut PipelineRefs, drawinfo: &DrawInfo, text_areas: &mut Vec<TextArea<'a>>) {
        let pad_left = self.padding.left();
        let pad_right = self.padding.right();
        let pad_top = self.padding.top();
        let pad_bottom = self.padding.bottom();

        let (abs_pos, abs_size, bg_color, fg_color, rotation, corner_radius, border_thickness, border_color) = {
            let style = self.get_style(drawinfo);
            let size = style.size.get().calculate_absolute(pipeline_refs.screen_dims);
            let pos = style.position.get().calculate_absolute_anchored(pipeline_refs.screen_dims, style.anchor_point, size);
            (pos, size, *style.background_color.get(), *style.color.get(), *style.rotation.get(), *style.corner_radius.get(), *style.border_thickness.get(), *style.border_color.get())
        };

        let inner_width = (abs_size[0] - pad_left - pad_right).max(0.0);
        let inner_height = (abs_size[1] - pad_top - pad_bottom).max(0.0);

        let content_pos = [
            abs_pos[0] + pad_left,
            abs_pos[1] + pad_top,
        ];

        {
            let buff = match self.editor.buffer_ref_mut() {
                BufferRef::Arc(_) => unreachable!(),
                BufferRef::Borrowed(_) => unreachable!(),
                BufferRef::Owned(u) => u
            };
            buff.set_wrap(pipeline_refs.font_system, if self.multiline { glyphon::Wrap::WordOrGlyph } else { glyphon::Wrap::None });
            buff.set_size(pipeline_refs.font_system, Some(inner_width), Some(inner_height));
            buff.set_metrics(pipeline_refs.font_system, Metrics::new(self.text_size, self.line_height));
        }
        self.editor.shape_as_needed(pipeline_refs.font_system, false);

        let (vb, ib, il) = Self::create_gpu_rect(
            device, &abs_pos, &abs_size,
            &bg_color, &border_color,
            rotation, &corner_radius, border_thickness
        );

        let text_col = fg_color.map(|v| (v * 255.0) as u8);

        let text_top = match self.text_align_y {
            Align::Center => content_pos[1] + ((inner_height - self.text_size) / 2.0),
            _ => content_pos[1],
        };

        let offset_x = self.get_cursor_offset_for_singleline(inner_width);

        render_pass.set_pipeline(pipeline_refs.color_pipeline);
        Self::draw_rect(render_pass, &vb, &ib, il);

        if self.blink_timer.check() {
            self.blink_on = !self.blink_on;
        }

        if drawinfo.is_focused && self.blink_on {
            let (cx, cy, csize) = self.get_cursor_info();

            let position = [
                content_pos[0] + cx + if self.multiline { 0.0 } else { offset_x },
                text_top + cy
            ];
            let size = [3.0, csize];

            let (vb, ib, il) = Self::create_gpu_rect(
                device, &position, &size,
                &[1., 1., 1., 1.], &[1., 1., 1., 1.],
                0., &[0., 0., 0., 0.], 0.
            );
            Self::draw_rect(render_pass, &vb, &ib, il);
        }

        let buff = match self.editor.buffer_ref_mut() {
            BufferRef::Arc(_) => unreachable!(),
            BufferRef::Borrowed(_) => unreachable!(),
            BufferRef::Owned(u) => u
        };

        let bounds = TextBounds {
            left: content_pos[0] as i32,
            top: content_pos[1] as i32,
            right: (content_pos[0] + inner_width) as i32,
            bottom: (content_pos[1] + inner_height) as i32,
        };

        let text_area = TextArea {
            buffer: buff,
            left: content_pos[0] + if self.multiline { 0.0 } else { offset_x },
            top: text_top,
            scale: 1.,
            bounds,
            default_color: Color::rgba(text_col[0], text_col[1], text_col[2], text_col[3]),
            custom_glyphs: &[]
        };
        text_areas.push(text_area);
    }

    fn as_any(&self) -> &dyn std::any::Any { self }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }
    fn get_layer(&self) -> &UiLayer { &self.style.layer }
    fn get_zindex(&self) -> u32 { self.style.zindex }
    fn set_layer(&mut self, layer: UiLayer) { self.style.layer = layer; }
    fn set_zindex(&mut self, zindex: u32) { self.style.zindex = zindex; }
}