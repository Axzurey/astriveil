use std::collections::{HashMap, VecDeque};

use cosmic_text::{FontSystem, SwashCache};
use slotmap::SlotMap;
use taffy::{Style, TaffyTree};
use winit::event::{ElementState, KeyEvent, MouseButton, WindowEvent};
use winit::keyboard::{KeyCode, PhysicalKey};
use super::atlas::GlyphAtlas;
use super::components::element::{ElementEvent, UIElement, UIElementHandle, UIEventResponse, is_point_in_rect};
use super::helpers::constraints::{layout_elements, update_elements};
use super::helpers::create::ElementSpec;
use super::renderer::Renderer;

#[derive(Debug)]
pub struct InputState<'a> {
    keymap: &'a HashMap<KeyCode, ()>,
    mousemap: &'a HashMap<MouseButton, ()>,
}

impl<'a> InputState<'a> {
    pub fn new(keymap: &'a HashMap<KeyCode, ()>, mousemap: &'a HashMap<MouseButton, ()>,) -> Self {
        Self {
            keymap,
            mousemap
        }
    }
    pub fn is_button_pressed(&self, button: &MouseButton) -> bool {
        self.mousemap.contains_key(button)
    }
    pub fn is_key_pressed(&self, key: &KeyCode) -> bool {
        self.keymap.contains_key(key)
    }
}

#[derive(Debug)]
pub struct UpdateState<'a> {
    pub is_hovered: bool,
    pub is_focused: bool,
    pub input_state: &'a InputState<'a>,
    pub mouse_location: [f32; 2]
}

#[derive(Debug)]
pub struct KeyboardUpdateEvent {
    pub event: KeyEvent
}

use bitflags::bitflags;

bitflags! {
    #[derive(Clone, Copy, PartialEq, Eq)]
    pub struct UIEventMask: u32 {
        const CLICKED = 1 << 0;
        const MOUSE_DOWN = 1 << 1;
        const MOUSE_UP = 1 << 2;
        const FOCUS_GAINED = 1 << 3;
        const FOCUS_LOST = 1 << 4;
        const HOVER_ENTER = 1 << 5;
        const HOVER_LOST = 1 << 6;
    }
}

#[derive(PartialEq, Eq, Hash, Debug)]
pub enum UIEvent {
    Clicked(MouseButton),
    MouseDown(MouseButton),
    MouseUp(MouseButton),
    FocusGained,
    FocusLost,
    HoverEnter,
    HoverLost,
}

pub enum StateEvent<E: ElementEvent> {
    UIEvent(UIEvent, UIElementHandle),
    ElementEvent(E, UIElementHandle)
}

pub struct ElementStore<E: ElementEvent> {
    pub element: UIElement<E>,
    pub taffy_node: taffy::NodeId
}

pub struct UIState<E: ElementEvent> {
    hovered: Option<UIElementHandle>,
    pressed: HashMap<MouseButton, UIElementHandle>,
    focused: Option<UIElementHandle>,

    pub elements: SlotMap<UIElementHandle, ElementStore<E>>,
    pub children: Vec<UIElementHandle>,
    screen_dims: [f32; 2],
    renderer: Renderer,
    
    mouse_location: [f32; 2],
    keymap: HashMap<KeyCode, ()>,
    mousemap: HashMap<MouseButton, ()>,
    font_system: FontSystem,
    swash_cache: SwashCache,
    atlas: GlyphAtlas,

    events: VecDeque<StateEvent<E>>,
    taffy: taffy::TaffyTree<UIElementHandle>
}

impl<E: ElementEvent> UIState<E> {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, texture_format: wgpu::TextureFormat, screen_dims: [f32; 2]) -> Self {
        let font_system = FontSystem::new();
        let swash_cache = SwashCache::new();
        let atlas = GlyphAtlas::new(device, 512);
        
