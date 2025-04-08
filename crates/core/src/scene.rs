//! Scene Graph
//!
//! This module defines the scene graph data structure.

use std::collections::HashMap;
use glam::{Vec2, Vec3, Mat4};

/// Unique identifier for nodes in the scene graph
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId(pub u64);

impl NodeId {
    /// Create a new node ID
    pub fn new(id: u64) -> Self {
        Self(id)
    }
    
    /// Get the next node ID
    pub fn next(&self) -> Self {
        Self(self.0 + 1)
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
}

impl Scene {
    /// Create a new empty scene
    pub fn new() -> Self {
        let root_id = NodeId(0);
        let mut nodes = HashMap::new();
        
        // Create a root node
        nodes.insert(root_id, Node::new(root_id));
        
        Self {
            root: root_id,
            nodes,
            next_id: NodeId(1),
        }
    }
    
    /// Create a new node and add it to the scene
    pub fn create_node(&mut self) -> NodeId {
        let id = self.next_id;
        self.next_id = self.next_id.next();
        
        let node = Node::new(id);
        self.nodes.insert(id, node);
        
        id
    }
    
    /// Get a reference to a node by ID
    pub fn get_node(&self, id: NodeId) -> Option<&Node> {
        self.nodes.get(&id)
    }
    
    /// Get a mutable reference to a node by ID
    pub fn get_node_mut(&mut self, id: NodeId) -> Option<&mut Node> {
        self.nodes.get_mut(&id)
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
        }
        
        // Set parent of child
        if let Some(child_node) = self.nodes.get_mut(&child) {
            child_node.parent = Some(parent);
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
            }
        }
        
        // Remove node and all its children recursively
        let mut to_remove = vec![id];
        while let Some(node_id) = to_remove.pop() {
            if let Some(node) = self.nodes.remove(&node_id) {
                to_remove.extend(node.children);
            }
        }
        
        Ok(())
    }
    
    /// Calculate world transforms for all nodes
    pub fn calculate_transforms(&mut self) {
        self.calculate_transform_recursive(self.root, Mat4::IDENTITY);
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
}

impl Default for Scene {
    fn default() -> Self {
        Self::new()
    }
}

/// Visual data for a node
#[derive(Debug, Clone)]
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

/// Node in the scene graph
#[derive(Debug, Clone)]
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
}

impl Node {
    /// Create a new node with default values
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
}