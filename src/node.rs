// node struct

use serde::{Serialize, Deserialize};

pub type NodeId = u64 // same as "using" in C++

// derive is macro to generate implementations of below
// header for easier reading and matching serialization structure
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct NodeHeader {
    pub node_id: NodeId,
    pub is_leaf: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InternalNde<K> {
    pub keys: Vec<K>,           // sorted fence keys
    pub children: Vec<NodeId>,  // length = keys.len() + 1
}

// leaf nodes store both keys and values
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeafNode<K, V> {
    pub keys: Vec<K>,       // sorted data keys
    pub values: Vec<V>,     // parallel to keys[]
    pub next_leaf: Option<NodeId>,
    pub prev_leaf: Option<NodeId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NodeKind<K, V> {
    Internal(InternalNode<K>),
    Leaf(LeafNode<K, V>),
}

// full node
#[derive(Debug, Serialize,  Deserialize)]
pub struct Node<K, V> {
    pub header: NodeHeader,
    pub kind: NodeKind<K, V>,
}

//
// CONSTRUCTORS
//

impl<K, V> Node<K, V>