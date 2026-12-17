use std::{any::Any, collections::HashMap};

use super::super::{atlas::GlyphAtlas, helpers::{color4::Color4, draw::{ColorKey, DrawCall, GpuColor4}}, state::{KeyboardUpdateEvent, UIEvent, UIEventMask, UpdateState}};

use cosmic_text::{FontSystem, SwashCache};
use slotmap::new_key_type;
use taffy::{Layout, Rect, Size, Style, style_helpers::{auto, length}};
use wgpu::{Device, Queue};

#[derive(Debug)]
pub enum TextObject {
    Rich(Vec<(String, Color4, bool)>), //shaping metadata will be the index into this vector. 3rd arg (bool) determines if the gradient starts from the rich text run, or from the bounding box of the label
    Text(String) //uses ElementStyle.Color
}

new_key_type! {
    pub struct UIElementHandle;
}

#[derive(Clone, Copy)]
pub struct ElementStyle {
    pub color: Color4,
    pub background_color: Color4,
    pub text_size: f32,
    pub corners: [f32; 4],
    pub border_color: Color4,
    pub border_thickness: f32,
    pub rotation: f32,
    pub border_placement: BorderPlacement
}

#[derive(Clone, Copy)]
pub enum BorderPlacement {
    Inside = 0,
    Outside = 1,
    Center = 2
}

impl Default for ElementStyle {
    fn default() -> Self {
        Self {
            color: Color4::default(),
            background_color: Color4::static_color([1., 0., 0., 1.]),
            border_color: Color4::static_color([1., 0., 1., 1.]),
            border_placement: BorderPlacement::Outside,
            text_size: 12.,
            corners: [5., 5., 5., 5.],
            border_thickness: 0.,
            rotation: 0.
        }
    }
}

/**
Meant to be implemented by Enums, for example, to be the outcome value of an event. 
For example, a button click can produce a Game::Start enum variant
 */
pub trait ElementEvent: PartialEq + Clone {}

pub struct UIElement<E: ElementEvent> {
    children: Vec<UIElementHandle>,
    component: Box<dyn UIComponent>,
    element_style: ElementStyle,
    constraint_style: Style,
    absolute_size: [f32; 2],
    absolute_position: [f32; 2],
    events: HashMap<UIEvent, E>,
}

impl<E: ElementEvent> UIElement<E> {
    pub fn new(
        element_style: ElementStyle,
        constraint_style: Style,
        children: Vec<UIElementHandle>,
        component: Box<dyn UIComponent>,
    ) -> Self {
        Self {
            children,
            component,
            element_style,
            absolute_size: [0.0, 0.0],
            absolute_position: [0.0, 0.0],
            events: HashMap::new(),
            constraint_style: constraint_style
        }
    }
    pub fn set_event(&mut self, event: UIEvent, res: E) {
        self.events.insert(event, res);
    }
    pub fn remove_event(&mut self, event: UIEvent) {
        self.events.remove(&event);
    }
    pub fn get_event(&self, event: UIEvent) -> Option<&E> {
        self.events.get(&event)
    }
    pub fn component(&self) -> &Box<dyn UIComponent> {
        &self.component
    }
    pub fn component_mut(&mut self) -> &mut Box<dyn UIComponent> {
        &mut self.component
    }
    pub fn element_style(&self) -> &ElementStyle {
        &self.element_style
    }
    pub fn constraint_style(&self) -> &Style {
        &self.constraint_style
    }
    pub fn get_children(&self) -> &Vec<UIElementHandle> {
        &self.children
    }
    pub fn get_children_mut(&mut self) -> &mut Vec<UIElementHandle> {
        &mut self.children
    }
    pub fn absolute_size(&self) -> [f32; 2] {
        self.absolute_size
    }
    pub fn set_absolute_size(&mut self, size: [f32; 2]) {
        self.absolute_size = size;
    }
    pub fn absolute_position(&self) -> [f32; 2] {
        self.absolute_position
    }
    pub fn set_absolute_position(&mut self, position: [f32; 2]) {
        self.absolute_position = position;
    }
}

pub struct RenderInfo<'a, 'b> {
    pub absolute_size: [f32; 2],
    pub absolute_position: [f32; 2],
    pub layout: &'a Layout,
    pub style: &'a ElementStyle,
    pub colors: &'a mut Vec<GpuColor4>,
    pub seen: &'a mut HashMap<ColorKey, u32>,
    pub font_system: &'b mut FontSystem,
    pub atlas: &'b mut GlyphAtlas,
    pub swash: &'b mut SwashCache,
    pub device: &'b Device,
    pub queue: &'b Queue,
}

pub struct UpdateInfo<'a> {
    pub absolute_size: [f32; 2],
    pub absolute_position: [f32; 2],
    pub style: ElementStyle,
    pub font_system: &'a mut FontSystem,
    pub taffy_style: Style,
    pub layout: &'a Layout
}

pub enum UIEventResponse {
    None,
    Consume,
    TakeFocus,
    DropFocus
}

pub fn try_cast_component_into<T: 'static>(component: &Box<dyn UIComponent>) -> Option<&T> {
    component.as_any().downcast_ref::<T>()
}

pub fn try_cast_component_into_mut<T: 'static>(component: &mut Box<dyn UIComponent>) -> Option<&mut T> {
    component.as_any_mut().downcast_mut::<T>()
}



pub trait UIComponent {
    fn update(&mut self, updateinfo: &mut UpdateInfo);
    fn render(&self, renderinfo: &mut RenderInfo) -> Vec<DrawCall>;

    fn key_event(&mut self, event: KeyboardUpdateEvent, state: UpdateState) -> UIEventResponse {UIEventResponse::None}
    fn mouse_event(&mut self, state: UpdateState) -> UIEventResponse {UIEventResponse::None}
    fn mouse_hover(&mut self, state: UpdateState) -> UIEventResponse {UIEventResponse::None}
    
    fn measure_content(&mut self, font_system: &mut FontSystem, layout_input: taffy::LayoutInput, element_style: ElementStyle, style: &taffy::Style) -> Size<f32>;

    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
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