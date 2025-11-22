// node struct

use serde::{Serialize, Deserialize};

pub type NodeId = u64 // same as using in C++

// derive is macro to generate implementations of below
// header for easier reading and matching serialization structure
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct NodeHeader {
    pub node_id: NodeId,
    pub is_leaf: bool,
}

// K, V generic types; equiv to templates in C++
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

// enum for flexibility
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

// implementing methods for generic type Node<K, V>
// K, V are generic params in this scope
// Ord + Clone = trait bounds, ensure comparison methods valid
// K, V type still unspecified. inferred on call
// inside impl<T> Something<T>, self shorthand for Something<T>
impl<K, V> Node<K, V>
where
    K: Ord + Clone,
    V: Clone,
{
    pub fn new_leaf(node_id: NodeId) -> Self{
        Self {
            header: NodeHeader {
                node_id,
                is_leaf: true
            },
            kind: NodeKind::Leaf(LeafNode {
                keys: Vec::new(),
                values: Vec:: new(),
                next_leaf: None,
                prev_leaf: None
            }),
        }
    }

    pub fn new_internal(node_id: NodeId) -> Self {
        Self {
            header: Nodeheader {
                node_id,
                is_leaf: false,
            },
            kind: NodeKind::Internal(InternalNode {
                keys: Vec::new(),
                children: Vec::new().
            }),
        }
    }
}