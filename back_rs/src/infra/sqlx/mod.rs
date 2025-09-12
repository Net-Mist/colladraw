use std::path::Path;

use sqlx::sqlite::SqlitePoolOptions;

use anyhow::Context;
use anyhow::Result;

use crate::domain::Edge;
use crate::domain::Node;

pub async fn create_connection_pool(db_path: &Path) -> Result<sqlx::Pool<sqlx::Sqlite>> {
    let db_path = db_path
        .to_str()
        .ok_or_else(|| anyhow::anyhow!("Invalid database path: {:?}", db_path))?;
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&format!("{db_path}/?mode=rwc"))
        .await
        .context(format!("Unable to connect the the database at {db_path}"))?;
    Ok(pool)
}

pub async fn create_tables(pool: &sqlx::Pool<sqlx::Sqlite>) -> Result<()> {
    sqlx::query!(
        "CREATE TABLE IF NOT EXISTS board (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT UNIQUE NOT NULL
        )",
    )
    .execute(pool)
    .await
    .context("Failed to create board table")?;

    sqlx::query!(
        "CREATE TABLE IF NOT EXISTS user (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT UNIQUE NOT NULL
        )",
    )
    .execute(pool)
    .await
    .context("Failed to create user table")?;

    // N-2-N relationship between board and user to get connected users
    sqlx::query!(
        "CREATE TABLE IF NOT EXISTS board_user (
            board_id INTEGER,
            user_id INTEGER,
            online BOOLEAN,
            PRIMARY KEY (board_id, user_id),
            FOREIGN KEY (board_id) REFERENCES board(id),
            FOREIGN KEY (user_id) REFERENCES user(id)
        )",
    )
    .execute(pool)
    .await
    .context("Failed to create board_user table")?;

    sqlx::query!(
        "CREATE TABLE IF NOT EXISTS message (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            sender INTEGER,
            sent TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
            text TEXT,
            board_id INTEGER,
            FOREIGN KEY (sender) REFERENCES user(id),
            FOREIGN KEY (board_id) REFERENCES board(id)
        )",
    )
    .execute(pool)
    .await
    .context("Failed to create message table")?;

    sqlx::query!(
        "CREATE TABLE IF NOT EXISTS node (
            id INTEGER PRIMARY KEY,
            node_id TEXT NOT NULL UNIQUE,
            node_type TEXT NOT NULL,
            board_id INTEGER NOT NULL,
            data_type TEXT NOT NULL,
            position_x REAL NOT NULL,
            position_y REAL NOT NULL,
            data_frozen BOOLEAN NOT NULL DEFAULT 0,
            data_computed TEXT,
            computation_in_progress BOOLEAN NOT NULL DEFAULT 0,
            FOREIGN KEY (board_id) REFERENCES board(id)
        )",
    )
    .execute(pool)
    .await
    .context("Failed to create node table")?;

    sqlx::query!(
        "CREATE TABLE IF NOT EXISTS edge (
            id INTEGER PRIMARY KEY,

            edge_id TEXT NOT NULL UNIQUE,
            source TEXT NOT NULL,
            target TEXT NOT NULL,
            source_handle TEXT NOT NULL,
            target_handle TEXT NOT NULL,
            data_label TEXT,
            board_id INTEGER,
            FOREIGN KEY (source) REFERENCES node(node_id),
            FOREIGN KEY (target) REFERENCES node(node_id),
            FOREIGN KEY (board_id) REFERENCES board(id)
        )",
    )
    .execute(pool)
    .await
    .context("Failed to create edge table")?;

    Ok(())
}

pub async fn create_board(pool: &sqlx::Pool<sqlx::Sqlite>, board_name: &str) -> Result<i64> {
    let id = sqlx::query!("INSERT INTO board (name) VALUES (?)", board_name)
        .execute(pool)
        .await
        .context("Failed to create board")?
        .last_insert_rowid();
    Ok(id)
}

