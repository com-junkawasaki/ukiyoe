//! Scene Graph
//!
//! This module defines the scene graph data structure.

use std::collections::{HashMap, HashSet};
use std::time::Instant;
use std::any::Any;

use glam::{Vec2, Vec3, Mat4};
use anyhow::{Result, anyhow};

// Import Element and Attribute types from the element module
use crate::element::{Element, Attribute};

/// Unique identifier for nodes in the scene graph
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId(pub u64);

impl NodeId {
    /// Create a new NodeId with the specified value
    pub fn new(id: u64) -> Self {
        NodeId(id)
    }
    
    /// Get the next NodeId
    pub fn next(&self) -> Self {
        NodeId(self.0 + 1)
    }
}

/// Scene graph containing nodes
#[derive(Debug, Clone)]
pub struct Scene {
    /// Root node ID
    pub root: NodeId,
    /// All nodes in the scene
    pub nodes: HashMap<NodeId, Node>,
    /// Next available node ID
    pub next_id: NodeId,
    /// Set of nodes that were modified since last update
    pub modified_nodes: HashSet<NodeId>,
    /// Last update timestamp
    pub last_update: std::time::Instant,
}

impl Scene {
    /// Create a new empty scene
    pub fn new() -> Self {
        let mut scene = Scene {
            root: NodeId::new(0),
            nodes: HashMap::new(),
            next_id: NodeId::new(1),
            modified_nodes: HashSet::new(),
            last_update: Instant::now(),
        };
        
        // Create the root node
        scene.root = scene.create_root_node();
        
        scene
    }
    
    /// Create a new node in the scene with the specified parent
    pub fn create_node(&mut self, parent_id: NodeId) -> NodeId {
        let id = self.next_id;
        self.next_id = self.next_id.next();
        
        let mut node = Node::new(id);
        node.parent = Some(parent_id);
        
        self.nodes.insert(id, node);
        
        // Update parent's children list
        if let Some(parent) = self.nodes.get_mut(&parent_id) {
            parent.children.push(id);
        }
        
        self.mark_modified(id);
        id
    }
    
    /// Create a root node (with no parent)
    pub fn create_root_node(&mut self) -> NodeId {
        let id = self.next_id;
        self.next_id = self.next_id.next();
        
        let node = Node::new(id);
        self.nodes.insert(id, node);
        
        self.mark_modified(id);
        id
    }
    
    /// Get a reference to a node by ID
    pub fn get_node(&self, id: NodeId) -> Option<&Node> {
        self.nodes.get(&id)
    }
    
    /// Get a mutable reference to a node by ID
    pub fn get_node_mut(&mut self, id: NodeId) -> Option<&mut Node> {
        // First check if the node exists without borrowing mutably
        if !self.nodes.contains_key(&id) {
            return None;
        }
        
        // Mark the node as modified
        self.mark_modified(id);
        
        // Now get the mutable reference
        self.nodes.get_mut(&id)
    }
    
    /// Mark a node as modified
    pub fn mark_modified(&mut self, id: NodeId) {
        self.modified_nodes.insert(id);
    }
    
    /// Mark a node and all its children as modified
    pub fn mark_subtree_modified(&mut self, id: NodeId) {
        self.mark_modified(id);
        
        // Get children IDs
        let children = if let Some(node) = self.nodes.get(&id) {
            node.children.clone()
        } else {
            return;
        };
        
        // Mark all children recursively
        for child_id in children {
            self.mark_subtree_modified(child_id);
        }
    }
    
    /// Check if a node has been modified since last update
    pub fn is_modified(&self, id: NodeId) -> bool {
        self.modified_nodes.contains(&id)
    }
    
    /// Clear the modified nodes set
    pub fn clear_modified(&mut self) {
        self.modified_nodes.clear();
        self.last_update = std::time::Instant::now();
    }
    
