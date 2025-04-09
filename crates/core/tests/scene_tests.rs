use gftd_core::scene::{Scene, NodeId};

#[test]
fn test_scene_node_creation() {
    // Create a new scene
    let mut scene = Scene::new();
    
    // Get the root ID
    let root_id = scene.root;
    
    // Create a node under the root
    let node_id = scene.create_node(root_id);
    
    // Verify the node was created and has the right parent
    let node = scene.get_node(node_id).unwrap();
    assert_eq!(node.parent, Some(root_id));
    
    // Verify the root has the node as a child
    let root = scene.get_node(root_id).unwrap();
    assert!(root.children.contains(&node_id));
}

#[test]
fn test_node_properties() {
    // Create a new scene
    let mut scene = Scene::new();
    
    // Create a node
    let node_id = scene.create_node(scene.root);
    
    // Set properties on the node
    {
        let node = scene.get_node_mut(node_id).unwrap();
        node.set_property("key1", "value1");
        node.set_property("key2", 42);
        node.set_property("key3", true);
    }
    
    // Get and verify the properties
    let node = scene.get_node(node_id).unwrap();
    assert_eq!(node.get_property::<String>("key1").unwrap(), "value1");
    assert_eq!(node.get_property::<i32>("key2").unwrap(), 42);
    assert_eq!(node.get_property::<bool>("key3").unwrap(), true);
    assert_eq!(node.get_property::<String>("key4"), None);
}

#[test]
fn test_mark_modified() {
    // Create a new scene
    let mut scene = Scene::new();
    
    // Create a node
    let node_id = scene.create_node(scene.root);
    
    // Initially, the node should not be marked as modified
    assert!(!scene.is_modified(node_id));
    
    // Mark the node as modified
    scene.mark_modified(node_id);
    
    // The node should now be marked as modified
    assert!(scene.is_modified(node_id));
    
    // Clear modified flags
    scene.clear_modified();
    
    // The node should no longer be marked as modified
    assert!(!scene.is_modified(node_id));
} 