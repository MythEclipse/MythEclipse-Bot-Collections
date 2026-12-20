#![allow(dead_code)]

use std::collections::HashMap;
use std::future::Future;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use app::discord::interaction::InteractionResponder;
use app::domain::errors::BoosterRoleError;
use app::domain::role_guards::ExistingRole;
use app::services::booster_role_service::{CreatedRole, NewRole, RoleEdit, RoleRepository};
use app::services::booster_role_store::{BoosterRoleRecord, BoosterRoleStore, BoosterRoleUpdate};

#[derive(Clone, Default)]
pub struct MemoryStore {
    records: Arc<Mutex<HashMap<String, BoosterRoleRecord>>>,
}

impl MemoryStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn seed(records: Vec<BoosterRoleRecord>) -> Self {
        let store = Self::new();
        for record in records {
            store.insert(record);
        }
        store
    }

    pub fn insert(&self, record: BoosterRoleRecord) {
        self.records
            .lock()
            .unwrap()
            .insert(format!("{}:{}", record.guild_id, record.user_id), record);
    }

    pub fn get(&self, guild_id: &str, user_id: &str) -> Option<BoosterRoleRecord> {
        self.records
            .lock()
            .unwrap()
            .get(&format!("{guild_id}:{user_id}"))
            .cloned()
    }

    pub fn all(&self) -> Vec<BoosterRoleRecord> {
        self.records.lock().unwrap().values().cloned().collect()
    }

    pub fn len(&self) -> usize {
        self.records.lock().unwrap().len()
    }
}

impl BoosterRoleStore for MemoryStore {
    fn find_by_user(
        &self,
        guild_id: &str,
        user_id: &str,
    ) -> impl Future<Output = Result<Option<BoosterRoleRecord>, BoosterRoleError>> + Send {
        let found = self.get(guild_id, user_id);
        async move { Ok(found) }
    }

    fn find_by_guild(
        &self,
        guild_id: &str,
    ) -> impl Future<Output = Result<Vec<BoosterRoleRecord>, BoosterRoleError>> + Send {
        let found: Vec<BoosterRoleRecord> = self
            .all()
            .into_iter()
            .filter(|record| record.guild_id == guild_id)
            .collect();
        async move { Ok(found) }
    }

    fn create(&self, record: BoosterRoleRecord) -> impl Future<Output = Result<(), BoosterRoleError>> + Send {
        self.insert(record);
        async move { Ok(()) }
    }

    fn update(
        &self,
        guild_id: &str,
        user_id: &str,
        changes: BoosterRoleUpdate,
    ) -> impl Future<Output = Result<(), BoosterRoleError>> + Send {
        let key = format!("{guild_id}:{user_id}");
        let mut records = self.records.lock().unwrap();
        if let Some(record) = records.get_mut(&key) {
            match changes {
                BoosterRoleUpdate::Name { name, updated_at } => {
                    record.name = name;
                    record.updated_at = updated_at;
                }
                BoosterRoleUpdate::Colors {
                    color,
                    color2,
                    updated_at,
                } => {
                    record.color = Some(color);
                    record.color2 = color2;
                    record.updated_at = updated_at;
                }
                BoosterRoleUpdate::Icon { icon, updated_at } => {
                    record.icon = Some(icon);
                    record.updated_at = updated_at;
                }
            }
        }
        async move { Ok(()) }
    }

    fn delete(&self, guild_id: &str, user_id: &str) -> impl Future<Output = Result<(), BoosterRoleError>> + Send {
        self.records.lock().unwrap().remove(&format!("{guild_id}:{user_id}"));
        async move { Ok(()) }
    }

    fn delete_by_role_id(
        &self,
        guild_id: &str,
        role_id: &str,
    ) -> impl Future<Output = Result<(), BoosterRoleError>> + Send {
        self.records
            .lock()
            .unwrap()
            .retain(|_, record| !(record.guild_id == guild_id && record.role_id == role_id));
        async move { Ok(()) }
    }
}

#[derive(Default)]
pub struct RepoState {
    pub existing_roles: Vec<ExistingRole>,
    pub created: Vec<NewRole>,
    pub updated: Vec<(String, RoleEdit)>,
    pub assigned: Vec<(String, String)>,
    pub removed: Vec<(String, String)>,
    pub deleted: Vec<String>,
    pub next_id: usize,
    pub fail_create: bool,
    pub fail_assign: bool,
    pub fail_update: bool,
    pub fail_delete: bool,
    pub fail_list: bool,
    pub fail_remove: bool,
}

#[derive(Clone, Default)]
pub struct FakeRoleRepository {
    pub state: Arc<Mutex<RepoState>>,
}