    /// Add a child to a parent node
    pub fn add_child(&mut self, parent: NodeId, child: NodeId) -> anyhow::Result<()> {
        // Check if both nodes exist
        if !self.nodes.contains_key(&parent) || !self.nodes.contains_key(&child) {
            return Err(anyhow::anyhow!("Parent or child node not found"));
        }
        
        // Add child to parent
        if let Some(parent_node) = self.nodes.get_mut(&parent) {
            parent_node.children.push(child);
            self.mark_modified(parent);
        }
        
        // Set parent of child
        if let Some(child_node) = self.nodes.get_mut(&child) {
            child_node.parent = Some(parent);
            self.mark_modified(child);
        }
        
        Ok(())
    }
    
    /// Remove a node from the scene
    pub fn remove_node(&mut self, id: NodeId) -> anyhow::Result<()> {
        // Check if node exists
        if !self.nodes.contains_key(&id) {
            return Err(anyhow::anyhow!("Node not found"));
        }
        
        // Remove node from its parent's children list
        let parent = {
            let node = self.nodes.get(&id).unwrap();
            node.parent
        };
        
        if let Some(parent_id) = parent {
            if let Some(parent_node) = self.nodes.get_mut(&parent_id) {
                parent_node.children.retain(|&child_id| child_id != id);
                self.mark_modified(parent_id);
            }
        }
        
        // Collect all nodes to remove
        let mut to_remove = vec![id];
        let mut all_removed = HashSet::new();
        
        while let Some(node_id) = to_remove.pop() {
            if let Some(node) = self.nodes.get(&node_id) {
                to_remove.extend(node.children.iter().cloned());
                all_removed.insert(node_id);
            }
        }
        
        // Remove nodes from the scene
        for node_id in all_removed {
            self.nodes.remove(&node_id);
            self.modified_nodes.remove(&node_id);
        }
        
        Ok(())
    }
    
    /// Calculate world transforms for all nodes
    pub fn calculate_transforms(&mut self) {
        self.calculate_transform_recursive(self.root, Mat4::IDENTITY);
    }
    
    /// Calculate world transforms only for modified nodes and their descendants
    pub fn calculate_transforms_incremental(&mut self) {
        // Start with root if it's modified
        if self.is_modified(self.root) {
            self.calculate_transform_recursive(self.root, Mat4::IDENTITY);
            return;
        }
        
        // Process each modified node
        let modified = self.modified_nodes.clone();
        for node_id in modified {
            // Find parent's world transform
            let parent_transform = if let Some(node) = self.nodes.get(&node_id) {
                if let Some(parent_id) = node.parent {
                    if let Some(parent) = self.nodes.get(&parent_id) {
                        parent.world_transform
                    } else {
                        Mat4::IDENTITY
                    }
                } else {
                    Mat4::IDENTITY
                }
            } else {
                continue;
            };
            
            // Calculate transforms for this node and its descendants
            self.calculate_transform_recursive(node_id, parent_transform);
        }
    }
    
    /// Recursively calculate world transforms
    fn calculate_transform_recursive(&mut self, node_id: NodeId, parent_transform: Mat4) {
        // Get the node
        let node = match self.nodes.get_mut(&node_id) {
            Some(node) => node,
            None => return,
        };
        
        // Calculate local transform
        let local_transform = Mat4::from_translation(node.position.extend(0.0))
            * Mat4::from_scale(node.scale.extend(1.0))
            * Mat4::from_rotation_z(node.rotation);
            
        // Calculate world transform
        let world_transform = parent_transform * local_transform;
        node.world_transform = world_transform;
        
        // Calculate transforms for children
        let children = node.children.clone();
        for child_id in children {
            self.calculate_transform_recursive(child_id, world_transform);
        }
    }
    
    /// Compare two scenes and return the set of nodes that differ
    pub fn diff(&self, other: &Scene) -> HashSet<NodeId> {
        let mut diff_nodes = HashSet::new();
        
        // Check nodes that exist in both scenes
        for (id, node) in &self.nodes {
            if let Some(other_node) = other.nodes.get(id) {
                if !node.equals(other_node) {
                    diff_nodes.insert(*id);
                }
            } else {
                // Node exists in this scene but not in other
                diff_nodes.insert(*id);
            }
        }
        
        // Check nodes that exist in other but not in this scene
        for id in other.nodes.keys() {
            if !self.nodes.contains_key(id) {
                diff_nodes.insert(*id);
            }
        }
        
        diff_nodes
    }
    
