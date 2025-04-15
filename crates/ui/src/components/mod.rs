// Components module
// Re-export individual component modules

pub mod animated_button;
pub mod custom_scrollbar;
pub mod drag_drop;
pub mod drag_drop_example;
pub mod dropdown_menu;
pub mod shader_effects;
pub mod tab_accordion_example;
pub mod texture_atlas;
pub mod basic;

// Re-exports from component modules
pub use animated_button::AnimatedButton;
pub use custom_scrollbar::{CustomScrollbar, ScrollbarAppearance, ScrollOrientation};
pub use drag_drop::{Draggable, DraggableOptions, DropTarget, DropTargetOptions, DragDataType, DragDropInteractionManager, SortableList, SortableListDirection, DragOperationType, MultiSelectionManager, GridSnapSettings};
pub use drag_drop_example::{draggable_example, sortable_list_example, multi_selection_drag_example}; 
pub use basic::{
    BasicContainer, Button, Component, LayoutType, Text
};

// Re-exports from legacy components.rs (temporarily until fully migrated)
// Note: These should be moved to proper modules and this import should be removed in the future
pub use crate::components::basic::{
    BasicContainer, Button, Component, Text
};

// ListDirection is now re-exported through ListView
pub enum ListDirection {
    Vertical,
    Horizontal,
}

// Container placeholder
pub struct Container {
    // Fields will be added in the future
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