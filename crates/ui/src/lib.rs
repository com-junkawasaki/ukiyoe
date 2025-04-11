//! UI Declaration Parser/DSL for GFTD Render Engine
//!
//! This module provides a declarative way to define UIs that compiles to a scene graph.

pub mod components;
pub mod dsl;
pub mod form_validation;
pub mod layout;
pub mod listview_example;
pub mod tab_accordion_example;
pub mod animated_button_example;
pub mod parser;
pub mod styling;
pub mod animation;
pub mod legacy;

#[cfg(not(feature = "core"))]
pub mod mock;

#[cfg(test)]
mod components_test;
#[cfg(test)]
mod dsl_test;
#[cfg(test)]
mod form_validation_test;
#[cfg(test)]
mod layout_test;
#[cfg(test)]
mod listview_test;
#[cfg(test)]
mod listview_test_extended;
#[cfg(test)]
mod listview_test_minimal;
#[cfg(test)]
mod parser_test;
#[cfg(test)]
mod styling_test;
#[cfg(test)]
mod animation_test;
#[cfg(test)]
mod tab_accordion_test;
#[cfg(test)]
mod dropdown_menu_test;
#[cfg(test)]
pub use components::{
    Accordion, AccordionItem, Attribute, Avatar, Button, Card, Checkbox, Container, Dropdown, FlexItem, Grid,
    GridArea, GridContainer, GridItem, GridSize, GridTrack, Icon, Image, Input, Label, LayoutType,
    Link, ListView, OverflowType, Panel, Radio, ScrollableContainer, Select,
    SelectOption, Shadow, Slider, Switch, TabContainer, Text, TextStyle,
};
pub use dsl::{Attribute, Element, Event};
pub use form_validation::{FormField, FormState, FormValidator, ValidationResult, ValidationRule};
pub use layout::{AlignItems, FlexDirection, JustifyContent, Layout};
pub use listview_example::{
    create_basic_list_view, create_horizontal_list_view, create_nested_list_view,
    create_styled_list_view, list_view_demo_app,
};
pub use tab_accordion_example::{
    create_basic_tab_container, create_styled_tab_container,
    create_basic_accordion, create_styled_accordion,
    create_combined_example, tab_accordion_demo_app, TabAccordionModel, TabAccordionMessage,
    update_tab_accordion,
};
pub use animated_button_example::animated_button_demo_app;
pub use styling::{
    Border, BorderStyle, Color, Dimension, Spacing, Style, StyleProperties, TextAlign,
};

pub mod prelude {
    pub use crate::animation::AnimationPreset;
    pub use crate::components::animated_button::{AnimatedButton, AnimatedButtonOptions};
    pub use crate::components::{
        Accordion, Button, Checkbox, Container, FlexItem, Grid,
        GridContainer, GridSize, Image, ListView, ListDirection, Modal, 
        RadioButton, Select, ScrollArea, ScrollOrientation, TabContainer, Text, TextStyle,
        TextField, Tooltip, TooltipPosition, BasicContainer,
    };
    pub use crate::dsl::{Attribute, Element, Event};
    pub use crate::layout::{
        AlignContent, AlignItems, FlexDirection, FlexWrap, JustifyContent, Layout,
    };
    pub use crate::styling::{Border, Color, Dimension, Spacing, Style, StyleProperties, TextAlign};
}

// Re-export components for easy use
pub use components::BasicContainer;
pub use components::Button;
pub use components::Text;
pub use components::TabContainer;
pub use components::Accordion;
pub use components::animated_button::AnimatedButton;
pub use components::ScrollArea;
pub use components::ScrollOrientation;
pub use components::Tooltip;
pub use components::TooltipPosition;