    /// Get all modified nodes since last update as a vector
    pub fn get_modified_nodes(&self) -> Vec<NodeId> {
        self.modified_nodes.iter().cloned().collect()
    }
    
    /// Get total number of nodes in the scene
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }
}

impl Default for Scene {
    fn default() -> Self {
        Self::new()
    }
}

/// Visual data for rendering
#[derive(Debug)]
pub enum VisualData {
    /// No visual data
    None,
    /// Rectangle shape
    Rectangle {
        width: f32,
        height: f32,
        color: [f32; 4],
    },
    /// Circle shape
    Circle {
        radius: f32,
        color: [f32; 4],
    },
    /// Text
    Text {
        content: String,
        font_size: f32,
        color: [f32; 4],
    },
    /// Image
    Image {
        width: f32,
        height: f32,
        image_id: String,
    },
}

// Implement Clone for VisualData
impl Clone for VisualData {
    fn clone(&self) -> Self {
        match self {
            VisualData::None => VisualData::None,
            VisualData::Rectangle { width, height, color } => VisualData::Rectangle {
                width: *width,
                height: *height,
                color: *color,
            },
            VisualData::Circle { radius, color } => VisualData::Circle {
                radius: *radius,
                color: *color,
            },
            VisualData::Text { content, font_size, color } => VisualData::Text {
                content: content.clone(),
                font_size: *font_size,
                color: *color,
            },
            VisualData::Image { width, height, image_id } => VisualData::Image {
                width: *width,
                height: *height,
                image_id: image_id.clone(),
            },
        }
    }
}

// Implement PartialEq for VisualData
impl PartialEq for VisualData {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (VisualData::None, VisualData::None) => true,
            (VisualData::Rectangle { width: w1, height: h1, color: c1 }, 
             VisualData::Rectangle { width: w2, height: h2, color: c2 }) => {
                w1 == w2 && h1 == h2 && c1 == c2
            },
            (VisualData::Circle { radius: r1, color: c1 }, 
             VisualData::Circle { radius: r2, color: c2 }) => {
                r1 == r2 && c1 == c2
            },
            (VisualData::Text { content: txt1, font_size: fs1, color: c1 }, 
             VisualData::Text { content: txt2, font_size: fs2, color: c2 }) => {
                txt1 == txt2 && fs1 == fs2 && c1 == c2
            },
            (VisualData::Image { width: w1, height: h1, image_id: id1 }, 
             VisualData::Image { width: w2, height: h2, image_id: id2 }) => {
                w1 == w2 && h1 == h2 && id1 == id2
            },
            _ => false,
        }
    }
}

/// Node in the scene graph
#[derive(Debug)]
pub struct Node {
    /// Unique identifier
    pub id: NodeId,
    /// Node name (optional)
    pub name: Option<String>,
    /// Parent node ID
    pub parent: Option<NodeId>,
    /// Child node IDs
    pub children: Vec<NodeId>,
    /// Position relative to parent
    pub position: Vec2,
    /// Rotation in radians
    pub rotation: f32,
    /// Scale (1.0 is default)
    pub scale: Vec2,
    /// Visibility
    pub visible: bool,
    /// Z-index for rendering order
    pub z_index: i32,
    /// Visual data for rendering
    pub visual: VisualData,
    /// Calculated world transform
    pub world_transform: Mat4,
    /// Whether this node is scrollable
    pub scrollable: bool,
    /// Overflow direction (x, y, or both)
    pub overflow: Option<String>,
    /// Scroll position (x, y)
    pub scroll_position: Vec2,
    /// Content size (width, height)
    pub content_size: Vec2,
    /// Visible size (width, height - the viewport size)
    pub visible_size: Vec2,
    /// Dynamic properties (not clonable by default so we'll manually implement Clone)
    pub properties: HashMap<String, Box<dyn std::any::Any + Send + Sync>>,
}

