use cosmic_text::FontSystem;
use slotmap::SlotMap;
use taffy::{AvailableSpace, LayoutOutput, Size, TaffyTree};

use super::super::{components::element::{ElementEvent, UIElement, UIElementHandle, UpdateInfo}, state::ElementStore};

pub fn update_elements<E: ElementEvent>(
    font_system: &mut FontSystem,
    elements: &mut SlotMap<UIElementHandle, ElementStore<E>>,
    tree: &TaffyTree<UIElementHandle>
) {
    for element in elements.values_mut() {
        let mut updateinfo = UpdateInfo {
            font_system,
            absolute_position: element.element.absolute_position(),
            absolute_size: element.element.absolute_size(),
            style: element.element.element_style().clone(),
            taffy_style: element.element.constraint_style().clone(),
            layout: tree.layout(element.taffy_node).expect("Node is not on the taffy tree :(")
        };
        element.element.component_mut().update(&mut updateinfo);
    }
}

pub fn layout_elements<E: ElementEvent>(
    font_system: &mut FontSystem,
    elements: &mut SlotMap<UIElementHandle, ElementStore<E>>,
    top_level: &[UIElementHandle],
    screen_size: [f32; 2],
    tree: &mut TaffyTree<UIElementHandle>,
) -> Result<(), taffy::TaffyError> {
    for handle in top_level {
        let Some(element) = elements.get(*handle) else {
            continue;
        };

        tree.compute_layout(element.taffy_node, Size {
            width: AvailableSpace::Definite(screen_size[0]),
            height: AvailableSpace::Definite(screen_size[1]),
        })?;

        // tree.compute_layout_with_measure(
        //     element.taffy_node,
        //     Size {
        //         width: AvailableSpace::Definite(screen_size[0]),
        //         height: AvailableSpace::Definite(screen_size[1]),
        //     },
        //     |input, _node_id, node_context, style| {
        //         let Some(handle) = node_context else {
        //             return LayoutOutput::from_outer_size(Size::ZERO);
        //         };

        //         let Some(element) = elements.get_mut(*handle) else {
        //             return LayoutOutput::from_outer_size(Size::ZERO);
        //         };

        //         let element_style = element.element.element_style().clone();

        //         let measured = element.element.component_mut().measure_content(
        //             font_system,
        //             input,
        //             element_style,
        //             style
        //         );

        //         let size = Size {
        //             width: input.known_dimensions.width.unwrap_or(measured.width),
        //             height: input.known_dimensions.height.unwrap_or(measured.height),
        //         };

        //         LayoutOutput::from_outer_size(size)
        //     }
        // )?;
    }

    for &handle in top_level {
        apply_layout(
            handle,
            [0.0, 0.0],
            elements,
            tree,
        )?;
    }

    Ok(())
}

fn apply_layout<E: ElementEvent>(
    handle: UIElementHandle,
    parent_position: [f32; 2],
    elements: &mut SlotMap<UIElementHandle, ElementStore<E>>,
    tree: &TaffyTree<UIElementHandle>,
) -> Result<(), taffy::TaffyError> {
    let (position, size, children) = {
        let element = &elements[handle];
        let layout = tree.layout(element.taffy_node)?;

        (
            [
                parent_position[0] + layout.location.x,
                parent_position[1] + layout.location.y,
            ],
            [layout.size.width, layout.size.height],
            element.element.get_children().to_vec(),
        )
    };

    let element = &mut elements[handle].element;

    element.set_absolute_position(position);
    element.set_absolute_size(size);

    for child in children {
        apply_layout(child, position, elements, tree)?;
    }

    Ok(())
}