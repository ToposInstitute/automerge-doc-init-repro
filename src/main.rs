use automerge::transaction::Transactable;
use autosurgeon::{Hydrate, Reconcile, Text};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::time::Instant;

/// User profile / known-user info, mirroring backend `UserInfo`.
#[derive(Debug, Clone, Reconcile, Hydrate, Deserialize)]
#[serde(from = "UserInfoJson")]
pub struct UserInfo {
    pub username: Option<Text>,
    pub display_name: Option<Text>,
}

#[derive(Deserialize)]
struct UserInfoJson {
    username: Option<String>,
    #[serde(rename = "displayName")]
    display_name: Option<String>,
}

impl From<UserInfoJson> for UserInfo {
    fn from(json: UserInfoJson) -> Self {
        UserInfo {
            username: json.username.map(Text::from),
            display_name: json.display_name.map(Text::from),
        }
    }
}

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, Reconcile, Hydrate,
)]
pub enum PermissionLevel {
    Read,
    Write,
    Maintain,
    Own,
}

/// A single permission entry. `user` is the subject user-id string,
/// or `None` for the public "anyone" permission.
#[derive(Debug, Clone, Reconcile, Hydrate, Deserialize)]
pub struct PermissionInfo {
    pub user: Option<String>,
    pub level: PermissionLevel,
}

/// Relationship between two documents.
#[derive(Debug, Clone, Reconcile, Hydrate, Deserialize)]
#[serde(from = "RelationInfoJson")]
pub struct RelationInfo {
    pub ref_id: String,
    pub relation_type: String,
}

#[derive(Deserialize)]
struct RelationInfoJson {
    #[serde(rename = "refId")]
    ref_id: String,
    #[serde(rename = "relationType")]
    relation_type: String,
}

impl From<RelationInfoJson> for RelationInfo {
    fn from(json: RelationInfoJson) -> Self {
        RelationInfo {
            ref_id: json.ref_id,
            relation_type: json.relation_type,
        }
    }
}

/// Lightweight snapshot metadata.
#[derive(Debug, Clone, Reconcile, Hydrate, Deserialize)]
#[serde(from = "SnapshotInfoJson")]
pub struct SnapshotInfo {
    pub parent: Option<i32>,
    pub created_at: i64,
    pub heads: Vec<String>,
}

#[derive(Deserialize)]
struct SnapshotInfoJson {
    parent: Option<i32>,
    #[serde(rename = "createdAt")]
    created_at: DateTime<Utc>,
    heads: Vec<String>,
}

impl From<SnapshotInfoJson> for SnapshotInfo {
    fn from(json: SnapshotInfoJson) -> Self {
        SnapshotInfo {
            parent: json.parent,
            created_at: json.created_at.timestamp_millis(),
            heads: json.heads,
        }
    }
}

#[derive(Debug, Clone, Reconcile, Hydrate, Deserialize)]
#[serde(from = "DocInfoJson")]
pub struct DocInfo {
    pub name: Text,
    pub type_name: Text,
    pub theory: Option<String>,
    pub permissions: Vec<PermissionInfo>,
    pub created_at: i64,
    pub deleted_at: Option<i64>,
    pub current_snapshot_updated_at: i64,
    pub current_snapshot: i32,
    pub snapshots: HashMap<String, SnapshotInfo>,
    pub depends_on: Vec<RelationInfo>,
    pub used_by: Vec<RelationInfo>,
}

#[derive(Deserialize)]
struct DocInfoJson {
    name: String,
    #[serde(rename = "typeName")]
    type_name: String,
    theory: Option<String>,
    permissions: Vec<PermissionInfo>,
    #[serde(rename = "createdAt")]
    created_at: DateTime<Utc>,
    #[serde(rename = "deletedAt")]
    deleted_at: Option<DateTime<Utc>>,
    #[serde(rename = "currentSnapshotUpdatedAt")]
    current_snapshot_updated_at: DateTime<Utc>,
    #[serde(rename = "currentSnapshot")]
    current_snapshot: i32,
    snapshots: HashMap<String, SnapshotInfo>,
    #[serde(rename = "dependsOn")]
    depends_on: Vec<RelationInfo>,
    #[serde(rename = "usedBy")]
    used_by: Vec<RelationInfo>,
}

impl From<DocInfoJson> for DocInfo {
    fn from(json: DocInfoJson) -> Self {
        DocInfo {
            name: Text::from(json.name),
            type_name: Text::from(json.type_name),
            theory: json.theory,
            permissions: json.permissions,
            created_at: json.created_at.timestamp_millis(),
            deleted_at: json.deleted_at.map(|d| d.timestamp_millis()),
            current_snapshot_updated_at: json.current_snapshot_updated_at.timestamp_millis(),
            current_snapshot: json.current_snapshot,
            snapshots: json.snapshots,
            depends_on: json.depends_on,
            used_by: json.used_by,
        }
    }
}

#[derive(Debug, Clone, Reconcile, Hydrate, Deserialize)]
#[serde(from = "UserStateJson")]
pub struct UserState {
    pub profile: UserInfo,
    pub known_users: HashMap<String, UserInfo>,
    pub documents: HashMap<String, DocInfo>,
}

#[derive(Deserialize)]
struct UserStateJson {
    profile: UserInfo,
    #[serde(rename = "knownUsers")]
    known_users: HashMap<String, UserInfo>,
    documents: HashMap<String, DocInfo>,
}

impl From<UserStateJson> for UserState {
    fn from(json: UserStateJson) -> Self {
        UserState {
            profile: json.profile,
            known_users: json.known_users,
            documents: json.documents,
        }
    }
}