impl Node {
    /// Create a new node
    pub fn new(id: NodeId) -> Self {
        Self {
            id,
            name: None,
            parent: None,
            children: Vec::new(),
            position: Vec2::ZERO,
            rotation: 0.0,
            scale: Vec2::ONE,
            visible: true,
            z_index: 0,
            visual: VisualData::None,
            world_transform: Mat4::IDENTITY,
            scrollable: false,
            overflow: None,
            scroll_position: Vec2::ZERO,
            content_size: Vec2::new(0.0, 0.0),
            visible_size: Vec2::new(0.0, 0.0),
            properties: HashMap::new(),
        }
    }
    
    /// Set the node name
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
    
    /// Set the node position
    pub fn with_position(mut self, position: Vec2) -> Self {
        self.position = position;
        self
    }
    
    /// Set the node rotation
    pub fn with_rotation(mut self, rotation: f32) -> Self {
        self.rotation = rotation;
        self
    }
    
    /// Set the node scale
    pub fn with_scale(mut self, scale: Vec2) -> Self {
        self.scale = scale;
        self
    }
    
    /// Set the node visibility
    pub fn with_visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }
    
    /// Set the node z-index
    pub fn with_z_index(mut self, z_index: i32) -> Self {
        self.z_index = z_index;
        self
    }
    
    /// Set the node visual data
    pub fn with_visual(mut self, visual: VisualData) -> Self {
        self.visual = visual;
        self
    }
    
    /// Compare this node with another node for equality
    /// Note: This only compares properties, not child structure
    pub fn equals(&self, other: &Node) -> bool {
        self.position == other.position &&
        self.rotation == other.rotation &&
        self.scale == other.scale &&
        self.visible == other.visible &&
        self.z_index == other.z_index &&
        self.visual == other.visual
    }
    
    /// Set the node type
    pub fn set_type(&mut self, node_type: impl Into<String>) {
        self.name = Some(node_type.into());
    }
    
    /// Set a property on the node
    pub fn set_property<T: 'static + Send + Sync>(&mut self, name: impl Into<String>, value: T) {
        self.properties.insert(name.into(), Box::new(value));
    }
    
    /// Get a property from the node
    pub fn get_property<T: 'static + Clone>(&self, name: &str) -> Option<T> {
        self.properties.get(name).and_then(|value| {
            value.downcast_ref::<T>().cloned()
        })
    }
    
    /// Remove a property from the node
    pub fn remove_property(&mut self, name: &str) {
        self.properties.remove(name);
    }
    
    /// Set scrollable state
    pub fn set_scrollable(&mut self, scrollable: bool) {
        self.scrollable = scrollable;
    }
    
    /// Set overflow direction
    pub fn set_overflow(&mut self, overflow: impl Into<String>) {
        self.overflow = Some(overflow.into());
    }
    
    /// Set scroll position
    pub fn set_scroll_position(&mut self, x: f32, y: f32) {
        self.scroll_position = Vec2::new(x, y);
    }
    
    /// Set content size
    pub fn set_content_size(&mut self, width: f32, height: f32) {
        self.content_size = Vec2::new(width, height);
    }
    
    /// Set visible size
    pub fn set_visible_size(&mut self, width: f32, height: f32) {
        self.visible_size = Vec2::new(width, height);
    }
    
    /// Scroll by delta
    pub fn scroll_by(&mut self, delta_x: f32, delta_y: f32) {
        let overflow = self.overflow.as_deref().unwrap_or("both");
        
        let mut scroll_x = self.scroll_position.x;
        let mut scroll_y = self.scroll_position.y;
        
        if overflow == "x" || overflow == "both" {
            scroll_x += delta_x;
            // Clamp the scrolling within content bounds
            let max_scroll_x = (self.content_size.x - self.visible_size.x).max(0.0);
            scroll_x = scroll_x.clamp(0.0, max_scroll_x);
        }
        
        if overflow == "y" || overflow == "both" {
            scroll_y += delta_y;
            // Clamp the scrolling within content bounds
            let max_scroll_y = (self.content_size.y - self.visible_size.y).max(0.0);
            scroll_y = scroll_y.clamp(0.0, max_scroll_y);
        }
        
        self.scroll_position = Vec2::new(scroll_x, scroll_y);
    }
}

