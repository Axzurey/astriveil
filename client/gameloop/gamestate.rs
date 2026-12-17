use nalgebra::Point3;
use shared::{loaders::{model_bin::ModelBin, texture_bin::TextureBin}, world::entities::zimzam::ZimZam};

use crate::{gameloop::{entitybin::EntityBin, screens::registerscreen::RegisterScreen, world::World}, nominal::camera::Camera, ui::{components::element::ElementEvent, state::UIState}};

#[derive(Clone, PartialEq)]
pub enum UIElementEvent {
    RegisterAccount,
    LoginAccount
}
impl ElementEvent for UIElementEvent {}

pub struct WorldState {
    pub world: World,
    pub camera: Camera,
    pub entity_bin: EntityBin,
    pub screen_holder: ScreenHolder
}

pub struct ScreenHolder {
    pub register_screen: RegisterScreen
}

impl ScreenHolder {
    pub fn new(uistate: &mut UIState<UIElementEvent>) -> Self {
        Self {
            register_screen: RegisterScreen::new(uistate)
        }
    }
}

pub enum GameState {
    MainMenu,
    WorldSelect,
    InWorld(WorldState)
}

impl GameState {
    pub fn join_new_world(aspect_ratio: f32, fov: f32, device: &wgpu::Device, layout: &wgpu::BindGroupLayout, texture_bin: &TextureBin, model_bin: &ModelBin, uistate: &mut UIState<UIElementEvent>) -> Self {
        let world = World::create_new(device, texture_bin);
        let camera = Camera::new(Point3::new(15., 100., 0.), 0., 0., aspect_ratio, fov, device, layout);

        let mut entity_bin = EntityBin::new();

        let zim = ZimZam::new(device, model_bin, "zimzam".to_string());

        entity_bin.add_entity(zim);

        GameState::InWorld(WorldState {
            world,
            camera,
            entity_bin,
            screen_holder: ScreenHolder::new(uistate)
        })
    }
}