pub async fn create_or_get_board(pool: &sqlx::Pool<sqlx::Sqlite>, board_name: &str) -> Result<i64> {
    let row = sqlx::query!("SELECT id FROM board WHERE name = ?", board_name)
        .fetch_optional(pool)
        .await
        .context("Failed to query board")?;
    if let Some(row) = row {
        Ok(row.id.context("Board id is null")?)
    } else {
        create_board(pool, board_name).await
    }
}

pub async fn create_user(pool: &sqlx::Pool<sqlx::Sqlite>, user_name: &str) -> Result<i64> {
    let id = sqlx::query!("INSERT INTO user (name) VALUES (?)", user_name)
        .execute(pool)
        .await
        .context(format!("Failed to create user {user_name}"))?
        .last_insert_rowid();
    Ok(id)
}

pub async fn get_user_name(pool: &sqlx::Pool<sqlx::Sqlite>, user_id: i64) -> Result<String> {
    let row = sqlx::query!("SELECT name FROM user WHERE id = ?", user_id)
        .fetch_one(pool)
        .await
        .context("Failed to get user")?;
    Ok(row.name)
}

pub async fn get_user_id(pool: &sqlx::Pool<sqlx::Sqlite>, user_name: &str) -> Result<i64> {
    let row = sqlx::query!("SELECT id FROM user WHERE name = ?", user_name)
        .fetch_one(pool)
        .await
        .context("Failed to get user")?;
    row.id.context("User id is null")
}

pub async fn create_message(
    pool: &sqlx::Pool<sqlx::Sqlite>,
    sender_id: i64,
    text: &str,
    board_id: i64,
) -> Result<()> {
    sqlx::query!(
        "INSERT INTO message (sender, text, board_id) VALUES (?, ?, ?)",
        sender_id,
        text,
        board_id
    )
    .execute(pool)
    .await
    .context("Failed to create message")?;
    Ok(())
}

pub async fn create_node(
    pool: &sqlx::Pool<sqlx::Sqlite>,
    node: &Node,
    board_id: i64,
) -> Result<()> {
    sqlx::query!(
        "INSERT INTO node (node_id, node_type, board_id, data_type, position_x, position_y, data_frozen, data_computed, computation_in_progress) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        node.id,
        node.node_type,
        board_id,
        node.data_type,
        node.position_x,
        node.position_y,
        node.data_frozen,
        node.data_computed,
        node.computation_in_progress,
    )
    .execute(pool)
    .await
    .context("Failed to create node")?;
    Ok(())
}

pub async fn delete_node(pool: &sqlx::Pool<sqlx::Sqlite>, node_id: &str) -> Result<()> {
    sqlx::query!("DELETE FROM node WHERE node_id = ?", node_id)
        .execute(pool)
        .await
        .context("Failed to delete node")?;
    Ok(())
}

pub async fn move_node(
    pool: &sqlx::Pool<sqlx::Sqlite>,
    node_id: &str,
    position_x: f64,
    position_y: f64,
) -> Result<()> {
    sqlx::query!(
        "UPDATE node SET position_x = ?, position_y = ? WHERE node_id = ?",
        position_x,
        position_y,
        node_id
    )
    .execute(pool)
    .await
    .context("Failed to move node")?;
    Ok(())
}

pub async fn get_node(
    pool: &sqlx::Pool<sqlx::Sqlite>,
    node_id: &str,
) -> Result<crate::domain::Node> {
    let row = sqlx::query!("SELECT * FROM node WHERE node_id = ?", node_id)
        .fetch_optional(pool)
        .await
        .context("Failed to get node")?;
    if let Some(row) = row {
        Ok(crate::domain::Node {
            id: row.node_id,
            node_type: row.node_type,
            data_type: row.data_type,
            position_x: row.position_x,
            position_y: row.position_y,
            data_frozen: row.data_frozen,
            data_computed: row.data_computed.unwrap_or_default(),
            computation_in_progress: row.computation_in_progress,
        })
    } else {
        Err(anyhow::anyhow!("Node not found"))
    }
}