/// Process a grid container element
fn process_grid_container(element: &Element, parent_id: NodeId, scene: &mut Scene) -> Result<NodeId, anyhow::Error> {
    let node_id = scene.create_node(parent_id);
    let node = scene.get_node_mut(node_id).unwrap();
    node.set_type("gridContainer");
    
    // Process attributes
    for attr in element.attributes() {
        match attr {
            Attribute::String(key, value) => {
                // Handle grid template rows and columns
                if key == "gridTemplateRows" || key == "gridTemplateColumns" {
                    node.set_property(key, value.clone());
                } else {
                    process_string_attribute(node, key, value);
                }
            },
            Attribute::Number(key, value) => {
                // Handle grid gaps and other numeric properties
                if key == "rowGap" || key == "columnGap" {
                    node.set_property(key, *value);
                } else {
                    process_number_attribute(node, key, value);
                }
            },
            _ => process_attribute(node, attr),
        }
    }
    
    // Process children with their grid positions
    for child in element.children() {
        let child_id = process_element(child, node_id, scene)?;
        
        // Extract grid position attributes from the child
        let child_node = scene.get_node_mut(child_id).unwrap();
        
        // Get grid position properties if they exist
        if let Some(row) = child_node.get_property::<f64>("gridRow") {
            if let Some(column) = child_node.get_property::<f64>("gridColumn") {
                // Set grid position in the layout system
                child_node.set_grid_position(row as i32, column as i32);
                
                // Set spans if they exist
                if let Some(rowspan) = child_node.get_property::<f64>("gridRowSpan") {
                    child_node.set_grid_row_span(rowspan as i32);
                }
                
                if let Some(colspan) = child_node.get_property::<f64>("gridColumnSpan") {
                    child_node.set_grid_column_span(colspan as i32);
                }
                
                // Remove these properties as they've been processed
                child_node.remove_property("gridRow");
                child_node.remove_property("gridColumn");
                child_node.remove_property("gridRowSpan");
                child_node.remove_property("gridColumnSpan");
            }
        }
    }
    
    Ok(node_id)
}

/// Add grid positioning fields to Node struct
impl Node {
    /// Set grid position
    pub fn set_grid_position(&mut self, row: i32, column: i32) {
        self.properties.insert("_gridRow".to_string(), Box::new(row));
        self.properties.insert("_gridColumn".to_string(), Box::new(column));
    }
    
    /// Set grid row span
    pub fn set_grid_row_span(&mut self, span: i32) {
        self.properties.insert("_gridRowSpan".to_string(), Box::new(span));
    }
    
    /// Set grid column span
    pub fn set_grid_column_span(&mut self, span: i32) {
        self.properties.insert("_gridColumnSpan".to_string(), Box::new(span));
    }
    
    /// Get grid position
    pub fn get_grid_position(&self) -> Option<(i32, i32)> {
        let row = self.get_property::<i32>("_gridRow")?;
        let column = self.get_property::<i32>("_gridColumn")?;
        Some((row, column))
    }
    
    /// Get grid row span
    pub fn get_grid_row_span(&self) -> Option<i32> {
        self.get_property::<i32>("_gridRowSpan")
    }
    
    /// Get grid column span
    pub fn get_grid_column_span(&self) -> Option<i32> {
        self.get_property::<i32>("_gridColumnSpan")
    }
}

