use cosmic_text::Align;
use taffy::{AlignItems, Display, FlexDirection, JustifyContent, Rect, Size, Style, style_helpers::{auto, length, percent}};
use winit::event::MouseButton;

use crate::{gameloop::gamestate::UIElementEvent, ui::{components::element::{ElementStyle, UIElementHandle}, helpers::{color4::Color4, create::{frame, textbox, textlabel, textlabel_with}}, state::{UIEvent, UIState}}};

pub struct RegisterScreen {
    pub username_field: UIElementHandle,
    pub password_field: UIElementHandle,
    pub login_button: UIElementHandle,
    pub register_button: UIElementHandle,
    pub ip_field: UIElementHandle,
    pub background: UIElementHandle
}

impl RegisterScreen {
    pub fn new(uistate: &mut UIState<UIElementEvent>) -> Self {

        let ip_field = uistate.add_element(
            textbox()
                .constraint_style(Style {
                    size: Size {
                        width: percent(1.),
                        height: length(48.),
                    },
                    ..Default::default()
                })
                .element_style(ElementStyle {
                    color: Color4::static_color([1., 1., 1., 1.]),
                    background_color: Color4::static_color([0.188, 0.22, 0.314, 1.]),
                    border_color: Color4::static_color([0.357, 0.651, 0.69, 1.]),
                    border_thickness: 3.,
                    text_size: 24.,
                    ..Default::default()
                })
        );

        let username_field = uistate.add_element(
            textbox()
                .constraint_style(Style {
                    size: Size {
                        width: percent(1.),
                        height: length(48.),
                    },
                    ..Default::default()
                })
                .element_style(ElementStyle {
                    color: Color4::static_color([1., 1., 1., 1.]),
                    background_color: Color4::static_color([0.188, 0.22, 0.314, 1.]),
                    border_color: Color4::static_color([0.357, 0.651, 0.69, 1.]),
                    border_thickness: 3.,
                    text_size: 24.,
                    ..Default::default()
                })
        );

        let password_field = uistate.add_element(
            textbox()
                .constraint_style(Style {
                    size: Size {
                        width: percent(1.),
                        height: length(48.),
                    },
                    ..Default::default()
                })
                .element_style(ElementStyle {
                    color: Color4::static_color([1., 1., 1., 1.]),
                    background_color: Color4::static_color([0.188, 0.22, 0.314, 1.]),
                    border_color: Color4::static_color([0.357, 0.651, 0.69, 1.]),
                    border_thickness: 3.,
                    text_size: 24.,
                    ..Default::default()
                })
        );

        let register_button = uistate.add_element(
            textlabel_with("register", |label| {
                label.text_align_y = Align::Center;
                label.text_align_x = Align::Center;
            })
                .constraint_style(Style {
                    size: Size {
                        width: percent(0.45),
                        height: length(48.),
                    },
                    ..Default::default()
                })
                .element_style(ElementStyle {
                    color: Color4::static_color([1., 1., 1., 1.]),
                    background_color: Color4::static_color([0.173, 0.318, 0.761, 1.]),
                    border_color: Color4::static_color([0.82, 1.0, 0.533, 1.]),
                    border_thickness: 3.,
                    text_size: 24.,
                    ..Default::default()
                })
                .event(UIEvent::Clicked(MouseButton::Left), UIElementEvent::RegisterAccount),
        );

        let login_button = uistate.add_element(
            textlabel_with("login", |label| {
                label.text_align_y = Align::Center;
                label.text_align_x = Align::Center;
            })
                .constraint_style(Style {
                    size: Size {
                        width: percent(0.45),
                        height: length(48.),
                    },
                    ..Default::default()
                })
                .element_style(ElementStyle {
                    color: Color4::static_color([1., 1., 1., 1.]),
                    background_color: Color4::static_color([0.173, 0.318, 0.761, 1.]),
                    border_color: Color4::static_color([0.82, 1.0, 0.533, 1.]),
                    border_thickness: 3.,
                    text_size: 24.,
                    ..Default::default()
                })
                .event(UIEvent::Clicked(MouseButton::Left), UIElementEvent::LoginAccount),
        );

        let action_frame = uistate.add_element(
            frame()
                .child_handle(register_button)
                .child_handle(login_button)
                .constraint_style(Style {
                    display: Display::Flex,
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SPACE_BETWEEN,
                    align_items: AlignItems::CENTER,
                    size: Size {
                        width: percent(1.),
                        height: auto(),
                    },
                    ..Default::default()
                })
                .element_style(ElementStyle {
                    background_color: Color4::static_color([0., 0., 0., 0.]),
                    border_thickness: 0.,
                    text_size: 24.,
                    ..Default::default()
                })
                .event(UIEvent::Clicked(MouseButton::Left), UIElementEvent::RegisterAccount),
        );

        let panel = uistate.add_element(
            frame()
                .child_handle(ip_field)
                .child_handle(username_field)
                .child_handle(password_field)
                .child_handle(action_frame)
                .constraint_style(Style {
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,

                    align_items: AlignItems::CENTER,

                    size: Size {
                        width: percent(1.),
                        height: auto(),
                    },

                    max_size: Size {
                        width: length(440.),
                        height: auto(),
                    },

                    padding: Rect {
                        left: length(32.),
                        right: length(32.),
                        top: length(32.),
                        bottom: length(32.),
                    },

                    gap: length(16.),

                    ..Default::default()
                })
                .element_style(ElementStyle {
                    background_color: Color4::static_color([0., 0., 0., 0.]),
                    ..Default::default()
                })
        );

        let center = uistate.add_element(
            frame()
                .child_handle(panel)
                .constraint_style(Style {
                    display: Display::Flex,

                    justify_content: JustifyContent::CENTER,
                    align_items: AlignItems::CENTER,

                    size: Size {
                        width: percent(1.),
                        height: percent(1.),
                    },

                    ..Default::default()
                })
                .element_style(ElementStyle {
                    background_color: Color4::static_color([0., 0., 0., 0.]),
                    ..Default::default()
                })
        );

        let background = uistate.add_element(
            frame()
                .child_handle(center)
                .constraint_style(Style {
                    size: Size {
                        width: percent(1.),
                        height: percent(1.),
                    },
                    ..Default::default()
                })
                .element_style(ElementStyle {
                    background_color: Color4::static_color([0., 0., 0., 1.]),
                    ..Default::default()
                })
        );

        uistate.set_root(background);

        Self {
            password_field,
            background,
            login_button,
            username_field,
            ip_field,
            register_button
        }
    }

    fn register_account() {

    }

    fn login_account() {
        
    }
}