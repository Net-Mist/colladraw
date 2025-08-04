use spacetimedb::{Identity, ReducerContext, Table, Timestamp, reducer, table};

pub mod edge;
pub mod node;

#[table(name = user, public)]
pub struct User {
    #[primary_key]
    identity: Identity,
    name: Option<String>,
    online: bool,
}

#[table(name = message, public)]
pub struct Message {
    sender: Identity,
    sent: Timestamp,
    text: String,

    board_id: String, // for filtering on board
}

#[table(name = board, public)]
pub struct Board {
    #[primary_key]
    name: String,
    messages: Vec<Message>,
    users: Vec<Identity>,
}

// TODO
// #[reducer]
// pub fn delete_nodes_and_edges

#[reducer]
pub fn set_name(ctx: &ReducerContext, name: String) -> Result<(), String> {
    let validated_name = validate_name(name)?;
    if let Some(user) = ctx.db.user().identity().find(ctx.sender) {
        ctx.db.user().identity().update(User {
            name: Some(validated_name),
            ..user
        });
        Ok(())
    } else {
        Err("Cannot set name for unknown user".to_string())
    }
}

fn validate_name(name: String) -> Result<String, String> {
    if name.is_empty() {
        Err("Names must not be empty".to_string())
    } else {
        Ok(name)
    }
}

#[reducer]
pub fn send_message(ctx: &ReducerContext, text: String, board_id: String) -> Result<(), String> {
    let validated_text = validate_message(text)?;
    log::info!("Sending message: {}", validated_text);
    ctx.db.message().insert(Message {
        sender: ctx.sender,
        sent: ctx.timestamp,
        text: validated_text,
        board_id: board_id,
    });
    Ok(())
}

fn validate_message(text: String) -> Result<String, String> {
    if text.is_empty() {
        Err("Messages must not be empty".to_string())
    } else {
        Ok(text)
    }
}

#[reducer(init)]
pub fn init(_ctx: &ReducerContext) {
    // Called when the module is initially published
}

#[reducer(client_connected)]
pub fn identity_connected(ctx: &ReducerContext) {
    let user = ctx.db.user().identity().find(ctx.sender);
    if let Some(user) = user {
        // update the user to be online
        ctx.db.user().identity().update(User {
            online: true,
            ..user
        });
    } else {
        // create a new User
        ctx.db.user().insert(User {
            identity: ctx.sender,
            name: None,
            online: true,
        });
    }
}

#[reducer(client_disconnected)]
pub fn identity_disconnected(ctx: &ReducerContext) {
    let user = ctx.db.user().identity().find(ctx.sender);
    if let Some(user) = user {
        // update the user to be offline
        ctx.db.user().identity().update(User {
            online: false,
            ..user
        });
    } else {
        log::warn!("Disconnect event for unknown user with identity {:?}", ctx.sender);
    }
}
