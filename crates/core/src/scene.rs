//! Scene Graph
//!
//! This module defines the scene graph data structure.

use std::collections::{HashMap, HashSet};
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
    /// Set of nodes that were modified since last update
    pub modified_nodes: HashSet<NodeId>,
    /// Last update timestamp
    pub last_update: std::time::Instant,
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
            modified_nodes: HashSet::new(),
            last_update: std::time::Instant::now(),
        }
    }
    
    /// Create a new node and add it to the scene
    pub fn create_node(&mut self) -> NodeId {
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
        if let Some(node) = self.nodes.get_mut(&id) {
            self.mark_modified(id);
            Some(node)
        } else {
            None
        }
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

/// Visual data for a node
#[derive(Debug, Clone, PartialEq)]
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
}