        Self {
            hovered: None,
            pressed: HashMap::new(),
            focused: None,
            elements: SlotMap::with_key(),
            children: Vec::new(),
            screen_dims,
            renderer: Renderer::new(device, queue, &atlas, texture_format, screen_dims[0], screen_dims[1]),
            mouse_location: [0.0, 0.0],
            keymap: HashMap::new(),
            mousemap: HashMap::new(),
            font_system,
            swash_cache,
            atlas,
            events: VecDeque::new(),
            taffy: TaffyTree::new()
        }
    }
    pub fn get_with_handle(&mut self, handle: UIElementHandle) -> Option<&mut ElementStore<E>> {
        self.elements.get_mut(handle)
    }
    pub fn handle_mouse_move(&mut self, new_location: [f32; 2]) {
        self.mouse_location = new_location;
    }
    pub fn handle_resize(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, new_size: [f32; 2]) {
        self.screen_dims = new_size;
        self.renderer.resize(device, queue, new_size);
    }
    fn trigger_element_event(&mut self, event: UIEvent, handle: UIElementHandle) {
        if let Some(element) = self.elements.get(handle) {
            if let Some(e) = element.element.get_event(event) {
                self.events.push_back(StateEvent::ElementEvent(e.clone(), handle));
            }
        };
    }
    pub fn handle_key_event(&mut self, event: KeyEvent) -> bool {
        match event.physical_key {
            PhysicalKey::Code(k) => {
                if event.state == ElementState::Pressed {
                    self.keymap.insert(k, ());
                }
                else {
                    self.keymap.remove(&k);
                }
                if let Some(focused) = self.focused {
                    if let Some(element) = self.elements.get_mut(focused) {
                        return match element.element.component_mut().key_event(KeyboardUpdateEvent {event}, UpdateState {
                            is_focused: true,
                            is_hovered: self.hovered.map_or(false, |e| e == focused),
                            input_state: &InputState::new(&self.keymap, &self.mousemap),
                            mouse_location: self.mouse_location
                        }) {
                            UIEventResponse::Consume => true,
                            UIEventResponse::DropFocus => {
                                self.change_focused(None);
                                false
                            },
                            UIEventResponse::None | UIEventResponse::TakeFocus => {
                                //takefocus should not do anything, since the element already has focus.
                                false
                            }
                        }
                    }
                    else {
                        self.change_focused(None);
                        return false
                    }
                }
                false
            },
            _ => false
        }
    }
    fn change_focused(&mut self, new: Option<UIElementHandle>) {
        if self.focused == new {
            return;
        }
        if let Some(old) = self.focused {
            self.events.push_back(StateEvent::UIEvent(UIEvent::FocusLost, old));
        }
        if let Some(n) = new {
            self.events.push_back(StateEvent::UIEvent(UIEvent::FocusGained, n));
        }
        self.focused = new;
    }
    fn change_hovered(&mut self, new: Option<UIElementHandle>) {
        if self.hovered == new {
            return;
        }
        if let Some(old) = self.hovered {
            self.events.push_back(StateEvent::UIEvent(UIEvent::HoverLost, old));
            self.trigger_element_event(UIEvent::HoverLost, old);
        }
        if let Some(n) = new {
            self.events.push_back(StateEvent::UIEvent(UIEvent::HoverEnter, n));
            self.trigger_element_event(UIEvent::HoverEnter, n);
        }
        self.hovered = new;
    }
    pub fn handle_mouse_event(&mut self, state: ElementState, button: MouseButton) -> bool {
        match state {
            ElementState::Pressed => { self.mousemap.insert(button, ()); }
            ElementState::Released => { self.mousemap.remove(&button); }
        }

        if state == ElementState::Released {
            if let Some(p) = self.pressed.remove(&button) {
                self.trigger_element_event(UIEvent::MouseUp(button), p);
                if self.hovered == Some(p) {
                    self.trigger_element_event(UIEvent::Clicked(button), p);
                }
            }
        }

        let Some(me) = self.hovered else { return false };

        if state == ElementState::Pressed {
            self.pressed.insert(button, me);
            self.trigger_element_event(UIEvent::MouseDown(button), me);
        }

        if let Some(element) = self.elements.get_mut(me) {
            let ustate = UpdateState {
                is_focused: self.focused.map_or(false, |e| e == me),
                is_hovered: true,
                input_state: &InputState::new(&self.keymap, &self.mousemap),
                mouse_location: self.mouse_location
            };
            match element.element.component_mut().mouse_event(ustate) {
                UIEventResponse::TakeFocus => {
                    self.change_focused(Some(me));
                    true
                },
                UIEventResponse::DropFocus => {
                    if self.hovered.map_or(false, |e| e == me) {
                        self.change_focused(None);
                        true
                    }
                    else {
                        false
                    }
                },
                UIEventResponse::Consume => {true},
                UIEventResponse::None => {false}
            }
        }
        else {
            false
        }
    }
    /**
     * returns whether or not the function consumed the event
     */
    pub fn window_event(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, event: winit::event::WindowEvent) -> bool {
        match event {
            WindowEvent::Resized(size) => {
                self.handle_resize(device, queue, [size.width as f32, size.height as f32]);
                true
            },
            WindowEvent::CursorMoved { device_id: _, position } => {
                self.handle_mouse_move([position.x as f32, position.y as f32]);
                true
            },
            WindowEvent::KeyboardInput { device_id: _, event, is_synthetic: _ } => {
                self.handle_key_event(event)
            },
            WindowEvent::MouseInput { device_id, state, button } => {
                self.handle_mouse_event(state, button)
            }
            WindowEvent::ModifiersChanged(_new_modifiers) => {
                false
            }
            _ => false
        }
    }

    fn hit_test_recursive(
        &self,
        id: UIElementHandle,
        point: [f32; 2],
    ) -> Option<UIElementHandle> {
        let element = &self.elements[id].element;

        for &child_id in element.get_children().iter().rev() {
            if let Some(hit) = self.hit_test_recursive(child_id, point) {
                return Some(hit); //descendant already claimed hit (check deepest to shallowest)
            }
        }

        let pos = element.absolute_position();
        let size = element.absolute_size();

        if is_point_in_rect(&point, &[pos[0] + size[0] / 2.0, pos[1] + size[1] / 2.0], &size, element.element_style().rotation, &element.element_style().corners) {
            return Some(id)
        }

        None
    }

    pub fn update(&mut self) {
        layout_elements(&mut self.font_system, &mut self.elements, &self.children, self.screen_dims, &mut self.taffy).unwrap();

        //hover test
        let mut hovered: Option<UIElementHandle> = None;
        for &id in self.children.iter().rev() {
            hovered = self.hit_test_recursive(id, self.mouse_location);
        }
        self.change_hovered(hovered);

        update_elements(&mut self.font_system, &mut self.elements, &self.taffy);
    }

    pub fn get_events(&mut self) -> &mut VecDeque<StateEvent<E>> {
        &mut self.events
    }

    pub fn add_element(
        &mut self,
        spec: impl Into<ElementSpec<E>>,
    ) -> UIElementHandle {
        let spec = spec.into();

        let ids: Vec<_> = spec.children
            .into_iter()
            .map(|child| self.add_element(child))
            .collect();

        //the children_handles are already taken care of in the .into

        let mut element = spec.element;
        element.get_children_mut().append(&mut ids.clone());

        let children: Vec<_> = element
            .get_children_mut()
            .iter()
            .map(|id| self.elements[*id].taffy_node)
            .collect();

        let handle = self.elements.insert_with_key(|handle| {
            let node = self.taffy.new_leaf_with_context(
                Style::default(),
                handle,
            ).unwrap();

            ElementStore {
                element,
                taffy_node: node,
            }
        });

        let node = self.elements[handle].taffy_node;

        self.taffy.set_children(node, &children).unwrap();

        self.taffy.set_style(node, self.elements[handle].element.constraint_style().clone()).unwrap();

        handle
    }

    pub fn set_root(&mut self, handle: UIElementHandle) {
        self.children.push(handle);
    }

    pub fn render(
        &mut self, 
        device: &wgpu::Device, 
        queue: &wgpu::Queue, 
        output_texture: &mut wgpu::SurfaceTexture,
        output_view: &wgpu::TextureView,
        encoder: &mut wgpu::CommandEncoder
    ) {
        self.renderer.draw(
            device, 
            queue, 
            output_texture, 
            output_view, 
            encoder, 
            self.screen_dims, 
            &mut self.elements, 
            &mut self.children, 
            &mut self.font_system,
            &mut self.swash_cache,
            &mut self.atlas,
            &self.taffy
        );
    }
}