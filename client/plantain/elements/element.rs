use glyphon::{Color, FontSystem, TextArea};
use instant::Instant;
use nalgebra::Vector2;
use wgpu::RenderPass;
use winit::event::{ElementState, KeyEvent, MouseButton};
use getset::{Getters, MutGetters, Setters, WithSetters};
use crate::plantain::{elements::{screen::{DrawInfo, UiLayer}, uianim::DynValue}, render_queue::PipelineRefs, vertices::ui_vertex::UiVertex};
use std::any::Any;

pub struct Timer {
    //duration in ms
    duration: f64,
    last_tick: f64
}

impl Timer {
    pub fn new(duration_millis: f64, from_now: bool) -> Self {
        Self {
            duration: duration_millis,
            last_tick: if from_now {instant::now()} else {0.}
        }
    }
    /*Tells you whether or not the period has elapsed. */
    pub fn check(&mut self) -> bool {
        let now = instant::now();
        let diff = now - self.last_tick;

        if diff > self.duration {
            self.last_tick = now;
            true
        }
        else {
            false
        }
    }
}

pub trait UiElement {
    fn draw<'a>(&'a mut self, device: &wgpu::Device, queue: &wgpu::Queue, render_pass: &mut RenderPass, pipeline_refs: &mut PipelineRefs, drawinfo: &DrawInfo, text_areas: &mut Vec<TextArea<'a>>);
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
    
    fn get_layer(&self) -> &UiLayer;
    fn get_zindex(&self) -> u32;

    fn set_layer(&mut self, layer: UiLayer);
    fn set_zindex(&mut self, zindex: u32);
    fn as_input_element(&self) -> Option<&dyn InputElement>;
    fn as_input_element_mut(&mut self) -> Option<&mut dyn InputElement>;
}

#[derive(Debug)]
pub enum EventProcessResult {
    Nothing,
    Sink,
    Focus,
    FocusDrop,
    HoverTake,
    HoverDrop
}

pub trait InputElement: UiElement {
    fn key_event(&mut self, event: &KeyEvent, draw_info: DrawInfo, font_system: &mut FontSystem) -> EventProcessResult;
    fn mouse_event(&mut self, button: &MouseButton, state: &ElementState, draw_info: DrawInfo, screen_dims: [f32; 2], mouse_pos: &Vector2<f32>) -> EventProcessResult;
    fn mouse_move(&mut self, mouse_pos: &Vector2<f32>, screen_dims: [f32; 2], draw_info: DrawInfo) -> EventProcessResult;
}

#[derive(Default, Clone, Copy)]
pub struct DimD2 {
    pub scale_x: f32,
    pub scale_y: f32,
    pub offset_x: f32,
    pub offset_y: f32
}

impl DimD2 {
    pub fn new(scale_x: f32, scale_y: f32, offset_x: f32, offset_y: f32) -> Self {
        Self {
            scale_x, scale_y, offset_x, offset_y
        }
    }

    pub fn from_scale(scale_x: f32, scale_y: f32) -> Self {
        Self {
            scale_x, scale_y, ..Default::default()
        }
    }

    pub fn from_offset(offset_x: f32, offset_y: f32) -> Self {
        Self {
            offset_x, offset_y, ..Default::default()
        }
    }

    pub fn calculate_absolute(&self, reference: [f32; 2]) -> [f32; 2] {
        [self.scale_x * reference[0] + self.offset_x, self.scale_y * reference[1] + self.offset_y]
    }
    pub fn calculate_absolute_anchored(&self, reference: [f32; 2], anchor: Vector2<f32>, size: [f32; 2]) -> [f32; 2] {
        [self.scale_x * reference[0] + self.offset_x - anchor.x * size[0], self.scale_y * reference[1] + self.offset_y - anchor.y * size[1]]
    }
}

pub enum UiColor {
    Uniform([f32; 4]),
    Gradient([[f32; 4]; 4])
}

impl UiColor {
    pub fn nth(&self, n: usize) -> [f32; 4] {
        match self {
            UiColor::Gradient(u) => u[n].clone(),
            UiColor::Uniform(u) => u.clone()
        }
    }
}

#[derive(Clone)]
pub struct ElementStyle {
    pub position: DynValue<DimD2>,
    pub size: DynValue<DimD2>,
    pub rotation: DynValue<f32>,
    pub anchor_point: Vector2<f32>,
    pub layer: UiLayer,
    pub zindex: u32,
    pub color: DynValue<[f32; 4]>,
    pub background_color: DynValue<[f32; 4]>,
    pub border_color: DynValue<[f32; 4]>,
    pub border_thickness: DynValue<f32>,
    pub corner_radius: DynValue<[f32; 4]>,
    pub shadow_color: DynValue<[f32; 4]>,
    pub shadow_offset: DynValue<[f32; 2]>,
    pub blur_radius: DynValue<f32>,

}

