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