/// Update the process_element function to handle grid containers
fn process_element(element: &Element, parent_id: NodeId, scene: &mut Scene) -> Result<NodeId, anyhow::Error> {
    match element {
        Element::Container { attributes, children, events } => {
            let node_id = scene.create_node(parent_id);
            let node = scene.get_node_mut(node_id).unwrap();
            node.set_type("container");
            
            // Process attributes
            for attr in attributes {
                process_attribute(attr, node_id, scene)?;
            }
            
            // Process children - collect the IDs first
            let child_elements: Vec<(&Element, NodeId)> = children.iter()
                .map(|child| (child, node_id))
                .collect();
            
            // Now process each child using the collected IDs
            for (child, parent_node_id) in child_elements {
                process_element(child, parent_node_id, scene)?;
            }
            
            Ok(node_id)
        },
        
        Element::Text { attributes, text } => {
            let node_id = scene.create_node(parent_id);
            let node = scene.get_node_mut(node_id).unwrap();
            node.set_type("text");
            
            // Add text content as visual data
            node.visual = VisualData::Text {
                content: text.clone(),
                font_size: 14.0, // Default font size
                color: [0.0, 0.0, 0.0, 1.0], // Default black
            };
            
            // Process attributes
            for attr in attributes {
                process_attribute(attr, node_id, scene)?;
            }
            
            Ok(node_id)
        },
        
        Element::Button { attributes, events, text } => {
            let node_id = scene.create_node(parent_id);
            let node = scene.get_node_mut(node_id).unwrap();
            node.set_type("button");
            
            // Add button text
            node.set_property("text", text.clone());
            
            // Process attributes
            for attr in attributes {
                process_attribute(attr, node_id, scene)?;
            }
            
            // Store events
            for event in events {
                node.set_property(&format!("event_{}", event.name), event.event_id.clone());
            }
            
            Ok(node_id)
        },
        
        Element::Custom(tag_name, attributes, children, events) => {
            if tag_name == "gridContainer" {
                // Use the dedicated grid container processor
                process_grid_container(element, parent_id, scene)
            } else {
                // Create a custom element node
                let node_id = scene.create_node(parent_id);
                let node = scene.get_node_mut(node_id).unwrap();
                node.set_type(tag_name);
                
                // Process attributes
                for attr in attributes {
                    process_attribute(attr, node_id, scene)?;
                }
                
                // Process children - collect the IDs first
                let child_elements: Vec<(&Element, NodeId)> = children.iter()
                    .map(|child| (child, node_id))
                    .collect();
                
                // Now process each child using the collected IDs
                for (child, parent_node_id) in child_elements {
                    process_element(child, parent_node_id, scene)?;
                }
                
                // Store events
                for event in events {
                    node.set_property(&format!("event_{}", event.name), event.event_id.clone());
                }
                
                Ok(node_id)
            }
        },
    }
}

/// Process an attribute
fn process_attribute(node: &mut Node, attr: &Attribute) {
    match attr {
        Attribute::String(key, value) => {
            process_string_attribute(node, key, value);
        },
        Attribute::Number(key, value) => {
            process_number_attribute(node, key, value);
        },
        Attribute::Boolean(key, value) => {
            process_boolean_attribute(node, key, value);
        },
        Attribute::StringArray(key, values) => {
            // Handle string array attributes
            node.set_property(key, values.clone());
        },
        Attribute::NumberArray(key, values) => {
            // Handle number array attributes
            node.set_property(key, values.clone());
        },
        Attribute::Object(key, values) => {
            // Handle object attributes
            node.set_property(key, values.clone());
        },
        Attribute::Layout(layout) => {
            // Handle layout attributes
            node.set_property("layout", layout.clone());
        },
        Attribute::Style(style) => {
            // Handle style attributes
            node.set_property("style", style.clone());
        },
    }
}

/// Process a string attribute
fn process_string_attribute(node: &mut Node, key: &str, value: &str) {
    // Handle specific string attributes
    match key {
        "overflow" => {
            // Clone the value to avoid lifetime issues
            let owned_value = value.to_string();
            node.set_overflow(owned_value);
        },
        _ => {
            // Generic string property - clone to avoid lifetime issues
            let owned_key = key.to_string();
            let owned_value = value.to_string();
            node.set_property(owned_key, owned_value);
        }
    }
}

/// Process a number attribute
fn process_number_attribute(node: &mut Node, key: &str, value: &f64) {
    // Handle specific number attributes
    match key {
        "width" => {
            node.set_visible_size(*value as f32, node.visible_size.y);
        },
        "height" => {
            node.set_visible_size(node.visible_size.x, *value as f32);
        },
        "x" => {
            node.position.x = *value as f32;
        },
        "y" => {
            node.position.y = *value as f32;
        },
        "rotation" => {
            node.rotation = *value as f32;
        },
        "scaleX" => {
            node.scale.x = *value as f32;
        },
        "scaleY" => {
            node.scale.y = *value as f32;
        },
        "zIndex" => {
            node.z_index = *value as i32;
        },
        _ => {
            // Generic number property
            node.set_property(key, *value);
        }
    }
}

