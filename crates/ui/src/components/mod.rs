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
#[derive(Debug, Clone)]
pub struct Container {
    // Fields will be added in the future
    attributes: Vec<crate::dsl::Attribute>,
    children: Vec<crate::dsl::Element>,
}

impl Container {
    pub fn new() -> Self {
        Self {
            attributes: Vec::new(),
            children: Vec::new(),
        }
    }

    pub fn with_attribute(mut self, attr: crate::dsl::Attribute) -> Self {
        self.attributes.push(attr);
        self
    }

    pub fn with_child(mut self, child: impl Into<crate::dsl::Element>) -> Self {
        self.children.push(child.into());
        self
    }

    pub fn add_child(&mut self, child: impl Into<crate::dsl::Element>) {
        self.children.push(child.into());
    }

    pub fn with_style(mut self, style: crate::styling::Style) -> Self {
        self.attributes.push(crate::dsl::Attribute::Style(style, "".to_string()));
        self
    }
}

impl From<Container> for crate::dsl::Element {
    fn from(container: Container) -> Self {
        crate::dsl::Element::Container {
            attributes: container.attributes,
            children: container.children,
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
#[derive(Debug, Clone)]
pub struct ListView {
    // Fields
    attributes: Vec<crate::dsl::Attribute>,
    items: Vec<crate::dsl::Element>,
    direction: ListDirection
}

impl ListView {
    pub fn new() -> Self {
        Self {
            attributes: Vec::new(),
            items: Vec::new(),
            direction: ListDirection::Vertical
        }
    }
    
    pub fn horizontal(mut self) -> Self {
        self.direction = ListDirection::Horizontal;
        self
    }
    
    pub fn with_item(mut self, item: impl Into<crate::dsl::Element>) -> Self {
        self.items.push(item.into());
        self
    }
    
    pub fn with_items(mut self, items: Vec<impl Into<crate::dsl::Element>>) -> Self {
        for item in items {
            self.items.push(item.into());
        }
        self
    }
}

impl From<ListView> for crate::dsl::Element {
    fn from(list_view: ListView) -> Self {
        crate::dsl::Element::ListView {
            attributes: list_view.attributes,
            children: list_view.items,
            horizontal: matches!(list_view.direction, ListDirection::Horizontal),
        }
    }
}