pub async fn freeze_node_data(
    pool: &sqlx::Pool<sqlx::Sqlite>,
    node_id: &str,
    data_computed: &str,
) -> Result<()> {
    sqlx::query!(
        "UPDATE node SET data_frozen = 1, data_computed = ?, computation_in_progress = 0 WHERE node_id = ?",
        data_computed,
        node_id
    )
    .execute(pool)
    .await
    .context("Failed to freeze node data")?;
    Ok(())
}

pub async fn update_node_value(
    pool: &sqlx::Pool<sqlx::Sqlite>,
    node_id: &str,
    data_computed: &str,
) -> Result<()> {
    sqlx::query!(
        "UPDATE node SET data_computed = ?, computation_in_progress = 0 WHERE node_id = ?",
        data_computed,
        node_id
    )
    .execute(pool)
    .await
    .context("Failed to update node value")?;
    Ok(())
}

pub async fn create_new_connected_node(
    pool: &sqlx::Pool<sqlx::Sqlite>,
    source_node_id: String,
    source_handle: String,
    target_handle: String,
    node_type: String,
    node_data: String,
    uuid: String, // TODO remove, can be generated with rust
) -> Result<(Node, Edge)> {
    let source_node = sqlx::query!("SELECT * FROM node WHERE node_id = ?", source_node_id)
        .fetch_one(pool)
        .await
        .context("Source node not found")?;

    let new_node_id = format!("{node_type}={uuid}");
    let target_handle = format!("{target_handle}&{new_node_id}");
    let position_x = source_node.position_x + 500.0;

    let new_node = Node {
        id: new_node_id,
        node_type,
        data_type: "text".into(),
        position_x,
        position_y: source_node.position_y,
        data_frozen: true,
        data_computed: node_data,
        computation_in_progress: false,
    };

    create_node(pool, &new_node, source_node.board_id.unwrap()).await?;
    let edge_id = format!("{source_node_id}|{}", &new_node.id);

    let new_edge = Edge {
        id: edge_id,
        source: source_node_id,
        target: new_node.id.clone(),
        source_handle,
        target_handle,
        data_label: "".into(),
    };

    create_edge(pool, &new_edge, source_node.board_id.unwrap()).await?;

    Ok((new_node, new_edge))
}

pub async fn create_edge(
    pool: &sqlx::Pool<sqlx::Sqlite>,
    edge: &Edge,
    board_id: i64,
) -> Result<()> {
    sqlx::query!(
        "INSERT INTO edge (edge_id, source, target, source_handle, target_handle, data_label, board_id) VALUES (?, ?, ?, ?, ?, ?, ?)",
        edge.id,
        edge.source,
        edge.target,
        edge.source_handle,
        edge.target_handle,
        edge.data_label,
        board_id,
    )
    .execute(pool)
    .await
    .context("Failed to create edge")?;
    Ok(())
}

pub async fn delete_edge(pool: &sqlx::Pool<sqlx::Sqlite>, edge_id: &str) -> Result<()> {
    sqlx::query!("DELETE FROM edge WHERE edge_id = ?", edge_id)
        .execute(pool)
        .await
        .context("Failed to delete edge")?;
    Ok(())
}

pub async fn get_node_from_board(
    pool: &sqlx::Pool<sqlx::Sqlite>,
    board_id: i64,
) -> Result<Vec<crate::domain::Node>> {
    let rows = sqlx::query!("SELECT * FROM node WHERE board_id = ?", board_id)
        .fetch_all(pool)
        .await
        .context("Failed to get nodes from board")?
        .into_iter()
        .map(|row| crate::domain::Node {
            id: row.node_id,
            node_type: row.node_type,
            data_type: row.data_type,
            position_x: row.position_x,
            position_y: row.position_y,
            data_frozen: row.data_frozen,
            data_computed: row.data_computed.unwrap_or_default(),
            computation_in_progress: row.computation_in_progress,
        })
        .collect();
    Ok(rows)
}

