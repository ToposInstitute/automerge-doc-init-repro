use automerge::transaction::Transactable;
use autosurgeon::{Hydrate, Reconcile, Text};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::time::Instant;

#[derive(Debug, Clone, Reconcile, Hydrate, Deserialize)]
#[serde(from = "UserSummaryJson")]
pub struct UserSummary {
    /// Unique identifier for the user.
    pub id: Text,
    /// The user's chosen username, if set.
    pub username: Option<Text>,
    /// The user's display name, if set.
    pub display_name: Option<Text>,
}

#[derive(Deserialize)]
struct UserSummaryJson {
    id: String,
    username: Option<String>,
    display_name: Option<String>,
}

impl From<UserSummaryJson> for UserSummary {
    fn from(json: UserSummaryJson) -> Self {
        UserSummary {
            id: Text::from(json.id),
            username: json.username.map(Text::from),
            display_name: json.display_name.map(Text::from),
        }
    }
}

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, Reconcile, Hydrate,
)]
pub enum PermissionLevel {
    /// Read-only access to the document.
    Read,
    /// Read and write access to the document.
    Write,
    /// Read, write, and manage access to the document.
    Maintain,
    /// Full ownership of the document.
    Own,
}

/// A single permission entry for a document in user state.
///
/// Represents one user's (or the public "anyone") permission level on a document.
#[derive(Debug, Clone, Reconcile, Hydrate, Deserialize)]
pub struct PermissionInfo {
    /// The user this permission applies to, or `None` for the public "anyone" permission.
    pub user: Option<UserSummary>,
    /// The permission level granted.
    pub level: PermissionLevel,
}

#[derive(Debug, Clone, Reconcile, Hydrate, Deserialize)]
#[serde(from = "DocInfoJson")]
pub struct DocInfo {
    /// The name of the document.
    pub name: Text,
    /// The type of the document (e.g., "notebook", "theory").
    pub type_name: Text,
    /// All permissions on this document (users and public).
    pub permissions: Vec<PermissionInfo>,
    /// When this document was created (timestamp in milliseconds).
    pub created_at: i64,
    /// When this document was deleted, if applicable (timestamp in milliseconds).
    pub deleted_at: Option<i64>,
}

#[derive(Deserialize)]
struct DocInfoJson {
    name: String,
    type_name: String,
    permissions: Vec<PermissionInfo>,
    created_at: i64,
    deleted_at: Option<i64>,
}

impl From<DocInfoJson> for DocInfo {
    fn from(json: DocInfoJson) -> Self {
        DocInfo {
            name: Text::from(json.name),
            type_name: Text::from(json.type_name),
            permissions: json.permissions,
            created_at: json.created_at,
            deleted_at: json.deleted_at,
        }
    }
}

#[derive(Debug, Clone, Reconcile, Hydrate, Deserialize)]
pub struct UserState {
    /// The document refs accessible to the user, keyed by ref UUID string.
    pub documents: HashMap<String, DocInfo>,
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
        "Loaded user state with {} documents",
        user_state.documents.len()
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
