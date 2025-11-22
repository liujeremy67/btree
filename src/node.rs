// node struct

use serde::{Serialize, Deserialize};

pub type NodeId = u64 // same as "using" in C++

// derive is macro to generate implementations of below
#[derive(Debug, Serialize, Deserialize)]

pub struct Node<K, V> {
    pub keys: Vec<K>,           // sorted keys
    pub values: Vec<V>,         // empty if internal node
    pub children: Vec<NodeId>,  // empty if leaf
    pub is_leaf: bool,
    pub node_id: NodeId,        // identifier for disk persistence
}

