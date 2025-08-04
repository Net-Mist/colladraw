use crate::edge::edge;
use spacetimedb::{ReducerContext, Table, reducer, table};

#[table(name = node, public)]
pub struct Node {
    // Random id defined by the front when creating the node. it follow the format `{node_type}={uuid}`.
    #[primary_key]
    id: String,

    // type matching one item of the `nodeTypes` collection in the Node Editor
    // Immutable field
    node_type: String,

    // for filtering on board. Immutable field
    board_id: String,

    // Immutable field
    data_type: String,

    position_x: f64,
    position_y: f64,

    data_frozen: bool,
    data_computed: String,
    computation_in_progress: bool,
}

#[reducer]
pub fn create_node(ctx: &ReducerContext, node: Node) -> Result<(), String> {
    ctx.db.node().insert(node);
    Ok(())
}

#[reducer]
pub fn delete_node(ctx: &ReducerContext, id: String) -> Result<(), String> {
    let node = ctx.db.node().id().find(&id).ok_or(format!("Node with id {} not found", id))?;
    ctx.db.node().delete(node);
    Ok(())
}

#[reducer]
pub fn move_node(
    ctx: &ReducerContext,
    id: String,
    position_x: f64,
    position_y: f64,
) -> Result<(), String> {
    let mut node = ctx.db.node().id().find(&id).ok_or(format!("Node with id {} not found", id))?;
    node.position_x = position_x;
    node.position_y = position_y;
    ctx.db.node().id().update(node);
    Ok(())
}

#[reducer]
pub fn freeze_node_data(
    ctx: &ReducerContext,
    id: String,
    data_computed: String,
) -> Result<(), String> {
    let mut node = ctx.db.node().id().find(&id).ok_or(format!("Node with id {} not found", id))?;
    if node.data_frozen {
        return Err("Node data is already frozen".to_string());
    }
    node.data_frozen = true;
    node.data_computed = data_computed;
    node.computation_in_progress = false;
    ctx.db.node().id().update(node);
    Ok(())
}

// createNewConnectedNode(sourceNode, sourceHandle, targetHandle, nodeType, nodeData)
#[reducer]
pub fn create_new_connected_node(
    ctx: &ReducerContext,
    source_node_id: String,
    source_handle: String,
    target_handle: String,
    node_type: String,
    node_data: String,
    uuid: String,
) -> Result<(), String> {
    let source_node = ctx
        .db
        .node()
        .id()
        .find(&source_node_id)
        .ok_or(format!("Source node with id {} not found", source_node_id))?;

    let new_node_id = format!("{}={}", node_type, uuid);
    let target_handle = format!("{}&{}", target_handle, new_node_id);
    ctx.db.node().insert(Node {
        id: new_node_id.clone(),
        node_type,
        board_id: source_node.board_id.clone(),
        data_type: "".to_string(), // should not be needed here, as it is not a processing node
        position_x: source_node.position_x + 500.0,
        position_y: source_node.position_y,
        data_frozen: true,
        data_computed: node_data,
        computation_in_progress: false,
    });
    ctx.db.edge().insert(crate::edge::Edge {
        id: format!("{source_handle}|{target_handle}"),
        source: source_node_id,
        target: new_node_id,
        source_handle,
        target_handle,
        style: "default".to_string(),
        data_label: "".to_string(),
        board_id: source_node.board_id.clone(),
    });

    Ok(())
}