/// Insert a JSON value into a map property.
fn insert_value_into_map<'a>(
    tx: &mut automerge::transaction::Transaction<'a>,
    parent: &automerge::ObjId,
    key: &str,
    value: &Value,
) -> Result<(), automerge::AutomergeError> {
    match value {
        Value::String(s) => {
            let text_id = tx.put_object(parent, key, automerge::ObjType::Text)?;
            tx.splice_text(&text_id, 0, 0, s.as_str())?;
        }
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                tx.put(parent, key, i)?;
            } else if let Some(f) = n.as_f64() {
                tx.put(parent, key, f)?;
            }
        }
        Value::Bool(b) => {
            tx.put(parent, key, *b)?;
        }
        Value::Null => {
            tx.put(parent, key, ())?;
        }
        Value::Object(map) => {
            let obj_id = tx.put_object(parent, key, automerge::ObjType::Map)?;
            for (nested_key, nested_val) in map {
                insert_value_into_map(tx, &obj_id, nested_key.as_str(), nested_val)?;
            }
        }
        Value::Array(arr) => {
            let list_id = tx.put_object(parent, key, automerge::ObjType::List)?;
            for (i, item) in arr.iter().enumerate() {
                insert_value_into_list(tx, &list_id, i, item)?;
            }
        }
    }
    Ok(())
}

/// Insert a JSON value into a list at index.
fn insert_value_into_list<'a>(
    tx: &mut automerge::transaction::Transaction<'a>,
    parent: &automerge::ObjId,
    index: usize,
    value: &Value,
) -> Result<(), automerge::AutomergeError> {
    match value {
        Value::String(s) => {
            let text_id = tx.insert_object(parent, index, automerge::ObjType::Text)?;
            tx.splice_text(&text_id, 0, 0, s.as_str())?;
        }
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                tx.insert(parent, index, i)?;
            } else if let Some(f) = n.as_f64() {
                tx.insert(parent, index, f)?;
            }
        }
        Value::Bool(b) => {
            tx.insert(parent, index, *b)?;
        }
        Value::Null => {
            tx.insert(parent, index, ())?;
        }
        Value::Object(map) => {
            let obj_id = tx.insert_object(parent, index, automerge::ObjType::Map)?;
            for (nested_key, nested_val) in map {
                insert_value_into_map(tx, &obj_id, nested_key.as_str(), nested_val)?;
            }
        }
        Value::Array(arr) => {
            let list_id = tx.insert_object(parent, index, automerge::ObjType::List)?;
            for (i, item) in arr.iter().enumerate() {
                insert_value_into_list(tx, &list_id, i, item)?;
            }
        }
    }
    Ok(())
}

/// Populate an automerge document from a JSON value.
fn populate_automerge_from_json<'a>(
    tx: &mut automerge::transaction::Transaction<'a>,
    obj_id: &automerge::ObjId,
    value: &Value,
) -> Result<(), automerge::AutomergeError> {
    let Value::Object(map) = value else {
        let value_type = match value {
            Value::Null => "Null",
            Value::Bool(_) => "Bool",
            Value::Number(_) => "Number",
            Value::String(_) => "String",
            Value::Array(_) => "Array",
            Value::Object(_) => unreachable!(),
        };

        return Err(automerge::AutomergeError::InvalidValueType {
            expected: "Object".to_string(),
            unexpected: format!("{} as document root", value_type),
        });
    };

    for (key, val) in map {
        insert_value_into_map(tx, obj_id, key.as_str(), val)?;
    }

    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Read the JSON file
    let json_str = std::fs::read_to_string("src/example.json")?;

    println!("=== Comparing autosurgeon vs custom automerge_json approach ===\n");

    // Test 1: Autosurgeon approach
    println!("--- Test 1: Autosurgeon ---");
    let user_state: UserState = serde_json::from_str(&json_str)?;
    println!(
        "Loaded user state: {} documents, {} known users",
        user_state.documents.len(),
        user_state.known_users.len(),
    );

    let mut doc1 = automerge::Automerge::new();
    let start = Instant::now();
    let result = doc1.transact(|tx| autosurgeon::reconcile(tx, user_state));
    let duration1 = start.elapsed();

    match result {
        Ok(_) => {
            println!(
                "✓ Autosurgeon reconcile took: {:?} ({} ms)",
                duration1,
                duration1.as_millis()
            );
        }
        Err(e) => {
            eprintln!("✗ Error during autosurgeon reconcile: {:?}", e);
            std::process::exit(1);
        }
    }

    // Test 2: Custom automerge_json approach
    println!("\n--- Test 2: Custom automerge_json ---");
    let json_value: Value = serde_json::from_str(&json_str)?;

    let mut doc2 = automerge::Automerge::new();
    let start = Instant::now();
    let result =
        doc2.transact(|tx| populate_automerge_from_json(tx, &automerge::ROOT, &json_value));
    let duration2 = start.elapsed();

    match result {
        Ok(_) => {
            println!(
                "✓ Custom automerge_json took: {:?} ({} ms)",
                duration2,
                duration2.as_millis()
            );
        }
        Err(e) => {
            eprintln!("✗ Error during custom automerge_json insertion: {:?}", e);
            std::process::exit(1);
        }
    }

    // Comparison
    println!("\n=== Performance Comparison ===");
    println!("Autosurgeon:          {} ms", duration1.as_millis());
    println!("Custom automerge_json: {} ms", duration2.as_millis());

    let speedup = duration1.as_secs_f64() / duration2.as_secs_f64();
    if speedup > 1.0 {
        println!("Custom automerge_json is {:.2}x faster", speedup);
    } else {
        println!("Autosurgeon is {:.2}x faster", 1.0 / speedup);
    }

    Ok(())
}
