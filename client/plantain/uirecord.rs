use crate::plantain::{elements::{element::{DimD2, ElementStyle, UiElement}, screen::{Screen, UiID, UiLayer}, textbutton::TextButton, textbox::TextBox}, render_queue::UiRenderQueue};

enum UIScreenState {
    None,
    MainMenu {
        server_select_button: UiID,
        server_select_input: UiID
    }
}

pub struct UiRecord {
    //main menu
    screen_state: UIScreenState
}

fn create_main_menu_state(ui_renderqueue: &mut UiRenderQueue, screen: &mut Screen) -> UIScreenState {
    let mut textbox = TextBox::new(&mut ui_renderqueue.font_system);
    textbox.set_layer(UiLayer::Menu);
    textbox.set_base_style(ElementStyle {
        background_color: [0.13, 0.13, 0.16, 1.0].into(),
        color: [0.4, 0.4, 0.46, 1.0].into(),
        corner_radius: [8., 8., 8., 8.].into(),
        border_thickness: 1.5.into(),
        position: DimD2::new(0.5, 0.5, -56.0, 0.0).into(),
        size: DimD2::from_offset(320., 54.).into(),
        ..Default::default()
    });
    textbox.hover_style = ElementStyle {
        background_color: [0.17, 0.17, 0.21, 1.0].into(),
        color: [0.55, 0.55, 0.62, 1.0].into(),
        corner_radius: [8., 8., 8., 8.].into(),
        border_thickness: 1.5.into(),
        position: DimD2::new(0.5, 0.5, -56.0, 0.0).into(),
        size: DimD2::from_offset(320., 54.).into(),
        ..Default::default()
    };
    textbox.set_text_size(18.);
    textbox.set_line_height(22.);
    textbox.set_text_align_x(glyphon::cosmic_text::Align::Left);
    textbox.set_text_align_y(glyphon::cosmic_text::Align::Center);

    let mut button = TextButton::new(&mut ui_renderqueue.font_system);
    button.set_text("Connect");
    button.set_layer(UiLayer::Menu);
    button.set_base_style(ElementStyle {
        background_color: [0.36, 0.55, 0.95, 1.0].into(),
        color: [1.0, 1.0, 1.0, 1.0].into(),
        border_thickness: 0.0.into(),
        corner_radius: [6., 6., 6., 6.].into(),
        size: DimD2::from_offset(100., 54.).into(),
        position: DimD2::new(0.5, 0.5, 166.0, 0.0).into(),
        ..Default::default()
    });
    button.hover_style = ElementStyle {
        background_color: [0.44, 0.62, 1.0, 1.0].into(),
        color: [1.0, 1.0, 1.0, 1.0].into(),
        border_thickness: 0.0.into(),
        corner_radius: [6., 6., 6., 6.].into(),
        size: DimD2::from_offset(100., 54.).into(),
        position: DimD2::new(0.5, 0.5, 166.0, 0.0).into(),
        ..Default::default()
    };
    button.set_text_size(18.);
    button.set_line_height(22.);
    button.set_text_align_x(glyphon::cosmic_text::Align::Center);
    button.set_text_align_y(glyphon::cosmic_text::Align::Center);

    let bh = screen.add_child(button);
    let th = screen.add_child(textbox);

    UIScreenState::MainMenu { server_select_button: bh, server_select_input: th }
}

impl UiRecord {
    pub fn new(ui_renderqueue: &mut UiRenderQueue, ui_screen: &mut Screen) -> Self {
        Self {
            screen_state: create_main_menu_state(ui_renderqueue, ui_screen)
        }
    }
}