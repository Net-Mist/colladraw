use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ColladrawType {
    Image,
    RgbImage,
    RgbaImage,
    GrayscaleImage,
    Text,
    Audio,
    Video,
    BinaryMaskImage,
    DepthMap,
    Integer,
    Real,
    Mesh,
    TexturedMesh,
    RgbImageList,
    RgbaImageList,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServingModel {
    pub name: String,
    pub inputs: HashMap<String, ColladrawType>,
    pub output_type: ColladrawType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunnerStatus {
    pub url: String,
    pub healthy: bool,
    pub models: Vec<ServingModel>,
}

impl RunnerStatus {
    pub fn new(url: String) -> Self {
        Self {
            url,
            healthy: false,
            models: Vec::new(),
        }
    }

    pub fn serve_model(&self, model_name: &str) -> bool {
        self.models.iter().any(|model| model.name == model_name)
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadResult {
    pub filename: String,
    pub url: String,
}

pub struct Board {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Node {
    // Random id defined by the front when creating the node. it follow the format `{node_type}={uuid}`.
    pub id: String,

    // type matching one item of the `nodeTypes` collection in the Node Editor
    // Immutable field
    pub node_type: String,

    // Immutable field
    pub data_type: String,

    pub position_x: f64,
    pub position_y: f64,

    pub data_frozen: bool,
    pub data_computed: String,
    pub computation_in_progress: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Edge {
    pub id: String,     // very likely `{source_id}|{target_id}`
    pub source: String, // Node ID
    pub target: String, // Node ID
    pub source_handle: String,
    pub target_handle: String,
    pub data_label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: i64,
    pub name: String,
    pub online: bool,
}

pub struct Message {
    pub sender: i64,
    pub sent: i64, // Timestamp
    pub text: String,
    pub board_id: i64, // for filtering on board
}

// The SpaceTimeDB equivalent types

/// Reducer are actions called by the front to change the application state
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum Reducer {
    Connect,
    CreateNode,
    CreateEdge,
    MoveNode,
    DeleteNode,
    FreezeNodeData,
    UpdateNodeValue, // but don't freeze
    CreateNewConnectedNode,
}

/// Message sent by the client: it contains the action to be performed and the data needed for that action
/// Note that the payload will be parsed in a second time
/// For a Reducer `r` the payload will be of type `{r}Payload` or a Node, Edge, User.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ClientMessage {
    pub reducer: Reducer,
    pub payload: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ConnectPayload {
    pub client_id: i64,
    pub board_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MoveNodePayload {
    pub id: String,
    pub position_x: f64,
    pub position_y: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DeleteNodePayload {
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FreezeNodeDataPayload {
    pub id: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UpdateNodeValuePayload {
    pub id: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CreateNewConnectedNodePayload {
    pub source_node_id: String,
    pub source_handle: String,
    pub target_handle: String,
    pub node_type: String,
    pub node_data: String,
    pub uuid: String,
}

// types used to send data from the server to the client

/// Kind of update perfomed in the DB: we can create new row, update or delete some
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum UpdateType {
    New,
    Update,
    Deleted,
}

/// The table of the DB that changed
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum DataChanged {
    User,
    Board,
    Node,
    Edge,
}

/// Message sent by the server to the client.
/// The payload is a type defined in the domain (Node, Edge, User, ...)
/// Or a list of such type
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ServerMessage {
    pub update_type: UpdateType,
    pub data_changed: DataChanged,
    pub payload: Vec<serde_json::Value>,
}

/// it is usually simpler to send a batch of messages to the clients
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ServerMessagesBatch {
    pub messages: Vec<ServerMessage>,
}