pub async fn get_edge_from_board(
    pool: &sqlx::Pool<sqlx::Sqlite>,
    board_id: i64,
) -> Result<Vec<crate::domain::Edge>> {
    let rows = sqlx::query!("SELECT * FROM edge WHERE board_id = ?", board_id)
        .fetch_all(pool)
        .await
        .context("Failed to get edges from board")?
        .into_iter()
        .map(|row| crate::domain::Edge {
            id: row.edge_id,
            source: row.source,
            target: row.target,
            source_handle: row.source_handle,
            target_handle: row.target_handle,
            data_label: row.data_label.unwrap_or_default(),
        })
        .collect();
    Ok(rows)
}

pub async fn get_user_from_board(
    pool: &sqlx::Pool<sqlx::Sqlite>,
    board_id: i64,
) -> Result<Vec<crate::domain::User>> {
    let rows = sqlx::query!("SELECT user.id, user.name, board_user.online FROM user, board_user, board WHERE board.id = board_user.board_id AND user.id = board_user.user_id AND board.id = ?", board_id)
        .fetch_all(pool)
        .await
        .context("Failed to get users from board")?
        .into_iter()
        .map(|row| crate::domain::User {
            id: row.id,
            name: row.name,
            online: row.online.unwrap_or_default(),
        })
        .collect();
    Ok(rows)
}

pub async fn set_user_online_status(
    pool: &sqlx::Pool<sqlx::Sqlite>,
    user_id: i64,
    board_id: i64,
    online: bool,
) -> Result<()> {
    sqlx::query!(
        "INSERT OR REPLACE INTO board_user (board_id, user_id, online) VALUES (?, ?, ?)",
        board_id,
        user_id,
        online
    )
    .execute(pool)
    .await
    .context("Failed to set user online status")?;
    Ok(())
}

/// when starting the app, disconnect all users
pub async fn set_all_user_disconnected(pool: &sqlx::Pool<sqlx::Sqlite>) -> Result<()> {
    sqlx::query!("UPDATE board_user SET online = ?", false,)
        .execute(pool)
        .await
        .context("Failed to set all users disconnected")?;
    Ok(())
}

#[cfg(test)]
pub mod tests {
    use std::{
        env,
        path::PathBuf,
        time::{SystemTime, UNIX_EPOCH},
    };

    use super::*;

    pub fn tmp_db_path() -> PathBuf {
        let tmp_dir = env::temp_dir();
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let db_path = tmp_dir.join(format!("test_db_{unique}.sqlite"));
        println!("Using temporary database at: {}", db_path.display());
        db_path
    }

    #[tokio::test]
    async fn test_create_board() {
        let db_path = tmp_db_path();
        let pool = create_connection_pool(&db_path).await.unwrap();
        create_tables(&pool).await.unwrap();

        let board_name = "Test Board";
        create_board(&pool, board_name).await.unwrap();
        let row = sqlx::query!("SELECT name FROM board WHERE name = ?", board_name)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(row.name, board_name, "Board name does not match");
        let _ = std::fs::remove_file(db_path);
    }

    #[tokio::test]
    async fn test_create_two_similar_board() {
        let db_path = tmp_db_path();
        let pool = create_connection_pool(&db_path).await.unwrap();
        create_tables(&pool).await.unwrap();

        let board_name = "Test Board";
        create_board(&pool, board_name).await.unwrap();
        let result = create_board(&pool, board_name).await;
        assert!(
            result.is_err(),
            "Expected error when creating a board with an existing name"
        );
        let err = format!("{:#}", result.unwrap_err());
        println!("Error: {}", &err);
        assert!(err.to_string().contains("UNIQUE constraint failed"));
        let _ = std::fs::remove_file(db_path);
    }

    #[tokio::test]
    async fn test_create_connection_pool() {
        let db_path = PathBuf::from("test_db.sqlite");
        // remove file if it exists
        // note: keeping it is practical for using sqlx validation features
        let _ = std::fs::remove_file(&db_path);
        let pool = create_connection_pool(&db_path).await;
        assert!(
            pool.is_ok(),
            "Failed to create connection pool: {:?}",
            pool.err()
        );
        let pool = pool.unwrap();
        let result = create_tables(&pool).await;
        assert!(
            result.is_ok(),
            "Failed to create tables: {:?}",
            result.err()
        );
    }
}
