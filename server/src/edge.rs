use spacetimedb::{ReducerContext, Table, reducer, table};

#[table(name = edge, public)]
pub struct Edge {
    #[primary_key]
    pub id: String, // very likely `{source_id}|{target_id}`
    pub source: String, // Node ID
    pub target: String, // Node ID
    pub source_handle: String,
    pub target_handle: String,
    pub style: String, // TODO : remove this, as it is not used
    pub data_label: String,

    pub board_id: String, // for filtering on board
}

#[reducer]
pub fn create_edge(ctx: &ReducerContext, edge: Edge) -> Result<(), String> {
    ctx.db.edge().insert(edge);
    Ok(())
}

#[reducer]
pub fn delete_edge(ctx: &ReducerContext, id: String) -> Result<(), String> {
    let edge = ctx.db.edge().id().find(&id).ok_or(format!("Edge with id {} not found", id))?;
    ctx.db.edge().delete(edge);
    Ok(())
}
