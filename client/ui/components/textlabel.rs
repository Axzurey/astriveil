use cosmic_text::{Align, Attrs, Buffer, FontSystem, Metrics};
use taffy::Size;
use winit::event::MouseButton;

use super::super::{components::element::{ElementStyle, RenderInfo, TextObject, UIComponent, UIEventResponse}, helpers::draw::{DrawCall, TextLayoutData}};

pub struct TextLabel {
    text: TextObject,
    buffer: Buffer,
    pub text_align_x: Align,
    pub text_align_y: Align,
    pub text_padding: f32,
}
impl TextLabel {
    pub fn new(text: TextObject) -> Self {
        Self {
            text,
            buffer: Buffer::new_empty(Metrics::new(12., 12.)),
            text_align_x: Align::Left,
            text_align_y: Align::Center,
            text_padding: 5.,
        }
    }
    pub fn set_text(&mut self, text: TextObject) {
        self.text = text;
    }
    pub fn get_text(&self) -> &TextObject {
        &self.text
    }
}

impl UIComponent for TextLabel {
    fn render<'a>(&'a self, renderinfo: &mut RenderInfo) -> Vec<DrawCall> {
        let layout_data = TextLayoutData {
            text: &self.text,
            content_pos: [
                renderinfo.absolute_position[0] + renderinfo.style.border_thickness + self.text_padding,
                renderinfo.absolute_position[1] + renderinfo.style.border_thickness + self.text_padding
            ],
            inner_size: [
                renderinfo.absolute_size[0] - renderinfo.style.border_thickness * 2.0 - self.text_padding * 2.0,
                renderinfo.absolute_size[1] - renderinfo.style.border_thickness * 2.0 - self.text_padding * 2.0
            ],
            text_size: renderinfo.style.text_size,
            line_height: renderinfo.style.text_size * 1.2,
            align_x: self.text_align_x,
            align_y: self.text_align_y,
            color: renderinfo.style.color
        };

        vec![
            DrawCall::create_rect(renderinfo),
            DrawCall::create_glyphs(renderinfo, &self.buffer, layout_data),
        ]
    }
    fn mouse_event(&mut self, state: super::super::state::UpdateState) -> UIEventResponse {
        UIEventResponse::Consume
    }
    fn measure_content(&mut self, font_system: &mut cosmic_text::FontSystem, layout_input: taffy::LayoutInput, element_style: super::element::ElementStyle, style: &taffy::Style) -> taffy::prelude::Size<f32> {
        Size {
            width: 0.,
            height: 0.
        }
    }
    fn update(&mut self, updateinfo: &mut super::element::UpdateInfo) {
        self.buffer.set_metrics(Metrics::new(updateinfo.style.text_size, updateinfo.style.text_size * 1.2));
        self.buffer.set_size(
            Some(updateinfo.absolute_size[0] - updateinfo.style.border_thickness * 2.0),
            Some(updateinfo.absolute_size[1] - updateinfo.style.border_thickness * 2.0)
        );
        match &self.text {
            TextObject::Rich(content) => {
                let mut index = 0;
                self.buffer.set_rich_text(content.iter().map(|f| {
                    let out = (f.0.as_str(), Attrs::new().metadata(index));
                    index += 1;
                    out
                }), &Attrs::new(), cosmic_text::Shaping::Advanced, None);
            },
            TextObject::Text(text) => {
                self.buffer.set_text(&text, &Attrs::new(), cosmic_text::Shaping::Advanced, None);
            }
        }
        for line in &mut self.buffer.lines {
            line.set_align(Some(self.text_align_x));
        }
        self.buffer.shape_until_scroll(updateinfo.font_system, false);
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}