/// Process a boolean attribute
fn process_boolean_attribute(node: &mut Node, key: &str, value: &bool) {
    // Handle specific boolean attributes
    match key {
        "visible" => {
            node.visible = *value;
        },
        "scrollable" => {
            node.set_scrollable(*value);
        },
        _ => {
            // Generic boolean property
            node.set_property(key, *value);
        }
    }
}

// Manual implementation of Clone for Node that handles the properties HashMap
impl Clone for Node {
    fn clone(&self) -> Self {
        // Create a new Node with basic fields cloned
        let mut cloned = Node {
            id: self.id,
            name: self.name.clone(),
            parent: self.parent,
            children: self.children.clone(),
            position: self.position,
            rotation: self.rotation,
            scale: self.scale,
            visible: self.visible,
            z_index: self.z_index,
            visual: self.visual.clone(),
            world_transform: self.world_transform,
            scrollable: self.scrollable,
            overflow: self.overflow.clone(),
            scroll_position: self.scroll_position,
            content_size: self.content_size,
            visible_size: self.visible_size,
            properties: HashMap::new(), // Start with empty properties
        };
        
        // Manually clone the properties we know how to clone
        for (key, value) in &self.properties {
            // Try to downcast to common types and clone them
            if let Some(v) = value.downcast_ref::<String>() {
                cloned.properties.insert(key.clone(), Box::new(v.clone()));
            } else if let Some(v) = value.downcast_ref::<i32>() {
                cloned.properties.insert(key.clone(), Box::new(*v));
            } else if let Some(v) = value.downcast_ref::<f32>() {
                cloned.properties.insert(key.clone(), Box::new(*v));
            } else if let Some(v) = value.downcast_ref::<f64>() {
                cloned.properties.insert(key.clone(), Box::new(*v));
            } else if let Some(v) = value.downcast_ref::<bool>() {
                cloned.properties.insert(key.clone(), Box::new(*v));
            }
            // Add more types as needed
        }
        
        cloned
    }
}

// Include tests
#[cfg(test)]
mod tests {
    use super::*;
    use crate::element::{Element, Attribute};
    
    #[test]
    fn test_scene_node_creation() {
        let mut scene = Scene::new();
        let root_id = scene.root;
        
        // Create a child node
        let node_id = scene.create_node(root_id);
        assert!(scene.nodes.contains_key(&node_id));
        
        // Verify parent-child relationship
        let node = scene.get_node(node_id).unwrap();
        assert_eq!(node.parent, Some(root_id));
        
        let root = scene.get_node(root_id).unwrap();
        assert!(root.children.contains(&node_id));
    }
    
    #[test]
    fn test_node_properties() {
        let mut scene = Scene::new();
        let root_id = scene.root;
        
        // Create a node and set properties
        let node_id = scene.create_node(root_id);
        let node = scene.get_node_mut(node_id).unwrap();
        
        // Set various property types
        node.set_property("string_prop", "test_value".to_string());
        node.set_property("int_prop", 42i32);
        node.set_property("float_prop", 3.14f32);
        node.set_property("bool_prop", true);
        
        // Retrieve and verify properties
        assert_eq!(node.get_property::<String>("string_prop").unwrap(), "test_value");
        assert_eq!(node.get_property::<i32>("int_prop").unwrap(), 42);
        assert_eq!(node.get_property::<f32>("float_prop").unwrap(), 3.14);
        assert_eq!(node.get_property::<bool>("bool_prop").unwrap(), true);
        
        // Test non-existent property
        assert!(node.get_property::<String>("nonexistent").is_none());
    }
    
    #[test]
    fn test_mark_modified() {
        let mut scene = Scene::new();
        let root_id = scene.root;
        
        // Create a node
        let node_id = scene.create_node(root_id);
        
        // Clear any modification flags from creation
        scene.clear_modified();
        assert!(!scene.is_modified(node_id));
        
        // Mark node as modified
        scene.mark_modified(node_id);
        assert!(scene.is_modified(node_id));
        
        // Clear modifications
        scene.clear_modified();
        assert!(!scene.is_modified(node_id));
    }
}