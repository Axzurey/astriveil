use taffy::Size;

use super::super::{components::element::{RenderInfo, UIComponent, UIEventResponse}, helpers::draw::DrawCall};

pub struct Frame {}

impl Default for Frame {
    fn default() -> Self {
        Self {}
    }
}

impl UIComponent for Frame {
    fn render(&self, renderinfo: &mut RenderInfo) -> Vec<DrawCall> {
        vec![DrawCall::create_rect(renderinfo)]
    }
    fn update(&mut self, updateinfo: &mut super::element::UpdateInfo) {
        
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
    fn measure_content(&mut self, font_system: &mut cosmic_text::FontSystem, layout_input: taffy::LayoutInput, element_style: super::element::ElementStyle, style: &taffy::Style) -> taffy::prelude::Size<f32> {
        Size {
            width: 0.,
            height: 0.
        }
    }
}