impl Default for ElementStyle {
    fn default() -> Self {
        Self {
            position: DynValue::new(DimD2::default()),
            size: DynValue::new(DimD2::from_offset(200., 200.)),
            rotation: DynValue::new(0.),
            layer: UiLayer::Element,
            zindex: 0,
            anchor_point: Vector2::new(0.5, 0.5),
            color: DynValue::new([0.9, 0.9, 0.9, 1.0]),
            background_color: DynValue::new([0.1, 0.5, 0.1, 1.0]),
            border_thickness: DynValue::new(5.0),
            border_color: DynValue::new([0.0, 0.0, 0.0, 1.0]),
            corner_radius: DynValue::new([4.0, 4.0, 4.0, 4.0]),
            shadow_color: DynValue::new([0., 0., 0., 1.]),
            shadow_offset: DynValue::new([10., 10.]),
            blur_radius: DynValue::new(10.)
        }
    }
}

#[derive(Clone, Copy)]
pub struct Padding {
    padding: [f32; 4]
}

impl Default for Padding {
    fn default() -> Self {
        Self {
            padding: [5., 5., 5., 5.]
        }
    }
}

impl Padding {
    pub fn new(padding: [f32; 4]) -> Self {
        Self {
            padding
        }
    }
    pub fn set_top(&mut self, p: f32) {
        self.padding[0] = p;
    }
    pub fn set_right(&mut self, p: f32) {
        self.padding[1] = p;
    }
    pub fn set_bottom(&mut self, p: f32) {
        self.padding[2] = p;
    }
    pub fn set_left(&mut self, p: f32) {
        self.padding[3] = p;
    }
    pub fn get_padding(&self) -> &[f32; 4] {
        &self.padding
    }
    pub fn top(&self) -> f32 {
        self.padding[0]
    }
    pub fn right(&self) -> f32 {
        self.padding[1]
    }
    pub fn bottom(&self) -> f32 {
        self.padding[2]
    }
    pub fn left(&self) -> f32 {
        self.padding[3]
    }
}

pub fn convert_01_to_color(n: &[f32; 4]) -> Color {
    Color::rgba((n[0] * 255.0) as u8, (n[1] * 255.0) as u8, (n[2] * 255.0) as u8, (n[3] * 255.0) as u8)
}

pub fn is_point_in_circle(point: &[f32; 2], origin: [f32; 2], radius: f32) -> bool {
    ((point[0] - origin[0]).powf(2.0) + (point[1] - origin[1]).powf(2.0)).sqrt() < radius
}

pub fn is_point_in_rect(point: &[f32; 2], center: &[f32; 2], size: &[f32; 2], rotation: f32, corners: &[f32; 4]) -> bool {
    // corners order: top-left, top-right, bottom-right, bottom-left

    let dx = point[0] - center[0];
    let dy = point[1] - center[1];
    let radians = rotation.to_radians();
    let cos = radians.cos();
    let sin = radians.sin();
    let rx = dx * cos + dy * sin;
    let ry = -dx * sin + dy * cos;
    let hw = size[0] / 2.0;
    let hh = size[1] / 2.0;

    //bounding check
    if rx < -hw || rx > hw || ry < -hh || ry > hh {
        return false;
    }

    //watch me start crying

    if rx < 0.0 && ry < 0.0 {
        // top left
        if rx < -hw + corners[0] && ry < -hh + corners[0] {
            return is_point_in_circle(&[rx, ry], [-hw + corners[0], -hh + corners[0]], corners[0]);
        }
    } else if rx >= 0.0 && ry < 0.0 {
        // top right
        if rx > hw - corners[1] && ry < -hh + corners[1] {
            return is_point_in_circle(&[rx, ry], [hw - corners[1], -hh + corners[1]], corners[1]);
        }
    } else if rx >= 0.0 && ry >= 0.0 {
        // bottom right
        if rx > hw - corners[2] && ry > hh - corners[2] {
            return is_point_in_circle(&[rx, ry], [hw - corners[2], hh - corners[2]], corners[2]);
        }
    } else {
        // bottom left
        if rx < -hw + corners[3] && ry > hh - corners[3] {
            return is_point_in_circle(&[rx, ry], [-hw + corners[3], hh - corners[3]], corners[3]);
        }
    }

    true
}