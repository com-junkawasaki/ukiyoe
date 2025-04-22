// Components module
// Re-export individual component modules

pub mod animated_button;
pub mod basic;
pub mod custom_scrollbar;
pub mod drag_drop;
pub mod drag_drop_example;
pub mod dropdown_menu;
pub mod shader_effects;
pub mod tab_accordion_example;
pub mod texture_atlas;

// Re-exports from component modules
pub use animated_button::AnimatedButton;
pub use basic::{BasicContainer, Button, Component, LayoutType, Text};
pub use custom_scrollbar::{CustomScrollbar, ScrollOrientation, ScrollbarAppearance};
pub use drag_drop::{
    DragDataType, DragDropInteractionManager, DragOperationType, Draggable, DraggableOptions,
    DropTarget, DropTargetOptions, GridSnapSettings, MultiSelectionManager, SortableList,
    SortableListDirection,
};
pub use drag_drop_example::{
    draggable_example, multi_selection_drag_example, sortable_list_example,
};

// ListDirection is now re-exported through ListView
pub enum ListDirection {
    Vertical,
    Horizontal,
}

// Container placeholder
pub struct Container {
    // Fields will be added in the future
    attributes: Vec<crate::dsl::Attribute>,
}

impl Container {
    pub fn new() -> Self {
        Self {
            attributes: Vec::new(),
        }
    }

    pub fn with_attribute(mut self, attr: crate::dsl::Attribute) -> Self {
        self.attributes.push(attr);
        self
    }
}

impl From<Container> for crate::dsl::Element {
    fn from(container: Container) -> Self {
        crate::dsl::Element::Container {
            attributes: container.attributes,
            children: Vec::new(),
        }
    }
}

// Basic TabContainer placeholder (will be replaced with the proper implementation)
pub struct TabContainer {
    // Fields will be added in the future
}

// Basic Accordion placeholder (will be replaced with the proper implementation)
pub struct Accordion {
    // Fields will be added in the future
}

// ScrollArea placeholder (will be replaced with the proper implementation)
pub struct ScrollArea {
    // Fields will be added in the future
}

// Tooltip and position placeholder (will be replaced with the proper implementation)
pub struct Tooltip {
    // Fields will be added in the future
}

pub enum TooltipPosition {
    Top,
    Bottom,
    Left,
    Right,
}

// ListView placeholder (will be replaced with the proper implementation)
pub struct ListView {
    // Fields will be added in the future
}
