#![cfg(not(feature = "core"))]

//! Mocks for core types needed when testing without the core crate

use std::collections::HashMap;

/// Mock scene graph for testing
pub mod scene {
    use super::*;
    use std::collections::HashSet;
    use std::time::Instant;
    use glam::{Vec2, Mat4};
    
    /// Node identifier
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct NodeId(pub u64);
    
    impl NodeId {
        /// Create a new node ID
        pub fn new(id: u64) -> Self {
            Self(id)
        }
    }
    
    /// Scene graph
    #[derive(Debug, Clone)]
    pub struct Scene {
        /// Root node
        pub root: NodeId,
        /// Nodes
        pub nodes: HashMap<NodeId, Node>,
        /// Modified nodes
        pub modified_nodes: HashSet<NodeId>,
    }
    
    impl Scene {
        /// Create a new scene
        pub fn new() -> Self {
            let root = NodeId(0);
            let mut nodes = HashMap::new();
            nodes.insert(root, Node::new(root));
            
            Self {
                root,
                nodes,
                modified_nodes: HashSet::new(),
            }
        }
        
        /// Create a new node
        pub fn create_node(&mut self) -> NodeId {
            let id = NodeId(self.nodes.len() as u64);
            self.nodes.insert(id, Node::new(id));
            id
        }
        
        /// Get a node
        pub fn get_node(&self, id: NodeId) -> Option<&Node> {
            self.nodes.get(&id)
        }
        
        /// Get a mutable node
        pub fn get_node_mut(&mut self, id: NodeId) -> Option<&mut Node> {
            self.nodes.get_mut(&id)
        }
    }
    
    /// Visual data
    #[derive(Debug, Clone)]
    pub enum VisualData {
        /// No visual
        None,
        /// Rectangle
        Rectangle {
            /// Width
            width: f32,
            /// Height
            height: f32,
            /// Color
            color: [f32; 4],
        },
        /// Text
        Text {
            /// Content
            content: String,
            /// Font size
            font_size: f32,
            /// Color
            color: [f32; 4],
        },
    }
    
    /// Node in the scene graph
    #[derive(Debug, Clone)]
    pub struct Node {
        /// ID
        pub id: NodeId,
        /// Name
        pub name: Option<String>,
        /// Parent
        pub parent: Option<NodeId>,
        /// Children
        pub children: Vec<NodeId>,
        /// Position
        pub position: Vec2,
        /// Visual data
        pub visual: VisualData,
        /// Properties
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
                visual: VisualData::None,
                properties: HashMap::new(),
            }
        }
        
        /// Set a property
        pub fn set_property<T: 'static + Send + Sync>(&mut self, name: impl Into<String>, value: T) {
            self.properties.insert(name.into(), Box::new(value));
        }
        
        /// Get a property
        pub fn get_property<T: 'static + Clone>(&self, name: &str) -> Option<T> {
            self.properties.get(name).and_then(|value| {
                value.downcast_ref::<T>().cloned()
            })
        }
        
        /// Remove a property
        pub fn remove_property(&mut self, name: &str) {
            self.properties.remove(name);
        }
    }
} 