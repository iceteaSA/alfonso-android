//! A computer with one project. It behaves like the service `entorhinal`, which keeps the projects of a real one: it remembers the project when a request arrives, asks who
//! is there, and compares before it writes.

use std::collections::BTreeMap;

use phone_project::{Meaning, Origin, Outside, PackId, Wish};
use serde_json::{Value, json};

pub const PROJECT: &str = "pj-atlas";

pub const MAPS: &str = "@example/maps";
pub const SEA: &str = "@example/sea";
pub const SKY: &str = "@example/sky";

pub const MAPS_PACK: &str = "@example/maps-memory";
pub const ALL_PACK: &str = "@example/all-memory";
pub const BUILT_IN: &str = "@cortexkit/memory-swe";

/// How the project stands: its kind, and the name of the pack that was chosen.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stand {
    pub kind: Option<String>,
    pub pack: Option<String>,
}

impl Stand {
    pub fn is(&self, wish: &Wish) -> bool {
        match wish {
            Wish::Kind(kind) => self.kind.as_deref() == kind.as_deref(),
            Wish::Pack(pack) => self.pack.as_deref() == Some(&*pack.name),
            Wish::DefaultPack => self.pack.is_none(),
        }
    }
}

/// What a meaning says, without titles and marks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Gist {
    Stays(PackId),
    Uses(PackId, Origin, Outside),
    StopsSaving(u64),
    NotKnown,
}

pub fn gist(meaning: &Meaning) -> Gist {
    match meaning {
        Meaning::PackStays { pack, .. } => Gist::Stays(pack.id.clone()),
        Meaning::Uses {
            pack,
            from,
            outside,
        } => Gist::Uses(pack.id.clone(), *from, *outside),
        Meaning::StopsSaving { memories } => Gist::StopsSaving(*memories),
        Meaning::NotKnown => Gist::NotKnown,
    }
}

/// A change that waits for the person to say who is there.
#[derive(Clone, Debug)]
pub struct Check {
    pub key: String,
    pub wish: Wish,
    before: Stand,
}

/// A change that was written.
#[derive(Clone, Debug)]
pub struct Write {
    pub key: String,
    pub wish: Wish,
    /// How the project stood right before it.
    pub before: Stand,
}

pub type Reply = Result<Value, &'static str>;

pub struct Computer {
    /// It compares the kind before it writes, too. An older one doesn't.
    pub compares_kinds: bool,
    pub now: Stand,
    /// The installed packs with the last part of their version.
    pub installed: BTreeMap<&'static str, u32>,
    /// Whether the memories can be counted.
    pub counts: bool,
    pub check: Option<Check>,
    pub writes: Vec<Write>,
    /// Each state that the project has ever had.
    pub history: Vec<Stand>,
    /// What it has said about a change, with the pack of that moment.
    pub said: Vec<(Wish, Option<String>, Gist)>,
    kept: BTreeMap<String, Value>,
}

impl Computer {
    pub fn new(compares_kinds: bool) -> Self {
        Self {
            compares_kinds,
            now: Stand::default(),
            installed: [(MAPS_PACK, 0), (ALL_PACK, 0), (BUILT_IN, 0)].into(),
            counts: true,
            check: None,
            writes: Vec::new(),
            history: vec![Stand::default()],
            said: Vec::new(),
            kept: BTreeMap::new(),
        }
    }

    pub fn pack(&self, name: &str) -> PackId {
        let last = self.installed.get(name).copied().unwrap_or_default();
        PackId {
            name: name.into(),
            version: format!("1.{last}.0").into(),
        }
    }

    /// Somebody changes the project on another device, or this phone does.
    pub fn becomes(&mut self, stand: Stand) {
        self.now = stand;
        self.history.push(self.now.clone());
    }

    pub fn default(&self, kind: Option<&str>) -> Option<(PackId, Origin)> {
        match kind {
            None => Some((self.pack(BUILT_IN), Origin::BuiltIn)),
            Some(MAPS) => Some((self.pack(MAPS_PACK), Origin::KindDefault)),
            Some(_) => None,
        }
    }

