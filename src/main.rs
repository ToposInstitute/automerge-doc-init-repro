use automerge::ReadDoc;
use automerge::transaction::Transactable;
use autosurgeon::{Hydrate, Reconcile, Text};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::time::{Duration, Instant};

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

// ============================================================================
// Parallel "String" variant: same shape as the types above but with `String`
// scalar fields instead of `autosurgeon::Text` collaborative text objects.
// Used to measure the cost of Text vs String in autosurgeon reconcile.
// ============================================================================
mod str_variant {
    use super::{PermissionInfo, RelationInfo, SnapshotInfo};
    use autosurgeon::{Hydrate, Reconcile};
    use chrono::{DateTime, Utc};
    use serde::Deserialize;
    use std::collections::HashMap;

    #[derive(Debug, Clone, Reconcile, Hydrate, Deserialize)]
    #[serde(from = "UserInfoJson")]
    pub struct UserInfo {
        pub username: Option<String>,
        pub display_name: Option<String>,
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
                username: json.username,
                display_name: json.display_name,
            }
        }
    }

    #[derive(Debug, Clone, Reconcile, Hydrate, Deserialize)]
    #[serde(from = "DocInfoJson")]
    pub struct DocInfo {
        pub name: String,
        pub type_name: String,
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
                name: json.name,
                type_name: json.type_name,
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

/// Build a populated in-memory automerge doc from a UserState.
/// No save/reload — just an initial reconcile into a fresh doc.
fn build_populated_doc(state: &UserState) -> automerge::Automerge {
    let mut doc = automerge::Automerge::new();
    doc.transact(|tx| autosurgeon::reconcile(tx, state))
        .expect("initial reconcile must succeed");
    doc
}

/// Deterministic small mutation: rename one doc, add a depends_on entry, add one known_user.
/// Picks the lexicographically-minimum doc id so results are stable across runs
/// (HashMap iteration order is not).
fn small_mutation(state: &mut UserState) {
    if let Some(id) = state.documents.keys().min().cloned() {
        let doc = state.documents.get_mut(&id).unwrap();
        let mut s = doc.name.as_str().to_string();
        s.push_str(" (edited)");
        doc.name = Text::from(s);
        doc.depends_on.push(RelationInfo {
            ref_id: "00000000-0000-0000-0000-000000000000".to_string(),
            relation_type: "benchmark-added".to_string(),
        });
    }
    state.known_users.insert(
        "bench-user".to_string(),
        UserInfo {
            username: Some(Text::from("bench")),
            display_name: Some(Text::from("Bench User")),
        },
    );
}

/// Deterministic large mutation: touch every document's name and current_snapshot_updated_at.
fn large_mutation(state: &mut UserState) {
    for doc in state.documents.values_mut() {
        let mut s = doc.name.as_str().to_string();
        s.push('*');
        doc.name = Text::from(s);
        doc.current_snapshot_updated_at = doc.current_snapshot_updated_at.saturating_add(1);
    }
}

// ----- Parallel helpers for the String (scalar) variant --------------------

fn build_populated_doc_str(state: &str_variant::UserState) -> automerge::Automerge {
    let mut doc = automerge::Automerge::new();
    doc.transact(|tx| autosurgeon::reconcile(tx, state))
        .expect("initial reconcile must succeed");
    doc
}

fn small_mutation_str(state: &mut str_variant::UserState) {
    if let Some(id) = state.documents.keys().min().cloned() {
        let doc = state.documents.get_mut(&id).unwrap();
        doc.name.push_str(" (edited)");
        doc.depends_on.push(RelationInfo {
            ref_id: "00000000-0000-0000-0000-000000000000".to_string(),
            relation_type: "benchmark-added".to_string(),
        });
    }
    state.known_users.insert(
        "bench-user".to_string(),
        str_variant::UserInfo {
            username: Some("bench".to_string()),
            display_name: Some("Bench User".to_string()),
        },
    );
}

fn large_mutation_str(state: &mut str_variant::UserState) {
    for doc in state.documents.values_mut() {
        doc.name.push('*');
        doc.current_snapshot_updated_at = doc.current_snapshot_updated_at.saturating_add(1);
    }
}

/// Summary of multiple timed runs.
struct BenchResult {
    min: Duration,
    mean: Duration,
    /// Size in bytes of the changes produced by the reconcile in the first run.
    /// `None` when the scenario doesn't have a "before heads" (e.g. empty-doc insertion)
    /// or when change-bytes aren't meaningful.
    change_bytes: Option<usize>,
}

impl BenchResult {
    fn from_runs(runs: &[(Duration, Option<usize>)]) -> Self {
        assert!(!runs.is_empty());
        let min = runs.iter().map(|(d, _)| *d).min().unwrap();
        let total: Duration = runs.iter().map(|(d, _)| *d).sum();
        let mean = total / (runs.len() as u32);
        // Use the first run's change_bytes (should be deterministic across runs for our scenarios).
        let change_bytes = runs[0].1;
        Self { min, mean, change_bytes }
    }
}

/// Run `op` N times and aggregate results.
fn best_of_n<F>(n: usize, mut op: F) -> BenchResult
where
    F: FnMut() -> (Duration, Option<usize>),
{
    let mut runs = Vec::with_capacity(n);
    for _ in 0..n {
        runs.push(op());
    }
    BenchResult::from_runs(&runs)
}

const ITERATIONS: usize = 3;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Read the JSON file
    let json_str = std::fs::read_to_string("src/example.json")?;

    println!("=== Comparing reconcile scenarios (best-of-{}) ===\n", ITERATIONS);

    let user_state: UserState = serde_json::from_str(&json_str)?;
    println!(
        "Loaded user state: {} documents, {} known users",
        user_state.documents.len(),
        user_state.known_users.len(),
    );

    // Diagnostic: size of a populated doc.
    let populated_sample = build_populated_doc(&user_state);
    let populated_bytes = populated_sample.save().len();
    println!(
        "Populated doc save() size: {} bytes ({:.2} KiB)\n",
        populated_bytes,
        populated_bytes as f64 / 1024.0,
    );
    drop(populated_sample);

    // -------- Scenario 1: autosurgeon into an empty doc --------
    println!("--- Scenario 1: autosurgeon reconcile (empty doc) ---");
    let s1 = best_of_n(ITERATIONS, || {
        let state = user_state.clone();
        let mut doc = automerge::Automerge::new();
        let start = Instant::now();
        doc.transact(|tx| autosurgeon::reconcile(tx, state))
            .expect("reconcile");
        (start.elapsed(), None)
    });
    println!("  min  {} ms | mean {} ms", s1.min.as_millis(), s1.mean.as_millis());

    // -------- Scenario 2: custom automerge_json into an empty doc --------
    println!("\n--- Scenario 2: custom automerge_json (empty doc) ---");
    let json_value: Value = serde_json::from_str(&json_str)?;
    let s2 = best_of_n(ITERATIONS, || {
        let mut doc = automerge::Automerge::new();
        let start = Instant::now();
        doc.transact(|tx| populate_automerge_from_json(tx, &automerge::ROOT, &json_value))
            .expect("populate");
        (start.elapsed(), None)
    });
    println!("  min  {} ms | mean {} ms", s2.min.as_millis(), s2.mean.as_millis());

    // -------- Scenario 3: autosurgeon into a populated doc, identical state (no-op reconcile) --------
    println!("\n--- Scenario 3: autosurgeon reconcile (populated doc, no-op) ---");
    let s3 = best_of_n(ITERATIONS, || {
        let mut doc = build_populated_doc(&user_state);
        let heads_before = doc.get_heads();
        let state = user_state.clone();
        let start = Instant::now();
        doc.transact(|tx| autosurgeon::reconcile(tx, state))
            .expect("reconcile");
        let elapsed = start.elapsed();
        let change_bytes = doc.save_after(&heads_before).len();
        (elapsed, Some(change_bytes))
    });
    println!(
        "  min  {} ms | mean {} ms | change bytes: {}",
        s3.min.as_millis(),
        s3.mean.as_millis(),
        s3.change_bytes.map(|b| b.to_string()).unwrap_or_else(|| "?".into()),
    );

    // -------- Scenario 4: autosurgeon into a populated doc, small mutation --------
    println!("\n--- Scenario 4: autosurgeon reconcile (populated doc, small mutation) ---");
    let s4 = best_of_n(ITERATIONS, || {
        let mut doc = build_populated_doc(&user_state);
        let heads_before = doc.get_heads();
        let mut mutated = user_state.clone();
        small_mutation(&mut mutated);
        let start = Instant::now();
        doc.transact(|tx| autosurgeon::reconcile(tx, mutated))
            .expect("reconcile");
        let elapsed = start.elapsed();
        let change_bytes = doc.save_after(&heads_before).len();
        (elapsed, Some(change_bytes))
    });
    println!(
        "  min  {} ms | mean {} ms | change bytes: {}",
        s4.min.as_millis(),
        s4.mean.as_millis(),
        s4.change_bytes.map(|b| b.to_string()).unwrap_or_else(|| "?".into()),
    );

    // -------- Scenario 5: autosurgeon into a populated doc, large mutation --------
    println!("\n--- Scenario 5: autosurgeon reconcile (populated doc, large mutation) ---");
    let s5 = best_of_n(ITERATIONS, || {
        let mut doc = build_populated_doc(&user_state);
        let heads_before = doc.get_heads();
        let mut mutated = user_state.clone();
        large_mutation(&mut mutated);
        let start = Instant::now();
        doc.transact(|tx| autosurgeon::reconcile(tx, mutated))
            .expect("reconcile");
        let elapsed = start.elapsed();
        let change_bytes = doc.save_after(&heads_before).len();
        (elapsed, Some(change_bytes))
    });
    println!(
        "  min  {} ms | mean {} ms | change bytes: {}",
        s5.min.as_millis(),
        s5.mean.as_millis(),
        s5.change_bytes.map(|b| b.to_string()).unwrap_or_else(|| "?".into()),
    );

    // -------- Scenario 6: populated doc -> delete all root keys -> reconcile same state --------
    //
    // Motivation: the no-op reconcile in scenario 3 still produces ~240 kB of changes.
    // If we first wipe the root object and then reconcile the identical state, autosurgeon
    // has nothing to diff against at the root, so it should effectively rebuild from scratch
    // — letting us compare "rebuild after reset" vs "reconcile into an empty fresh doc".
    println!("\n--- Scenario 6: delete all root keys, then reconcile (populated doc) ---");
    let s6 = best_of_n(ITERATIONS, || {
        let mut doc = build_populated_doc(&user_state);
        // Delete every root-level key in its own transaction, so the reconcile
        // call below is what we measure.
        let root_keys: Vec<String> = doc.keys(&automerge::ROOT).collect();
        doc.transact(|tx| -> Result<(), automerge::AutomergeError> {
            for key in &root_keys {
                tx.delete(&automerge::ROOT, key.as_str())?;
            }
            Ok(())
        })
        .expect("delete root keys");
        let heads_before = doc.get_heads();
        let state = user_state.clone();
        let start = Instant::now();
        doc.transact(|tx| autosurgeon::reconcile(tx, state))
            .expect("reconcile");
        let elapsed = start.elapsed();
        let change_bytes = doc.save_after(&heads_before).len();
        (elapsed, Some(change_bytes))
    });
    println!(
        "  min  {} ms | mean {} ms | change bytes: {}",
        s6.min.as_millis(),
        s6.mean.as_millis(),
        s6.change_bytes.map(|b| b.to_string()).unwrap_or_else(|| "?".into()),
    );

    // =======================================================================
    // String-variant suite: identical scenarios but using `String` instead of
    // `autosurgeon::Text` for the `name` / `type_name` / `UserInfo` fields.
    // =======================================================================
    println!("\n========================================================");
    println!("  String-variant suite (name/type_name/UserInfo as String)");
    println!("========================================================");

    let user_state_str: str_variant::UserState = serde_json::from_str(&json_str)?;

    // Diagnostic: size of populated doc in the String variant.
    let populated_sample_str = build_populated_doc_str(&user_state_str);
    let populated_bytes_str = populated_sample_str.save().len();
    println!(
        "Populated doc (String variant) save() size: {} bytes ({:.2} KiB)\n",
        populated_bytes_str,
        populated_bytes_str as f64 / 1024.0,
    );
    drop(populated_sample_str);

    // Scenario S1: empty doc
    println!("--- Scenario S1: autosurgeon reconcile (empty doc, String) ---");
    let sr1 = best_of_n(ITERATIONS, || {
        let state = user_state_str.clone();
        let mut doc = automerge::Automerge::new();
        let start = Instant::now();
        doc.transact(|tx| autosurgeon::reconcile(tx, state))
            .expect("reconcile");
        (start.elapsed(), None)
    });
    println!("  min  {} ms | mean {} ms", sr1.min.as_millis(), sr1.mean.as_millis());

    // Scenario S3: populated, no-op
    println!("\n--- Scenario S3: autosurgeon reconcile (populated, no-op, String) ---");
    let sr3 = best_of_n(ITERATIONS, || {
        let mut doc = build_populated_doc_str(&user_state_str);
        let heads_before = doc.get_heads();
        let state = user_state_str.clone();
        let start = Instant::now();
        doc.transact(|tx| autosurgeon::reconcile(tx, state))
            .expect("reconcile");
        let elapsed = start.elapsed();
        let change_bytes = doc.save_after(&heads_before).len();
        (elapsed, Some(change_bytes))
    });
    println!(
        "  min  {} ms | mean {} ms | change bytes: {}",
        sr3.min.as_millis(),
        sr3.mean.as_millis(),
        sr3.change_bytes.map(|b| b.to_string()).unwrap_or_else(|| "?".into()),
    );

    // Scenario S4: populated, small mutation
    println!("\n--- Scenario S4: autosurgeon reconcile (populated, small mutation, String) ---");
    let sr4 = best_of_n(ITERATIONS, || {
        let mut doc = build_populated_doc_str(&user_state_str);
        let heads_before = doc.get_heads();
        let mut mutated = user_state_str.clone();
        small_mutation_str(&mut mutated);
        let start = Instant::now();
        doc.transact(|tx| autosurgeon::reconcile(tx, mutated))
            .expect("reconcile");
        let elapsed = start.elapsed();
        let change_bytes = doc.save_after(&heads_before).len();
        (elapsed, Some(change_bytes))
    });
    println!(
        "  min  {} ms | mean {} ms | change bytes: {}",
        sr4.min.as_millis(),
        sr4.mean.as_millis(),
        sr4.change_bytes.map(|b| b.to_string()).unwrap_or_else(|| "?".into()),
    );

    // Scenario S5: populated, large mutation
    println!("\n--- Scenario S5: autosurgeon reconcile (populated, large mutation, String) ---");
    let sr5 = best_of_n(ITERATIONS, || {
        let mut doc = build_populated_doc_str(&user_state_str);
        let heads_before = doc.get_heads();
        let mut mutated = user_state_str.clone();
        large_mutation_str(&mut mutated);
        let start = Instant::now();
        doc.transact(|tx| autosurgeon::reconcile(tx, mutated))
            .expect("reconcile");
        let elapsed = start.elapsed();
        let change_bytes = doc.save_after(&heads_before).len();
        (elapsed, Some(change_bytes))
    });
    println!(
        "  min  {} ms | mean {} ms | change bytes: {}",
        sr5.min.as_millis(),
        sr5.mean.as_millis(),
        sr5.change_bytes.map(|b| b.to_string()).unwrap_or_else(|| "?".into()),
    );

    // Scenario S6: populated + delete root + reconcile
    println!("\n--- Scenario S6: delete all root keys, then reconcile (populated, String) ---");
    let sr6 = best_of_n(ITERATIONS, || {
        let mut doc = build_populated_doc_str(&user_state_str);
        let root_keys: Vec<String> = doc.keys(&automerge::ROOT).collect();
        doc.transact(|tx| -> Result<(), automerge::AutomergeError> {
            for key in &root_keys {
                tx.delete(&automerge::ROOT, key.as_str())?;
            }
            Ok(())
        })
        .expect("delete root keys");
        let heads_before = doc.get_heads();
        let state = user_state_str.clone();
        let start = Instant::now();
        doc.transact(|tx| autosurgeon::reconcile(tx, state))
            .expect("reconcile");
        let elapsed = start.elapsed();
        let change_bytes = doc.save_after(&heads_before).len();
        (elapsed, Some(change_bytes))
    });
    println!(
        "  min  {} ms | mean {} ms | change bytes: {}",
        sr6.min.as_millis(),
        sr6.mean.as_millis(),
        sr6.change_bytes.map(|b| b.to_string()).unwrap_or_else(|| "?".into()),
    );

    // -------- Summary table --------
    println!("\n=== Summary (best-of-{}) ===", ITERATIONS);
    println!(
        "{:<60} {:>10} {:>10} {:>14}",
        "Scenario", "min (ms)", "mean (ms)", "change bytes",
    );
    let rows: &[(&str, &BenchResult)] = &[
        ("[Text] autosurgeon empty doc", &s1),
        ("[Text] custom automerge_json empty doc", &s2),
        ("[Text] autosurgeon populated (no-op)", &s3),
        ("[Text] autosurgeon populated (small mutation)", &s4),
        ("[Text] autosurgeon populated (large mutation)", &s5),
        ("[Text] autosurgeon populated (delete root + reconcile)", &s6),
        ("[Str]  autosurgeon empty doc", &sr1),
        ("[Str]  autosurgeon populated (no-op)", &sr3),
        ("[Str]  autosurgeon populated (small mutation)", &sr4),
        ("[Str]  autosurgeon populated (large mutation)", &sr5),
        ("[Str]  autosurgeon populated (delete root + reconcile)", &sr6),
    ];
    for (name, r) in rows {
        println!(
            "{:<60} {:>10} {:>10} {:>14}",
            name,
            r.min.as_millis(),
            r.mean.as_millis(),
            r.change_bytes
                .map(|b| b.to_string())
                .unwrap_or_else(|| "-".into()),
        );
    }

    println!("\nPopulated doc (Text) save() size: {} bytes", populated_bytes);
    println!("Populated doc (String) save() size: {} bytes", populated_bytes_str);

    Ok(())
}
