use taffy::{Rect, Size, Style, style_helpers::length};

use crate::ui::{components::element::UIElementHandle, state::UIEvent};

use super::super::{components::{element::{ElementEvent, ElementStyle, TextObject, UIComponent, UIElement}, frame::Frame, textbox::TextBox, textlabel::TextLabel}, state::UIState};
pub struct ElementSpec<E: ElementEvent> {
    pub element: UIElement<E>,
    pub children: Vec<ElementSpec<E>>,
}

pub struct ElementBuilder<C: UIComponent + 'static, E: ElementEvent> {
    component: C,
    element_style: ElementStyle,
    constraint_style: Style,
    children: Vec<ElementSpec<E>>,
    children_handles: Vec<UIElementHandle>,
    events: Vec<(UIEvent, E)>
}

impl<C: UIComponent + 'static, E: ElementEvent> ElementBuilder<C, E> {
    pub fn new(component: C) -> Self {
        Self { 
            component, 
            element_style: ElementStyle::default(),
            children: Vec::new(),
            constraint_style: Style {
                position: taffy::Position::Absolute,
                inset: Rect {
                    left: length(50.0),
                    top: length(100.0),
                    bottom: length(0.),
                    right: length(0.)
                },
                size: Size {
                    width: length(100.),
                    height: length(100.)
                },
                ..Default::default()
            },
            children_handles: Vec::new(),
            events: Vec::new()
        }
    }

    pub fn constraint_style(mut self, s: Style) -> Self {
        self.constraint_style = s;
        self
    }

    pub fn event(mut self, trigger: UIEvent, event: E) -> Self {
        self.events.push((trigger, event));
        self
    }

    pub fn element_style(mut self, s: ElementStyle) -> Self {
        self.element_style = s;
        self
    }

    pub fn child(mut self, c: impl Into<ElementSpec<E>>) -> Self {
        self.children.push(c.into());
        self
    }
    pub fn child_handle(mut self, c: UIElementHandle) -> Self {
        self.children_handles.push(c);
        self
    }
}

impl<C: UIComponent + 'static, E: ElementEvent> From<ElementBuilder<C, E>> for ElementSpec<E> {
    fn from(mut b: ElementBuilder<C, E>) -> Self {
        let mut element = UIElement::new(b.element_style, b.constraint_style, Vec::new(), Box::new(b.component));
        element.get_children_mut().append(&mut b.children_handles);
        b.events.into_iter().for_each(|(q, e)| {
            element.set_event(q, e);
        });
        ElementSpec {
            element,
            children: b.children,
        }
    }
}

pub fn textlabel<E: ElementEvent>(text: impl Into<String>) -> ElementBuilder<TextLabel, E> {
    ElementBuilder::new(TextLabel::new(TextObject::Text(text.into())))
}

pub fn textlabel_with<E: ElementEvent>(
    text: impl Into<String>,
    modify: impl FnOnce(&mut TextLabel),
) -> ElementBuilder<TextLabel, E> {
    let mut label = TextLabel::new(TextObject::Text(text.into()));
    modify(&mut label);
    ElementBuilder::new(label)
}

pub fn frame<E: ElementEvent>() -> ElementBuilder<Frame, E> {
    ElementBuilder::new(Frame::default())
}

pub fn frame_with<E: ElementEvent>(
    modify: impl FnOnce(&mut Frame),
) -> ElementBuilder<Frame, E> {
    let mut frame = Frame::default();
    modify(&mut frame);
    ElementBuilder::new(frame)
}

pub fn textbox<E: ElementEvent>() -> ElementBuilder<TextBox, E> {
    ElementBuilder::new(TextBox::new())
}

pub fn textbox_with<E: ElementEvent>(
    modify: impl FnOnce(&mut TextBox),
) -> ElementBuilder<TextBox, E> {
    let mut textbox = TextBox::new();
    modify(&mut textbox);
    ElementBuilder::new(textbox)
}