    pub fn outside(pack: Option<&str>) -> u64 {
        match pack {
            Some(MAPS_PACK) => 3,
            Some(BUILT_IN) => 1,
            Some(_) => 0,
            None => 9,
        }
    }

    pub fn reads(&mut self, operation: &str, params: &str) -> Reply {
        let params: Value = serde_json::from_str(params).expect("JSON");
        if !matches!(
            operation,
            "enumerate" | "project.kinds" | "catalog.installed"
        ) {
            assert_eq!(params["project_id"], PROJECT);
        }
        Ok(match operation {
            "enumerate" => json!({"projects": [
                {"projectId": "pj-notes", "name": "Notes", "roots": ["/work/notes"]},
                {"projectId": PROJECT, "name": "Atlas", "roots": ["/work/atlas"]},
            ]}),
            "project.kinds" => json!({"kinds": [
                {"domain": SKY, "sources": ["installed"]},
                {"domain": MAPS, "title": "Maps", "default_pack": {"name": MAPS_PACK}, "sources": ["defaults"]},
                {"domain": SEA, "title": "The sea", "sources": ["installed"]},
            ]}),
            "catalog.installed" => {
                let row = |(name, _): (&&str, &u32)| {
                    let serves = match *name {
                        MAPS_PACK => vec![MAPS],
                        ALL_PACK => vec![MAPS, SEA, SKY],
                        _ => vec![SKY],
                    };
                    installed(name, &self.pack(name).version, &json!(serves))
                };
                json!({"packages": self.installed.iter().map(row).collect::<Vec<_>>()})
            }
            "project.get_domain" => json!({"project_id": PROJECT, "domain": self.now.kind}),
            "project.get_pack" => self.stands(),
            "project.pack_change_preview" => return self.previews(&params),
            _ => panic!("{operation} isn't a question"),
        })
    }

    fn stands(&self) -> Value {
        match &self.now.pack {
            None => json!({"project_id": PROJECT, "state": "unset"}),
            Some(name) => json!({
                "project_id": PROJECT, "state": "set", "pack": json_of(&self.pack(name)), "local": true,
                "status": {"blocked": false, "state": "available"},
            }),
        }
    }

    fn previews(&mut self, params: &Value) -> Reply {
        let current = self.now.pack.as_ref().map(|name| json_of(&self.pack(name)));
        let mut reply =
            json!({"project_id": PROJECT, "current_pack": current, "target_pack": null});
        let wish = if let Some(name) = params.get("name") {
            let pack = self.pack(name.as_str().expect("a name"));
            if params["version"] != *pack.version {
                return Err("pin_conflict");
            }
            reply["target_pack"] = json_of(&pack);
            Wish::Pack(pack)
        } else if let Some(kind) = params.get("domain") {
            Wish::Kind(kind.as_str().map(Into::into))
        } else {
            Wish::DefaultPack
        };
        let default = match &wish {
            Wish::Pack(_) => None,
            Wish::Kind(kind) => Some(self.default(kind.as_deref())),
            Wish::DefaultPack => Some(self.default(self.now.kind.as_deref())),
        };
        let next = match (&wish, &default) {
            (Wish::Pack(pack), _) => Some((pack.clone(), Origin::Chosen)),
            (_, Some(Some(default))) => Some(default.clone()),
            _ => None,
        };
        let count = Self::outside(next.as_ref().map(|(pack, _)| &*pack.name));
        let gist = if self.counts {
            reply["affected"] = count.into();
            match &default {
                Some(Some((pack, from))) => {
                    let by = match from {
                        Origin::BuiltIn => "bundled_default",
                        _ => "domain_default",
                    };
                    reply["default"] = json!({"state": "chosen", "selected_by": by, "name": *pack.name, "version": *pack.version});
                }
                Some(None) => reply["default"] = json!({"state": "unresolved"}),
                None => {}
            }
            let outside = match count {
                0 => Outside::None,
                count => Outside::Memories(count),
            };
            next.map_or(Gist::StopsSaving(count), |(pack, from)| {
                Gist::Uses(pack, from, outside)
            })
        } else {
            reply["count_unavailable"] = json!({"reason": "timeout"});
            match next {
                Some((pack, Origin::Chosen)) => Gist::Uses(pack, Origin::Chosen, Outside::CantRead),
                _ => Gist::NotKnown,
            }
        };
        self.said.push((wish, self.now.pack.clone(), gist));
        Ok(reply)
    }

