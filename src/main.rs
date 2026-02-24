use autosurgeon::{Hydrate, Reconcile};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Instant;

#[derive(Debug, Clone, Reconcile, Hydrate, Deserialize)]
pub struct UserSummary {
    /// Unique identifier for the user.
    pub id: String,
    /// The user's chosen username, if set.
    pub username: Option<String>,
    /// The user's display name, if set.
    pub display_name: Option<String>,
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
pub struct DocInfo {
    /// The name of the document.
    pub name: String,
    /// The type of the document (e.g., "notebook", "theory").
    pub type_name: String,
    /// All permissions on this document (users and public).
    pub permissions: Vec<PermissionInfo>,
    /// When this document was created (timestamp in milliseconds).
    pub created_at: i64,
    /// When this document was deleted, if applicable (timestamp in milliseconds).
    pub deleted_at: Option<i64>,
}

#[derive(Debug, Clone, Reconcile, Hydrate, Deserialize)]
pub struct UserState {
    /// The document refs accessible to the user, keyed by ref UUID string.
    pub documents: HashMap<String, DocInfo>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Read the JSON file
    let json_str = std::fs::read_to_string("src/example.json")?;
    let user_state: UserState = serde_json::from_str(&json_str)?;

    println!(
        "Loaded user state with {} documents",
        user_state.documents.len()
    );

    // Create Automerge document and time the reconcile operation
    let mut doc = automerge::Automerge::new();

    let start = Instant::now();
    let result = doc.transact(|tx| autosurgeon::reconcile(tx, user_state));
    let duration = start.elapsed();

    match result {
        Ok(_) => {
            println!("Reconcile took: {:?}", duration);
        }
        Err(e) => {
            eprintln!("Error during reconcile: {:?}", e);
            std::process::exit(1);
        }
    }

    Ok(())
}
