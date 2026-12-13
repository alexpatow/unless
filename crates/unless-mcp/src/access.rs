//! The operator declares membership at startup. A request receives only the
//! workspace handles reachable by its authenticated subject.
use crate::Setup;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    sync::{Arc, Mutex},
};
use unless_sqlite::{Actor, Database, Store};

pub const PERSONAL: &str = "personal";

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Editor,
    Reader,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Personal,
    Team,
    Institution,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Shared {
    id: String,
    name: String,
    kind: Kind,
    editors: Vec<String>,
    #[serde(default)]
    readers: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    members: Vec<Actor>,
    #[serde(default)]
    workspaces: Vec<Shared>,
}

pub struct Space {
    /// Public identifier for tool calls. Personal IDs are relative to the caller.
    pub id: String,
    pub name: String,
    pub kind: Kind,
    /// Stable, globally distinct within this server, including private spaces.
    pub scope: String,
    store: Mutex<Store>,
}

impl Space {
    pub fn store(&self) -> unless_sqlite::Result<std::sync::MutexGuard<'_, Store>> {
        self.store
            .lock()
            .map_err(|_| unless_sqlite::Error::InvalidLog("workspace unavailable".into()))
    }

    fn open(
        db: &Database,
        id: String,
        name: String,
        kind: Kind,
        scope: String,
    ) -> Setup<Arc<Self>> {
        let store = Mutex::new(db.workspace(&scope)?);
        Ok(Arc::new(Self {
            id,
            name,
            kind,
            scope,
            store,
        }))
    }
}

#[derive(Clone)]
pub struct Membership {
    pub space: Arc<Space>,
    pub role: Role,
}

pub struct Member {
    pub actor: Actor,
    pub spaces: BTreeMap<String, Membership>,
}

impl Member {
    pub fn private(db: &Database, actor: Actor) -> Setup<Self> {
        let space = Space::open(
            db,
            PERSONAL.into(),
            "Personal".into(),
            Kind::Personal,
            format!("personal:{}", actor.id),
        )?;
        let private = Membership {
            space,
            role: Role::Editor,
        };
        Ok(Self {
            actor,
            spaces: BTreeMap::from([(PERSONAL.into(), private)]),
        })
    }
}

pub struct Directory {
    pub provider: String,
    members: BTreeMap<String, Arc<Member>>,
}

impl Directory {
    pub fn load(db: &Path) -> Setup<Self> {
        let path = std::env::var_os("UNLESS_ACCESS")
            .ok_or("Set UNLESS_ACCESS to the membership JSON file")?;
        Self::parse(db, &std::fs::read_to_string(path)?)
    }

    pub fn parse(db: &Path, config: &str) -> Setup<Self> {
        let manifest: Manifest = serde_json::from_str(config)?;
        let provider = manifest.validate()?.to_owned();
        let db = Database::open(db)?;
        let mut members = BTreeMap::new();
        for actor in manifest.members {
            members.insert(actor.id.clone(), Member::private(&db, actor)?);
        }
        for item in manifest.workspaces {
            let scope = format!("shared:{}", item.id);
            let space = Space::open(&db, item.id, item.name, item.kind, scope)?;
            for (ids, role) in [(item.editors, Role::Editor), (item.readers, Role::Reader)] {
                for id in ids {
                    let member = members.get_mut(&id).expect("membership was validated");
                    member.spaces.insert(
                        space.id.clone(),
                        Membership {
                            space: space.clone(),
                            role,
                        },
                    );
                }
            }
        }
        Ok(Self {
            provider,
            members: members
                .into_iter()
                .map(|(key, member)| (key, Arc::new(member)))
                .collect(),
        })
    }

    pub fn get(&self, subject: &str) -> Option<Arc<Member>> {
        self.members.get(subject).cloned()
    }
}

impl Manifest {
    fn validate(&self) -> Setup<&str> {
        let mut subjects = BTreeSet::new();
        let mut provider = None;
        for member in &self.members {
            let (service, id) = member
                .id
                .split_once(':')
                .ok_or("Expected github:<id> or google:<id>")?;
            if !matches!(service, "github" | "google")
                || id.is_empty()
                || !id.bytes().all(|c| c.is_ascii_digit())
            {
                return Err(
                    "Member IDs must use github:<numeric id> or google:<numeric id>".into(),
                );
            }
            if provider.replace(service).is_some_and(|p| p != service) {
                return Err("Use one sign-in provider per server".into());
            }
            if member.name.trim().is_empty() || !subjects.insert(&member.id) {
                return Err("Each member needs a name and a unique provider ID".into());
            }
        }
        let mut workspaces = BTreeSet::new();
        for item in &self.workspaces {
            if item.id == PERSONAL
                || item.kind == Kind::Personal
                || item.name.trim().is_empty()
                || !(1..=64).contains(&item.id.len())
                || !item
                    .id
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
                || !workspaces.insert(&item.id)
            {
                return Err("Shared workspaces need a name and unique lowercase ID (a-z, 0-9, hyphen). Personal is reserved.".into());
            }
            if item.editors.is_empty() {
                return Err("Each shared workspace needs at least one editor".into());
            }
            let mut assigned = BTreeSet::new();
            for id in item.editors.iter().chain(&item.readers) {
                if !subjects.contains(id) || !assigned.insert(id) {
                    return Err(format!("Unknown or duplicate member in {}", item.id).into());
                }
            }
        }
        provider.ok_or_else(|| "At least one member is required".into())
    }
}