impl FakeRoleRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_roles(roles: Vec<ExistingRole>) -> Self {
        let repo = Self::new();
        repo.state.lock().unwrap().existing_roles = roles;
        repo
    }

    pub fn created(&self) -> Vec<NewRole> {
        self.state.lock().unwrap().created.clone()
    }

    pub fn updated(&self) -> Vec<(String, RoleEdit)> {
        self.state.lock().unwrap().updated.clone()
    }

    pub fn assigned(&self) -> Vec<(String, String)> {
        self.state.lock().unwrap().assigned.clone()
    }

    pub fn removed(&self) -> Vec<(String, String)> {
        self.state.lock().unwrap().removed.clone()
    }

    pub fn deleted(&self) -> Vec<String> {
        self.state.lock().unwrap().deleted.clone()
    }
}

impl RoleRepository for FakeRoleRepository {
    fn list_roles(&self) -> impl Future<Output = Result<Vec<ExistingRole>, BoosterRoleError>> + Send {
        let state = self.state.clone();
        async move {
            let state = state.lock().unwrap();
            if state.fail_list {
                return Err(BoosterRoleError::internal("Failed query: list roles"));
            }
            Ok(state.existing_roles.clone())
        }
    }

    fn create_role(&self, input: NewRole) -> impl Future<Output = Result<CreatedRole, BoosterRoleError>> + Send {
        let state = self.state.clone();
        async move {
            let mut state = state.lock().unwrap();
            if state.fail_create {
                return Err(BoosterRoleError::internal("Missing Permissions"));
            }
            state.next_id += 1;
            let id = format!("role-{}", state.next_id);
            state.created.push(input);
            Ok(CreatedRole { id })
        }
    }

    fn update_role(&self, role_id: &str, edit: RoleEdit) -> impl Future<Output = Result<(), BoosterRoleError>> + Send {
        let state = self.state.clone();
        let role_id = role_id.to_owned();
        async move {
            let mut state = state.lock().unwrap();
            if state.fail_update {
                return Err(BoosterRoleError::internal("Missing Permissions"));
            }
            state.updated.push((role_id, edit));
            Ok(())
        }
    }

    fn assign_role(&self, user_id: &str, role_id: &str) -> impl Future<Output = Result<(), BoosterRoleError>> + Send {
        let state = self.state.clone();
        let user_id = user_id.to_owned();
        let role_id = role_id.to_owned();
        async move {
            let mut state = state.lock().unwrap();
            if state.fail_assign {
                return Err(BoosterRoleError::internal("Missing Permissions"));
            }
            state.assigned.push((user_id, role_id));
            Ok(())
        }
    }

    fn remove_role(&self, user_id: &str, role_id: &str) -> impl Future<Output = Result<(), BoosterRoleError>> + Send {
        let state = self.state.clone();
        let user_id = user_id.to_owned();
        let role_id = role_id.to_owned();
        async move {
            let mut state = state.lock().unwrap();
            if state.fail_remove {
                return Err(BoosterRoleError::internal("Missing Permissions"));
            }
            state.removed.push((user_id, role_id));
            Ok(())
        }
    }

    fn delete_role(&self, role_id: &str) -> impl Future<Output = Result<(), BoosterRoleError>> + Send {
        let state = self.state.clone();
        let role_id = role_id.to_owned();
        async move {
            let mut state = state.lock().unwrap();
            if state.fail_delete {
                return Err(BoosterRoleError::internal("Missing Permissions"));
            }
            state.deleted.push(role_id);
            Ok(())
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReplyCall {
    Defer,
    Reply { content: String, ephemeral: bool },
    EditReply(String),
    FollowUp { content: String, ephemeral: bool },
}

#[derive(Clone, Default)]
pub struct FakeResponder {
    calls: Arc<Mutex<Vec<ReplyCall>>>,
    fail: Arc<AtomicBool>,
}

impl FakeResponder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn failing() -> Self {
        let responder = Self::new();
        responder.fail.store(true, Ordering::SeqCst);
        responder
    }

    pub fn calls(&self) -> Vec<ReplyCall> {
        self.calls.lock().unwrap().clone()
    }

    fn record(&self, call: ReplyCall) -> Result<(), BoosterRoleError> {
        if self.fail.load(Ordering::SeqCst) {
            return Err(BoosterRoleError::internal("delivery failed"));
        }
        self.calls.lock().unwrap().push(call);
        Ok(())
    }
}

impl InteractionResponder for FakeResponder {
    fn defer(&self) -> impl Future<Output = Result<(), BoosterRoleError>> + Send {
        let result = self.record(ReplyCall::Defer);
        async move { result }
    }

    fn reply(&self, content: &str, ephemeral: bool) -> impl Future<Output = Result<(), BoosterRoleError>> + Send {
        let result = self.record(ReplyCall::Reply {
            content: content.to_owned(),
            ephemeral,
        });
        async move { result }
    }

    fn edit_reply(&self, content: &str) -> impl Future<Output = Result<(), BoosterRoleError>> + Send {
        let result = self.record(ReplyCall::EditReply(content.to_owned()));
        async move { result }
    }

    fn follow_up(&self, content: &str, ephemeral: bool) -> impl Future<Output = Result<(), BoosterRoleError>> + Send {
        let result = self.record(ReplyCall::FollowUp {
            content: content.to_owned(),
            ephemeral,
        });
        async move { result }
    }
}
