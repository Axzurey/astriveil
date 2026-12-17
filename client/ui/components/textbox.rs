use cosmic_text::{Align, Attrs, Buffer, FontSystem, Metrics, Wrap};
use taffy::Size;
use winit::{event::ElementState, keyboard::{Key, NamedKey}};

use super::super::{components::element::{ElementStyle, RenderInfo, TextObject, UIComponent, UIEventResponse}, helpers::draw::{DrawCall, TextLayoutData}, state::KeyboardUpdateEvent};

pub struct TextBox {
    text: TextObject,
    buffer: Buffer,
    pub multiline: bool,
    raw_text: String,
    pub text_align_x: Align,
    pub text_align_y: Align,
    pub text_padding: f32,
    pub submit_on_enter: bool,
}
impl TextBox {
    pub fn new() -> Self {
        Self {
            text: TextObject::Text(String::new()),
            buffer: Buffer::new_empty(Metrics::new(12., 12.)),
            raw_text: String::new(),
            multiline: true,
            text_align_x: Align::Left,
            text_align_y: Align::Center,
            text_padding: 5.,

            submit_on_enter: true
        }
    }
    fn set_text(&mut self, text: TextObject) {
        self.text = text;
    }
    fn get_text(&self) -> &TextObject {
        &self.text
    }
}

impl UIComponent for TextBox {
    fn update(&mut self, updateinfo: &mut super::element::UpdateInfo) {
        self.text = TextObject::Text(self.raw_text.clone());
        self.buffer.set_metrics(Metrics::new(updateinfo.style.text_size, updateinfo.style.text_size * 1.2));
        self.buffer.set_size(
            Some(updateinfo.absolute_size[0] - updateinfo.style.border_thickness * 2.0),
            Some(updateinfo.absolute_size[1] - updateinfo.style.border_thickness * 2.0)
        );
        self.buffer.set_wrap(Wrap::Word);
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
        self.buffer.shape_until_scroll(updateinfo.font_system, false);
    }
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
        if state.input_state.is_button_pressed(&winit::event::MouseButton::Left) {
            UIEventResponse::TakeFocus
        }
        else {
            UIEventResponse::Consume
        }
    }
    fn key_event(&mut self, event: KeyboardUpdateEvent, state: super::super::state::UpdateState) -> UIEventResponse {
        if event.event.state != ElementState::Pressed {return UIEventResponse::None};
        match event.event.logical_key {
            Key::Named(NamedKey::Escape) => {
                UIEventResponse::DropFocus
            },
            Key::Named(NamedKey::Enter) => {
                self.raw_text.push_str("\n");
                UIEventResponse::Consume
            },
            Key::Named(NamedKey::Space) => {
                self.raw_text.push_str(" ");
                UIEventResponse::Consume
            },
            Key::Named(NamedKey::Tab) => {
                self.raw_text.push_str("\t");
                UIEventResponse::Consume
            },
            Key::Named(NamedKey::Backspace) | Key::Named(NamedKey::Delete) => {
                self.raw_text.pop();
                UIEventResponse::Consume
            }
            Key::Character(s) => {
                self.raw_text.push_str(&s);
                UIEventResponse::Consume
            },
            _ => {
                UIEventResponse::None
            }
        }
    }
    fn measure_content(
        &mut self,
        font_system: &mut FontSystem,
        layout_input: taffy::LayoutInput,
        element_style: ElementStyle,
        _style: &taffy::Style,
    ) -> Size<f32> {
        let text_size = element_style.text_size;
        let line_height = text_size * 1.2;

        self.buffer.set_metrics(Metrics::new(text_size, line_height));

        let available_width = layout_input.known_dimensions.width
            .or_else(|| match layout_input.available_space.width {
                taffy::AvailableSpace::Definite(width) => Some(width),
                _ => None,
            });

        let horizontal_padding =
            element_style.border_thickness * 2.0 + self.text_padding * 2.0;

        let vertical_padding =
            element_style.border_thickness * 2.0 + self.text_padding * 2.0;

        self.buffer.set_size(
            available_width.map(|w| (w - horizontal_padding).max(0.)),
            None,
        );

        self.buffer.set_wrap(Wrap::Word);

        self.text = TextObject::Text(self.raw_text.clone());

        self.buffer.set_text(
            &self.raw_text,
            &Attrs::new(),
            cosmic_text::Shaping::Advanced,
            None,
        );

        self.buffer.shape_until_scroll(font_system, false);

        let mut width: f32 = 0.;
        let mut line_count = 0;

        for run in self.buffer.layout_runs() {
            width = width.max(run.line_w);
            line_count += 1;
        }

        let height = line_count.max(1) as f32 * line_height;

        Size {
            width: width.max(160.) + horizontal_padding,
            height: height + vertical_padding,
        }
    }
    // fn measure_content(&mut self, font_system: &mut FontSystem, style: &ElementStyle) -> [f32; 2] {
    //     self.text = TextObject::Text(self.raw_text.clone());
    //     self.buffer.set_metrics(Metrics::new(style.text_size, style.text_size * 1.2));
    //     self.buffer.set_size(None, None);
    //     match &self.text {
    //         TextObject::Rich(content) => {
    //             let mut index = 0;
    //             self.buffer.set_rich_text(content.iter().map(|f| {
    //                 let out = (f.0.as_str(), Attrs::new().metadata(index));
    //                 index += 1;
    //                 out
    //             }), &Attrs::new(), cosmic_text::Shaping::Advanced, None);
    //         },
    //         TextObject::Text(text) => {
    //             self.buffer.set_text(&text, &Attrs::new(), cosmic_text::Shaping::Advanced, None);
    //         }
    //     }
    //     self.buffer.shape_until_scroll(font_system, false);
        
    //     let mut width: f32 = 0.0;
    //     let mut line_count: usize = 0;
    //     for run in self.buffer.layout_runs() {
    //         width = width.max(run.line_w);
    //         line_count += 1;
    //     }
    //     let height = line_count as f32 * self.buffer.metrics().line_height;
    //     [width, height]
    // }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}