    /// A change arrives. `None` if the computer asks who is there first.
    pub fn arrives(&mut self, operation: &str, params: &str) -> Option<Reply> {
        let params: Value = serde_json::from_str(params).expect("JSON");
        assert_eq!(params["project_id"], PROJECT);
        let text = |name: &str| params[name].as_str().map(str::to_owned);
        let key = text("request_key").expect("a key");
        let (wish, members) = match operation {
            "project.set_domain" => (Wish::Kind(text("domain").map(Into::into)), 3),
            "project.set_pack" => {
                let (name, version) = (text("name").expect("a name"), text("version"));
                let version = version.expect("a version").into();
                let name = name.into();
                (Wish::Pack(PackId { name, version }), 4)
            }
            "project.clear_pack" => (Wish::DefaultPack, 2),
            _ => panic!("{operation} isn't a change"),
        };
        let has = params.as_object().expect("an object");
        assert!(
            has.len() == members && (members != 3 || has.contains_key("domain")),
            "it refuses every member that it doesn't know: {params}"
        );
        if let Some(reply) = self.kept.get(&key) {
            return Some(Ok(reply.clone()));
        }
        if let Wish::Pack(pack) = &wish
            && self.pack(&pack.name) != *pack
        {
            return Some(Err("pin_conflict"));
        }
        // A kind is written again, and a pack isn't.
        if !matches!(wish, Wish::Kind(_)) && self.now.is(&wish) {
            let mut reply = self.stands();
            reply["noop"] = true.into();
            return Some(Ok(reply));
        }
        if self.check.is_some() {
            return Some(Err("operator_confirmation_busy"));
        }
        self.check = Some(Check {
            key,
            wish,
            before: self.now.clone(),
        });
        None
    }

    /// The person has answered who is there.
    pub fn verified(&mut self, is_them: bool) -> Reply {
        let check = self.check.take().expect("it asks");
        if !is_them {
            return Err("operator_declined");
        }
        let is_pack = !matches!(check.wish, Wish::Kind(_));
        if (is_pack || self.compares_kinds) && self.now != check.before {
            return Err("operator_approval_stale");
        }
        if let Wish::Pack(pack) = &check.wish
            && self.pack(&pack.name) != *pack
        {
            return Err("operator_approval_stale");
        }
        let before = self.now.clone();
        let mut next = before.clone();
        match &check.wish {
            Wish::Kind(kind) => next.kind = kind.as_deref().map(Into::into),
            Wish::Pack(pack) => next.pack = Some(pack.name.to_string()),
            Wish::DefaultPack => next.pack = None,
        }
        self.becomes(next);
        let mut reply = if is_pack {
            self.stands()
        } else {
            json!({"project_id": PROJECT, "domain": self.now.kind})
        };
        reply["noop"] = false.into();
        self.kept.insert(check.key.clone(), reply.clone());
        self.writes.push(Write {
            key: check.key,
            wish: check.wish,
            before,
        });
        Ok(reply)
    }
}

pub fn json_of(pack: &PackId) -> Value {
    json!({
        "name": *pack.name, "version": *pack.version, "archive_sha256": "b".repeat(64),
        "manifest_sha256": "a".repeat(64), "publisher_fingerprint": "c".repeat(64),
    })
}

/// One row of `catalog.installed`.
pub fn installed(name: &str, version: &str, serves: &Value) -> Value {
    let scope = name.split_once('/').expect("a scope").0;
    json!({
        "kind": "memory-profile", "name": name, "version": version, "pinned": true, "here": "active",
        "memory_profile": {"role": "project", "serves": serves, "default_for": [], "summary": "For tests"},
        "publisher": {"scope": scope}, "used_by": {"agents": [], "computer": [], "projects": []},
    })
}
