//! All types that cross, as the writers of both sides need them.

use std::collections::{BTreeMap, BTreeSet};

use syn::{Fields, GenericArgument, PathArguments, Type};

use crate::Trouble;
use crate::choices::{self, CrossAs, Leaf};
use crate::crates::Crates;
use crate::source::{Body, Found, ModuleName, Sources, docs, is_public};

/// The place of a type in [`Model::types`].
pub type Id = usize;

/// What a member can be.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Ty {
    Bool,
    /// Any whole number, under its name in Rust. In Kotlin they're all `Long`.
    Whole(&'static str),
    Fraction,
    /// `f32`, for places on the screen.
    SmallFraction,
    Text(Text),
    Bytes(Bytes),
    /// `[u8; 3]`: red, green and blue.
    Color,
    Named(Id),
    Maybe(Box<Ty>),
    List(Box<Ty>, List),
    Pair(Box<Ty>, Box<Ty>),
    /// `BTreeMap<K, V>`. In the bytes it's a list of pairs.
    Map(Box<Ty>, Box<Ty>),
    /// `Result<(), E>`: whether something can be done, or why not.
    Allowed(Box<Ty>),
    /// `ListChange<R>`: a list of rows, or the steps to its next state.
    Rows(Id),
    /// `Box<T>` and `Arc<T>`. Nobody but Rust sees them.
    Held(Box<Ty>),
    /// Rust has another type, and this one crosses.
    CrossesAs(&'static CrossAs, Box<Ty>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Text {
    /// `String`, `Arc<str>`, `Box<str>`.
    Plain,
    /// `&'static str`. It can go down, and never comes up.
    Fixed,
    Path,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Bytes {
    Any,
    /// `Arc<[u8]>`.
    Shared,
    /// Wiped when it's dropped.
    Wiped,
    Exactly(usize),
    Ip,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum List {
    /// A `Vec` or a shared slice.
    InOrder,
    Set,
    Exactly(usize),
    /// `&'static [T]`.
    Fixed,
}

#[derive(Clone, Debug)]
pub struct Member {
    /// As in Rust. A member without a name has its number.
    pub rust: String,
    /// Between small letters stands `_`, as in Rust.
    pub name: String,
    pub docs: String,
    pub ty: Ty,
    /// Rust holds it in an `Arc`, alone or in an `Option`.
    pub is_shared: bool,
    /// See [`Model::finds_the_pieces`].
    pub is_piece: bool,
    /// It or something in it is compared with the page before.
    pub is_followed: bool,
}

/// A member or a variant that doesn't cross.
#[derive(Clone, Debug)]
pub struct LeftOut {
    /// Its full name.
    pub path: String,
    /// What Rust puts there when the value comes up, as code.
    pub up: Option<String>,
    /// The same for a value that a test makes.
    pub test: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Variant {
    pub name: String,
    pub docs: String,
    /// Where the comment was written, which decides what the names in it mean.
    pub docs_in: ModuleName,
    pub members: Vec<Member>,
    /// `Name(..)` and not `Name { .. }`.
    pub is_tuple: bool,
}

#[derive(Clone, Debug)]
pub enum Shape {
    Struct(Vec<Member>),
    /// One value in a type of its own, `Name(pub T)`.
    Wrapper(Ty),
    /// One text in a type that shows it only through functions.
    Leaf(&'static Leaf),
    /// Variants that hold nothing.
    Words(Vec<Variant>),
    Variants(Vec<Variant>),
}

#[derive(Clone, Debug)]
pub struct TypeDef {
    pub name: String,
    /// Two crates can have a type with the same name, and then `phone-core` shows one of them under another. Kotlin takes the
    /// name from there.
    pub kotlin: String,
    /// The Kotlin package below the one of the bridge.
    pub package: Option<&'static str>,
    /// Another crate has a type for the same thing, and Kotlin has only that one.
    pub is_twin: bool,
    pub module: ModuleName,
    /// Below the folder `rust/`.
    pub file: String,
    /// How Rust code outside of its crate calls it.
    pub path: String,
    pub docs: String,
    pub is_quiet: bool,
    pub shape: Shape,
    /// `Name(..)` and not `Name { .. }`, for a struct. A tuple has no name, and its path is the type as Rust writes it.
    pub is_tuple: bool,
    /// For a row: how Kotlin finds its key, and the key's type.
    pub key: Option<(String, Ty)>,
    /// The members and variants that don't cross, because nobody on the other side needs them.
    pub left_out: Vec<LeftOut>,
}

impl TypeDef {
    /// Whether Kotlin doesn't have all of its variants.
    pub fn has_fewer_variants(&self) -> bool {
        matches!(self.shape, Shape::Words(_) | Shape::Variants(_))
            && self.leaves_out_of(&self.path).next().is_some()
    }

    /// What is left out of this type itself, or of the variant with this full name.
    pub fn leaves_out_of<'a>(
        &'a self,
        path: &'a str,
    ) -> impl Iterator<Item = (&'a str, &'a LeftOut)> {
        self.left_out.iter().filter_map(move |its| {
            let (of, member) = its.path.rsplit_once("::")?;
            (of == path).then_some((member, its))
        })
    }
}

/// An open type such as `T`, and what it is here.
#[derive(Clone)]
struct Open {
    name: String,
    ty: Ty,
    /// How `ty` is written in Rust.
    code: String,
}

pub struct Model {
    pub types: Vec<TypeDef>,
    pub down: Vec<Id>,
    pub up: Vec<Id>,
    ids: BTreeMap<(ModuleName, String), Id>,
    sources: Sources,
    only_of_features: BTreeSet<String>,
    /// The full name of the member whose type is just being read.
    at: String,
    /// What the open types of the type that is just being read stand for.
    open: Vec<Open>,
    /// What can't cross. All of it is named at once.
    troubles: Vec<Trouble>,
    /// What whoever has run the tool should know, and is no mistake.
    pub notes: Vec<String>,
    /// The types through which a page of a feature is compared with the one before it.
    pub followed: BTreeSet<Id>,
}

impl Model {
    /// Follows every type from the roots.
    pub fn new(sources: Sources, crates: &Crates) -> Result<Self, Trouble> {
        let mut model = Self {
            types: Vec::new(),
            down: Vec::new(),
            up: Vec::new(),
            ids: BTreeMap::new(),
            sources,
            only_of_features: crates.only_of_features.clone(),
            at: String::new(),
            open: Vec::new(),
            troubles: Vec::new(),
            notes: Vec::new(),
            followed: BTreeSet::new(),
        };
        model.down = (choices::DOWN.iter())
            .map(|root| model.root(root))
            .collect::<Result<_, _>>()?;
        model.up = (choices::UP.iter())
            .map(|root| model.root(root))
            .collect::<Result<_, _>>()?;
        if !model.troubles.is_empty() {
            return Err(format!(
                "this can't cross:\n  {}",
                model.troubles.join("\n  ")
            ));
        }
        choices::check_that_all_are_used(&model)?;
        model.finds_the_pieces();
        model.names_the_functions();
        Ok(model)
    }

    /// The type with this full name.
    pub fn with_path(&self, path: &str) -> Option<Id> {
        self.types.iter().position(|ty| ty.path == path)
    }

    /// Finds what of a feature's page needn't cross again when it's the same as before: each member that Rust shares in an `Arc` and that
    /// has a list somewhere inside. The core gives the whole page each time, and an `Arc` that is the same one hasn't changed.
    ///
    /// Two pages are compared member by member, from the page down through its structs. What stands in a list isn't looked at, because
    /// nobody knows which item was which.
    fn finds_the_pieces(&mut self) {
        let Some(page) = self.with_path(choices::PAGE_OF_FEATURE) else {
            return;
        };
        let (mut beside, mut to_do) = (BTreeSet::new(), vec![page]);
        while let Some(id) = to_do.pop() {
            if beside.insert(id) {
                to_do.extend(self.members_of(id).filter_map(|its| self.beside(&its.ty)));
            }
        }
        for id in &beside {
            let pieces: Vec<bool> = (self.members_of(*id))
                .map(|its| its.is_shared && self.has_a_list(&its.ty))
                .collect();
            for (member, is_piece) in self.members_of_mut(*id).into_iter().zip(pieces) {
                member.is_piece = is_piece;
            }
        }
        let mut followed: BTreeSet<Id> = BTreeSet::new();
        loop {
            let leads = |id: &Id| {
                self.members_of(*id).any(|its| {
                    its.is_piece
                        || self
                            .beside(&its.ty)
                            .is_some_and(|its| followed.contains(&its))
                })
            };
            let now: BTreeSet<Id> = beside.iter().copied().filter(leads).collect();
            if now == followed {
                break;
            }
            followed = now;
        }
        if followed.contains(&page) {
            let around = choices::AROUND_THE_PAGE.iter();
            followed.extend(around.filter_map(|path| self.with_path(path)));
        }
        // Only in a type that is itself compared. The same member's type can also stand in one that isn't.
        for id in &followed {
            let each: Vec<bool> = (self.members_of(*id))
                .map(|its| {
                    its.is_piece
                        || self
                            .beside(&its.ty)
                            .is_some_and(|its| followed.contains(&its))
                })
                .collect();
            for (member, is_followed) in self.members_of_mut(*id).into_iter().zip(each) {
                member.is_followed = is_followed;
            }
        }
        self.followed = followed;
    }

    /// All members of a struct or of all variants.
    fn members_of(&self, id: Id) -> impl Iterator<Item = &Member> {
        let (members, variants): (&[Member], &[Variant]) = match &self.types[id].shape {
            Shape::Struct(members) => (members, &[]),
            Shape::Variants(variants) => (&[], variants),
            _ => (&[], &[]),
        };
        members
            .iter()
            .chain(variants.iter().flat_map(|variant| &variant.members))
    }

    fn members_of_mut(&mut self, id: Id) -> Vec<&mut Member> {
        match &mut self.types[id].shape {
            Shape::Struct(members) => members.iter_mut().collect(),
            Shape::Variants(variants) => (variants.iter_mut())
                .flat_map(|variant| &mut variant.members)
                .collect(),
            _ => Vec::new(),
        }
    }

    /// The struct or the variants that this is or can be.
    pub fn beside(&self, ty: &Ty) -> Option<Id> {
        match ty {
            Ty::Held(inner) | Ty::Maybe(inner) => self.beside(inner),
            Ty::Named(id) => {
                let has_members =
                    matches!(self.types[*id].shape, Shape::Struct(_) | Shape::Variants(_));
                has_members.then_some(*id)
            }
            _ => None,
        }
    }

    fn has_a_list(&self, ty: &Ty) -> bool {
        fn is_list(ty: &Ty) -> bool {
            match ty {
                Ty::List(..) | Ty::Rows(_) | Ty::Map(..) => true,
                Ty::Held(inner) | Ty::Maybe(inner) | Ty::CrossesAs(_, inner) => is_list(inner),
                _ => false,
            }
        }
        let mut inside = Vec::new();
        ty.names(&mut inside);
        let inside = self.reached_from(&inside);
        is_list(ty)
            || inside
                .iter()
                .any(|id| self.types[*id].holds().into_iter().any(is_list))
    }

    /// A function doesn't cross. Whoever writes a screen has to know that there is one.
    fn names_the_functions(&mut self) {
        for id in 0..self.types.len() {
            let ty = &self.types[id];
            if matches!(ty.shape, Shape::Leaf(_)) || !self.only_of_features.contains(&ty.module[0])
            {
                continue;
            }
            let way = [ty.module.clone(), vec![ty.name.clone()]].concat();
            let functions = self.sources.find(&way[..1], &way[1..]);
            let functions = functions.map(|found| self.sources.ways_of(found).functions);
            for function in functions.unwrap_or_default() {
                let note = format!(
                    "{}::{function} is a function, so Kotlin doesn't have it",
                    ty.path
                );
                self.notes.push(note);
            }
        }
    }

    fn root(&mut self, path: &str) -> Result<Id, Trouble> {
        let way: Vec<String> = path.split("::").map(Into::into).collect();
        let found = self.sources.find(&way[..1], &way[1..]).cloned();
        self.add(&found.ok_or_else(|| format!("there is no type {path}"))?)
    }

    /// The type that a comment names, seen from where the comment stands, and the names behind it.
    pub fn named_in_docs(&self, from: &ModuleName, way: &[String]) -> Option<(Id, Vec<String>)> {
        (1..=way.len()).rev().find_map(|end| {
            let found = self.sources.find(from, &way[..end])?;
            let id = self.ids.get(&(found.module.clone(), found.name.clone()))?;
            Some((*id, way[end..].to_vec()))
        })
    }

    /// Where it stands in its file, counted in types.
    pub fn position(&self, id: Id) -> usize {
        let ty = &self.types[id];
        self.sources.position(&ty.module, &ty.name)
    }

    fn add(&mut self, found: &Found) -> Result<Id, Trouble> {
        self.add_with(found, Vec::new())
    }

    /// `open` says what the open types of the type are here. For each other answer it's another type: Kotlin gets a `LineOfText` for
    /// `Line<Arc<str>>`.
    fn add_with(&mut self, found: &Found, open: Vec<Open>) -> Result<Id, Trouble> {
        let codes: Vec<&str> = open.iter().map(|open| open.code.as_str()).collect();
        let of = if open.is_empty() {
            String::new()
        } else {
            format!("::<{}>", codes.join(", "))
        };
        let words: String = (open.iter())
            .map(|open| format!("Of{}", self.kotlins_word(&open.ty)))
            .collect();
        let id_of = (found.module.clone(), format!("{}{of}", found.name));
        if let Some(id) = self.ids.get(&id_of) {
            return Ok(*id);
        }
        let full_name = format!("{}::{}", found.module.join("::"), found.name);
        let path = (self.sources.public_path(found)).ok_or_else(|| {
            format!("{full_name} crosses the border, but its crate doesn't show it")
        })?;
        let path = format!("{path}{of}");
        // Two types for the same thing, in crates that don't know each other.
        let twin = match choices::THE_SAME.iter().find(|(one, _)| *one == path) {
            Some((_, same)) => Some(self.root(same)?),
            None => None,
        };
        let kotlin = twin.map(|twin| self.types[twin].kotlin.clone());
        let id = self.types.len();
        self.ids.insert(id_of, id);
        self.types.push(TypeDef {
            name: found.name.clone(),
            kotlin: (kotlin.or_else(|| choices::renamed(&path)))
                .or_else(|| self.sources.name_in("phone_core", found))
                .or_else(|| self.sources.name_in(&found.home, found))
                .unwrap_or_else(|| found.name.clone())
                + &words,
            package: if twin.is_some() {
                None
            } else {
                choices::package(&found.home, &found.module)
            },
            is_twin: twin.is_some(),
            module: found.module.clone(),
            file: found.file.display().to_string(),
            path: path.clone(),
            docs: found.docs.clone(),
            is_quiet: found.is_quiet && !matches!(found.body, Body::Id)
                || choices::PRIVATE.contains(&found.module[0].as_str()),
            // Replaced below. A type that holds itself finds its place here already.
            shape: Shape::Struct(Vec::new()),
            is_tuple: matches!(found.body, Body::Struct(Fields::Unnamed(_), _)),
            key: None,
            left_out: Vec::new(),
        });
        let outside = std::mem::replace(&mut self.open, open);
        let shape = self.shape(found, &path, id);
        self.open = outside;
        match shape {
            Ok(shape) => self.types[id].shape = shape,
            Err(trouble) => {
                let file = found.file.display();
                self.troubles.push(format!("{path} in {file}: {trouble}"));
            }
        }
        Ok(id)
    }

    fn shape(&mut self, found: &Found, path: &str, id: Id) -> Result<Shape, Trouble> {
        if let Some(leaf) = choices::leaf(path).or_else(|| self.text_in(found, path)) {
            return Ok(Shape::Leaf(leaf));
        }
        // What is open in it is known here.
        let body = match &found.body {
            Body::Struct(fields, true) if !self.open.is_empty() => {
                Body::Struct(fields.clone(), false)
            }
            body => body.clone(),
        };
        Ok(match &body {
            Body::Id => return Err("this id has no line in the choices".to_owned()),
            Body::Alias(_) => return Err("another name of a type is no type of its own".to_owned()),
            Body::Struct(_, true) => {
                return Err("it has a type or a lifetime as a parameter".to_owned());
            }
            Body::Struct(Fields::Unnamed(fields), false) if fields.unnamed.len() == 1 => {
                let field = &fields.unnamed[0];
                if !is_public(&field.vis) {
                    return Err(format!(
                        "what it holds is hidden. A number needs `pub` in front of it in {}. A text needs `pub fn as_str(&self) -> &str` \
                         and, if it comes up, `impl From<&str>`. Anything else needs a line in the choices",
                        found.file.display()
                    ));
                }
                let ty = self.ty(&found.module, &field.ty)?;
                match ty.bare() {
                    // A name for something that has members itself.
                    Ty::Named(inner)
                        if matches!(
                            self.types[*inner].shape,
                            Shape::Struct(_) | Shape::Variants(_)
                        ) =>
                    {
                        Shape::Struct(vec![Member {
                            rust: "0".to_owned(),
                            name: choices::name(&format!("{path}::0"))
                                .map_or_else(|| self.natural_name(&ty), Into::into),
                            docs: String::new(),
                            ty,
                            is_shared: false,
                            is_piece: false,
                            is_followed: false,
                        }])
                    }
                    _ => Shape::Wrapper(ty),
                }
            }
            Body::Struct(fields, false) => {
                Shape::Struct(self.members(found, path, id, None, fields)?)
            }
            Body::Enum(variants) => {
                let mut all = Vec::new();
                for variant in variants {
                    let name = variant.ident.to_string();
                    let its_path = format!("{path}::{name}");
                    if let Some(its) = choices::left_out(&its_path) {
                        self.types[id].left_out.push(its);
                        continue;
                    }
                    let elsewhere = self.docs_elsewhere(path, &name);
                    let (docs, docs_in) =
                        elsewhere.unwrap_or_else(|| (docs(&variant.attrs), found.module.clone()));
                    all.push(Variant {
                        members: self.members(
                            found,
                            &its_path,
                            id,
                            Some(&name),
                            &variant.fields,
                        )?,
                        docs,
                        docs_in,
                        is_tuple: matches!(variant.fields, Fields::Unnamed(_)),
                        name,
                    });
                }
                if all.is_empty() {
                    return Err(
                        "it has no variants. Use `()` where there is nothing to say".to_owned()
                    );
                }
                if self.types[id].left_out.is_empty()
                    && all.iter().all(|variant| variant.members.is_empty())
                {
                    Shape::Words(all)
                } else {
                    Shape::Variants(all)
                }
            }
        })
    }

    /// Some variants have their comment at another type, where the same names stand.
    fn docs_elsewhere(&self, path: &str, variant: &str) -> Option<(String, ModuleName)> {
        let (_, other) = choices::DOCS_FROM.iter().find(|(of, _)| *of == path)?;
        let way: Vec<String> = other.split("::").map(Into::into).collect();
        let other = self.sources.find(&way[..1], &way[1..])?;
        let Body::Enum(variants) = &other.body else {
            return None;
        };
        let its = variants.iter().find(|its| its.ident == variant)?;
        Some((docs(&its.attrs), other.module.clone())).filter(|(docs, _)| !docs.is_empty())
    }

    fn members(
        &mut self,
        found: &Found,
        path: &str,
        id: Id,
        variant: Option<&str>,
        fields: &Fields,
    ) -> Result<Vec<Member>, Trouble> {
        let mut members = Vec::new();
        let is_of_a_feature = self.only_of_features.contains(&found.module[0]);
        for (place, field) in fields.iter().enumerate() {
            let rust = field
                .ident
                .as_ref()
                .map_or_else(|| place.to_string(), ToString::to_string);
            let its_path = format!("{path}::{rust}");
            if let Some(its) = choices::left_out(&its_path) {
                self.types[id].left_out.push(its);
                continue;
            }
            if self.is_nothing(&found.module, &field.ty) {
                let nothing = Some("()".to_owned());
                self.types[id].left_out.push(LeftOut {
                    path: its_path,
                    up: nothing.clone(),
                    test: nothing,
                });
                continue;
            }
            let crosses_as = choices::CROSS_AS.iter().find(|its| its.member == its_path);
            // The members of a variant are always as visible as the type.
            let is_hidden = variant.is_none() && !is_public(&field.vis);
            if is_hidden && !is_of_a_feature {
                return Err(format!(
                    "its member {rust} is hidden, so nobody outside can read it"
                ));
            }
            // The crate has hidden it, and so it has nothing to say to a screen. When such a type comes up, nobody can make one, and that is
            // an error later.
            if is_hidden || crosses_as.is_none() && self.hides_all(&found.module, &field.ty) {
                self.notes
                    .push(format!("{its_path} is hidden, so Kotlin doesn't have it"));
                self.types[id].left_out.push(LeftOut {
                    path: its_path,
                    up: None,
                    test: None,
                });
                continue;
            }
            let before = std::mem::replace(&mut self.at, its_path.clone());
            let ty = match crosses_as {
                Some(its) => self.crosses_as(its),
                None => self.ty(&found.module, &field.ty),
            };
            self.at = before;
            let ty = ty.and_then(|ty| {
                if hides_a_gap(&ty, false) {
                    return Err(
                        "something in it can be missing, and there's no place that could say so. \
                                Give it a type of its own, or a line in CROSS_AS"
                            .to_owned(),
                    );
                }
                if has_a_list_in_a_list(&ty) {
                    return Err(
                        "it's a list of lists, and the bytes have none. Give the inner one a type of its own, \
                                or a line in CROSS_AS"
                            .to_owned(),
                    );
                }
                Ok(ty)
            });
            let ty = match ty {
                Ok(ty) => ty,
                Err(trouble) => {
                    let file = found.file.display();
                    self.troubles
                        .push(format!("{its_path} in {file}: {trouble}"));
                    continue;
                }
            };
            let name = match (choices::name(&its_path), &field.ident) {
                (Some(name), _) => name.to_owned(),
                (None, Some(name)) => name.to_string(),
                // In a type with a parameter, so that its member has one name whatever stands there.
                (None, None) if fields.len() == 1 && self.stands_open(&field.ty) => {
                    "value".to_owned()
                }
                (None, None) if fields.len() == 1 => {
                    let is_a_word = variant == Some("Other") && ty == Ty::Text(Text::Plain);
                    if is_a_word {
                        "word".to_owned()
                    } else {
                        self.natural_name(&ty)
                    }
                }
                (None, None) => self.natural_name(&ty),
            };
            if members.iter().any(|other: &Member| other.name == name) {
                return Err(format!(
                    "two members would be called {name}. Give them names in Rust, or a line in the choices ({its_path})"
                ));
            }
            members.push(Member {
                rust,
                name,
                docs: docs(&field.attrs),
                is_shared: is_shared(&field.ty),
                is_piece: false,
                is_followed: false,
                ty,
            });
        }
        Ok(members)
    }

    /// Whether this is the parameter of the type that is being read.
    fn stands_open(&self, ty: &Type) -> bool {
        matches!(ty, Type::Path(path) if self.open.iter().any(|open| way(&path.path) == [open.name.as_str()]))
    }

    /// Behind all other names that the type has.
    fn behind(&self, module: &ModuleName, ty: &Type) -> (ModuleName, Type) {
        if let Type::Path(path) = ty
            && let Some(found) = self.sources.find(module, &way(&path.path))
            && let Body::Alias(alias) = &found.body
        {
            return self.behind(&found.module, alias);
        }
        (module.clone(), ty.clone())
    }

    fn is_nothing(&self, module: &ModuleName, ty: &Type) -> bool {
        matches!(self.behind(module, ty).1, Type::Tuple(tuple) if tuple.elems.is_empty())
    }

    /// Whether this is, or holds in an `Option` or an `Arc`, a struct that shows nothing of what it has.
    fn hides_all(&self, module: &ModuleName, ty: &Type) -> bool {
        let (module, ty) = self.behind(module, ty);
        let Type::Path(path) = &ty else { return false };
        if let Some(inner) = only_argument(&path.path) {
            return self.hides_all(&module, inner);
        }
        let Some(found) = self.sources.find(&module, &way(&path.path)) else {
            return false;
        };
        let Body::Struct(fields, _) = &found.body else {
            return false;
        };
        let its_path = self.sources.public_path(found).unwrap_or_default();
        // An id with a hidden number is a mistake that has to be named, because an input needs it.
        let is_number = |ty: &Type| matches!(self.behind(&found.module, ty).1, Type::Path(path) if path.path.is_ident("u64"));
        self.only_of_features.contains(&found.module[0])
            && !fields.is_empty()
            && !(fields.iter()).any(|field| is_public(&field.vis) || is_number(&field.ty))
            && choices::leaf(&its_path).is_none()
            && self.text_in(found, &its_path).is_none()
    }

    /// The one text of a type that hides it and shows it with `as_str`.
    fn text_in(&self, found: &Found, path: &str) -> Option<&'static Leaf> {
        let Body::Struct(Fields::Unnamed(fields), false) = &found.body else {
            return None;
        };
        let ways = self.sources.ways_of(found);
        let only = fields.unnamed.first()?;
        if fields.unnamed.len() != 1 || is_public(&only.vis) || !ways.shows_text {
            return None;
        }
        // The tool runs once and ends, so nothing is lost by keeping these.
        let kept = |text: String| -> &'static str { Box::leak(text.into_boxed_str()) };
        let made = |way: &Option<String>| {
            let code = way.as_ref()?.strip_prefix("Self")?;
            Some(format!("{path}{code}"))
        };
        let read = made(&ways.from_text).unwrap_or_default();
        let random = made(&ways.for_tests).or(made(&ways.from_text));
        let random = random.map(|way| way.replace("{}", "&*random.id::<String>()"));
        Some(Box::leak(Box::new(Leaf {
            path: kept(path.to_owned()),
            write: "{}.as_str()",
            read: kept(read),
            random: kept(random.unwrap_or_default()),
        })))
    }

    /// The types of which a test can make a value. A crate can hide something in a type so that only its own rules make one.
    pub fn can_be_made(&self) -> BTreeSet<Id> {
        let mut can: BTreeSet<Id> = (0..self.types.len()).collect();
        loop {
            let still = |id: &Id| {
                let ty = &self.types[*id];
                let made = |member: &Member| self.can_make(&member.ty, &can);
                let has_all =
                    |path: &str| ty.leaves_out_of(path).all(|(_, its)| its.test.is_some());
                match &ty.shape {
                    Shape::Wrapper(inner) => self.can_make(inner, &can),
                    Shape::Leaf(leaf) => !leaf.random.is_empty(),
                    Shape::Words(_) => true,
                    Shape::Struct(_)
                        if choices::MADE_FOR_TESTS.iter().any(|(of, _)| *of == ty.path) =>
                    {
                        true
                    }
                    Shape::Struct(members) => has_all(&ty.path) && members.iter().all(made),
                    Shape::Variants(variants) => variants.iter().any(|variant| {
                        has_all(&format!("{}::{}", ty.path, variant.name))
                            && variant.members.iter().all(made)
                    }),
                }
            };
            let now: BTreeSet<Id> = can.iter().copied().filter(still).collect();
            if now == can {
                return can;
            }
            can = now;
        }
    }

    pub fn can_make(&self, ty: &Ty, can: &BTreeSet<Id>) -> bool {
        match ty {
            Ty::Named(id) => can.contains(id),
            Ty::Held(inner) | Ty::List(inner, List::Exactly(_)) => self.can_make(inner, can),
            Ty::Pair(first, second) => self.can_make(first, can) && self.can_make(second, can),
            _ => true,
        }
    }

    /// A word for a type, for the name of another one.
    fn kotlins_word(&self, ty: &Ty) -> String {
        match ty.bare() {
            Ty::Named(id) => self.types[*id].kotlin.clone(),
            Ty::Whole(_) => "Number".to_owned(),
            Ty::Text(_) => "Text".to_owned(),
            Ty::Maybe(inner) => format!("Maybe{}", self.kotlins_word(inner)),
            Ty::List(inner, _) => format!("ListOf{}", self.kotlins_word(inner)),
            other => format!("{other:?}")
                .chars()
                .filter(char::is_ascii_alphanumeric)
                .collect(),
        }
    }

    /// The type as Rust code that means the same everywhere.
    fn code(&self, module: &ModuleName, ty: &Type) -> Result<String, Trouble> {
        let path = match ty {
            Type::Path(path) => path,
            Type::Slice(slice) => return Ok(format!("[{}]", self.code(module, &slice.elem)?)),
            _ => return Err("a type of a form that can't stand for an open one".to_owned()),
        };
        let way = way(&path.path);
        let last = way.last().cloned().unwrap_or_default();
        if let Some(open) = self.open.iter().find(|open| way == [open.name.as_str()]) {
            return Ok(open.code.clone());
        }
        let mut inside = Vec::new();
        if let Some(PathArguments::AngleBracketed(arguments)) =
            path.path.segments.last().map(|last| &last.arguments)
        {
            for argument in &arguments.args {
                if let GenericArgument::Type(ty) = argument {
                    inside.push(self.code(module, ty)?);
                }
            }
        }
        let name = match self.sources.find(module, &way) {
            Some(found) => (self.sources.public_path(found))
                .ok_or_else(|| format!("nobody outside its crate sees {last}"))?,
            None => match last.as_str() {
                "Arc" => "std::sync::Arc".to_owned(),
                "BTreeMap" | "BTreeSet" => format!("std::collections::{last}"),
                _ => last,
            },
        };
        Ok(if inside.is_empty() {
            name
        } else {
            format!("{name}<{}>", inside.join(", "))
        })
    }

    /// What a value without a name is called, by its type.
    fn natural_name(&self, ty: &Ty) -> String {
        match ty {
            Ty::Held(inner) | Ty::Maybe(inner) | Ty::CrossesAs(_, inner) => {
                self.natural_name(inner)
            }
            Ty::Bool => "on".into(),
            Ty::Whole(_) | Ty::Fraction | Ty::SmallFraction => "number".into(),
            Ty::Text(_) => "text".into(),
            Ty::Bytes(_) => "bytes".into(),
            Ty::Color => "color".into(),
            Ty::List(..) | Ty::Rows(_) => "list".into(),
            Ty::Pair(..) => "pair".into(),
            Ty::Map(..) => "map".into(),
            Ty::Allowed(_) => "allowed".into(),
            Ty::Named(id) if choices::name_by_type(&self.types[*id].path).is_some() => {
                choices::name_by_type(&self.types[*id].path)
                    .unwrap_or_default()
                    .into()
            }
            Ty::Named(id) => {
                let name = &self.types[*id].name;
                let short = ["Id", "Key"].iter().find_map(|end| name.strip_suffix(end));
                small(short.filter(|short| !short.is_empty()).unwrap_or(name))
            }
        }
    }

    fn ty(&mut self, module: &ModuleName, ty: &Type) -> Result<Ty, Trouble> {
        match ty {
            Type::Tuple(tuple) if tuple.elems.len() == 2 => {
                let first = self.ty(module, &tuple.elems[0])?;
                Ok(Ty::Pair(
                    first.into(),
                    self.ty(module, &tuple.elems[1])?.into(),
                ))
            }
            Type::Tuple(tuple) if tuple.elems.len() > 2 => {
                let types = (tuple.elems.iter())
                    .map(|ty| self.ty(module, ty))
                    .collect::<Result<Vec<_>, _>>()?;
                self.tuple(module, types)
            }
            Type::Reference(reference) if is_named(&reference.elem, "str") => {
                Ok(Ty::Text(Text::Fixed))
            }
            // Written in Rust's code, so it can only go down.
            Type::Reference(reference) if matches!(*reference.elem, Type::Slice(_)) => {
                let Type::Slice(slice) = &*reference.elem else {
                    unreachable!()
                };
                Ok(Ty::List(self.ty(module, &slice.elem)?.into(), List::Fixed))
            }
            Type::Array(array) => {
                let syn::Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Int(len),
                    ..
                }) = &array.len
                else {
                    return Err("an array whose length isn't a number".to_owned());
                };
                let len = len.base10_parse().map_err(|error| error.to_string())?;
                if !is_named(&array.elem, "u8") {
                    return Ok(Ty::List(
                        self.ty(module, &array.elem)?.into(),
                        List::Exactly(len),
                    ));
                }
                Ok(if len == 3 {
                    Ty::Color
                } else {
                    Ty::Bytes(Bytes::Exactly(len))
                })
            }
            Type::Path(path) => self.path(module, &path.path),
            _ => Err("a type of a form that nobody here can carry".to_owned()),
        }
    }

    fn crosses_as(&mut self, its: &'static CrossAs) -> Result<Ty, Trouble> {
        let ty: Type = syn::parse_str(its.ty).map_err(|error| error.to_string())?;
        let from: ModuleName = its
            .seen_from
            .iter()
            .map(|name| (*name).to_owned())
            .collect();
        Ok(Ty::CrossesAs(its, self.ty(&from, &ty)?.into()))
    }

    /// The two sorts of ranges that cross. Kotlin's own ranges hold their last number, too, and don't tell one empty range from another.
    fn range(&mut self, number: &'static str) -> Id {
        let range = format!("std::ops::Range<{number}>");
        if let Some(id) = self.types.iter().position(|ty| ty.path == range) {
            return id;
        }
        let (kotlin, docs) = if number == "u32" {
            ("Span", "From where to where, in letters.")
        } else {
            (
                "Part",
                "A part of something long, such as a file or its lines.",
            )
        };
        let member = |rust: &str, name: &str, docs: &str| Member {
            rust: rust.to_owned(),
            name: name.to_owned(),
            docs: docs.to_owned(),
            ty: Ty::Whole(number),
            is_shared: false,
            is_piece: false,
            is_followed: false,
        };
        self.types.push(TypeDef {
            name: kotlin.to_owned(),
            kotlin: kotlin.to_owned(),
            package: None,
            is_twin: false,
            module: vec!["phone_core".to_owned()],
            file: "phone-core/src/lib.rs".to_owned(),
            path: range,
            docs: docs.to_owned(),
            is_quiet: false,
            shape: Shape::Struct(vec![
                member("start", "from", "The first one."),
                member("end", "until", "The first one that isn't in it any more."),
            ]),
            is_tuple: false,
            key: None,
            left_out: Vec::new(),
        });
        self.types.len() - 1
    }

    /// Kotlin has nothing for so many values without names, so it gets a type for them.
    fn tuple(&mut self, module: &ModuleName, types: Vec<Ty>) -> Result<Ty, Trouble> {
        let line = choices::TUPLES.iter().find(|(of, ..)| *of == self.at);
        let (of, kotlin, names) = line
            .filter(|(.., names)| names.len() == types.len())
            .ok_or_else(|| {
                format!(
                    "{} members without names need them in the choices ({})",
                    types.len(),
                    self.at
                )
            })?;
        let path = format!(
            "({})",
            (types.iter())
                .map(|ty| crate::rust_side::rust_type(self, ty))
                .collect::<Vec<_>>()
                .join(", ")
        );
        let members = (names.iter().zip(types).enumerate())
            .map(|(place, (name, ty))| Member {
                rust: place.to_string(),
                name: (*name).to_owned(),
                docs: String::new(),
                ty,
                is_shared: false,
                is_piece: false,
                is_followed: false,
            })
            .collect();
        let like = of
            .rsplit("::")
            .nth(1)
            .and_then(|owner| self.sources.find(module, &[owner.to_owned()]));
        let like = like.ok_or("a tuple in a type that isn't there")?;
        self.types.push(TypeDef {
            name: (*kotlin).to_owned(),
            kotlin: (*kotlin).to_owned(),
            package: choices::package(&like.home, &like.module),
            is_twin: false,
            module: module.clone(),
            file: like.file.display().to_string(),
            path,
            docs: String::new(),
            is_quiet: like.is_quiet,
            shape: Shape::Struct(members),
            is_tuple: true,
            key: None,
            left_out: Vec::new(),
        });
        Ok(Ty::Named(self.types.len() - 1))
    }

    fn path(&mut self, module: &ModuleName, path: &syn::Path) -> Result<Ty, Trouble> {
        let way = way(path);
        if let Some(open) = self.open.iter().find(|open| way == [open.name.as_str()]) {
            return Ok(open.ty.clone());
        }
        let last = way.last().cloned().unwrap_or_default();
        let arguments = match &path.segments[path.segments.len() - 1].arguments {
            PathArguments::AngleBracketed(arguments) => arguments
                .args
                .iter()
                .filter_map(|argument| match argument {
                    GenericArgument::Type(ty) => Some(ty),
                    _ => None,
                })
                .collect(),
            _ => Vec::new(),
        };
        match (last.as_str(), arguments.as_slice()) {
            ("Box" | "Arc", [inner]) => {
                if is_named(inner, "str") {
                    return Ok(Ty::Text(Text::Plain));
                }
                if let Type::Slice(slice) = inner {
                    if is_named(&slice.elem, "u8") {
                        return Ok(Ty::Bytes(Bytes::Shared));
                    }
                    return Ok(Ty::List(
                        self.ty(module, &slice.elem)?.into(),
                        List::InOrder,
                    ));
                }
                return Ok(Ty::Held(self.ty(module, inner)?.into()));
            }
            ("Zeroizing", [inner]) if is_bytes(inner) => return Ok(Ty::Bytes(Bytes::Wiped)),
            ("Vec", [inner]) if is_named(inner, "u8") => return Ok(Ty::Bytes(Bytes::Any)),
            ("Vec", [inner]) => return Ok(Ty::List(self.ty(module, inner)?.into(), List::InOrder)),
            ("BTreeSet", [inner]) => {
                return Ok(Ty::List(self.ty(module, inner)?.into(), List::Set));
            }
            ("Option", [inner]) => {
                let inner = self.ty(module, inner)?;
                if let Ty::Maybe(_) | Ty::Allowed(_) = inner {
                    return Err("two ways in one to say that something isn't there".to_owned());
                }
                return Ok(Ty::Maybe(inner.into()));
            }
            ("Result", [Type::Tuple(nothing), why]) if nothing.elems.is_empty() => {
                return Ok(Ty::Allowed(self.ty(module, why)?.into()));
            }
            ("ListChange", [row]) => {
                let Ty::Named(row) = self.ty(module, row)? else {
                    return Err("rows that aren't of a type of their own".to_owned());
                };
                self.is_a_row(row)?;
                return Ok(Ty::Rows(row));
            }
            ("Range", [inner]) if is_named(inner, "u32") => {
                return Ok(Ty::Named(self.range("u32")));
            }
            ("Range", [inner]) if is_named(inner, "u64") => {
                return Ok(Ty::Named(self.range("u64")));
            }
            ("BTreeMap", [key, value]) => {
                let key = self.ty(module, key)?;
                return Ok(Ty::Map(key.into(), self.ty(module, value)?.into()));
            }
            (_, [_, ..]) => {
                let found = self.sources.find(module, &way).cloned();
                let found = found.filter(|found| {
                    found.parameters.len() == arguments.len()
                        && matches!(found.body, Body::Struct(..) | Body::Enum(_))
                });
                let found = found
                    .ok_or_else(|| format!("nobody here can carry {last} with a type in it"))?;
                let mut open = Vec::new();
                for (name, ty) in found.parameters.iter().zip(arguments) {
                    open.push(Open {
                        name: name.clone(),
                        code: self.code(module, ty)?,
                        ty: self.ty(module, ty)?,
                    });
                }
                return Ok(Ty::Named(self.add_with(&found, open)?));
            }
            _ => {}
        }
        if let Some(found) = self.sources.find(module, &way).cloned() {
            if let Body::Alias(alias) = &found.body {
                return self.ty(&found.module, alias);
            }
            return Ok(Ty::Named(self.add(&found)?));
        }
        Ok(match last.as_str() {
            "bool" => Ty::Bool,
            "i64" => Ty::Whole("i64"),
            "u64" => Ty::Whole("u64"),
            "u128" => Ty::Whole("u128"),
            "u32" => Ty::Whole("u32"),
            "i32" => Ty::Whole("i32"),
            "u16" => Ty::Whole("u16"),
            "u8" => Ty::Whole("u8"),
            "usize" => Ty::Whole("usize"),
            "f64" => Ty::Fraction,
            "f32" => Ty::SmallFraction,
            "String" => Ty::Text(Text::Plain),
            "PathBuf" => Ty::Text(Text::Path),
            "IpAddr" => Ty::Bytes(Bytes::Ip),
            _ => {
                return Err(format!(
                    "nobody here can carry {}. If it's something that no screen needs, hide the member. If one does, give it a type that \
                     crosses, or a line in the choices",
                    way.join("::")
                ));
            }
        })
    }

    fn is_a_row(&mut self, id: Id) -> Result<(), Trouble> {
        if self.types[id].key.is_some() {
            return Ok(());
        }
        let row = self.types[id].clone();
        let way = [row.module.clone(), vec![row.name.clone()]].concat();
        let found = self
            .sources
            .find(&way[..1], &way[1..])
            .ok_or("a row without a type")?;
        let key = (self.sources.key(found).cloned())
            .ok_or_else(|| format!("{} isn't Keyed", row.name))?;
        let ty = self.ty(&row.module, &key.ty)?;
        let by_hand = choices::KEYS.iter().find(|(of, _)| *of == row.path);
        let way = match (by_hand, key.way) {
            (Some((_, way)), _) => (*way).to_owned(),
            (None, Some(mut way)) => {
                // Only a member without a name has another one in Kotlin.
                if let (Shape::Struct(members), Some(first)) = (&row.shape, way.first_mut())
                    && let Some(member) = members.iter().find(|member| member.rust == *first)
                {
                    first.clone_from(&member.name);
                }
                let way: Vec<String> = way.iter().map(|name| camel(name)).collect();
                way.join(".")
            }
            (None, None) => {
                return Err(format!(
                    "the key of {} isn't simply a member, so it needs a line in the choices",
                    row.path
                ));
            }
        };
        self.types[id].key = Some((way, ty));
        Ok(())
    }

    /// Whether a value of this type can have another one of the same type somewhere inside.
    pub fn holds_itself(&self, ty: &Ty) -> bool {
        let mut ids = Vec::new();
        ty.names(&mut ids);
        ids.into_iter().any(|id| {
            let mut inside = Vec::new();
            for ty in self.types[id].holds() {
                ty.names(&mut inside);
            }
            self.reached_from(&inside).contains(&id)
        })
    }

    /// The types that these ones are made of, and they themselves.
    pub fn reached_from(&self, roots: &[Id]) -> BTreeSet<Id> {
        let mut reached = BTreeSet::new();
        let mut to_do = roots.to_vec();
        while let Some(id) = to_do.pop() {
            if reached.insert(id) {
                for ty in self.types[id].holds() {
                    ty.names(&mut to_do);
                }
            }
        }
        reached
    }
}

impl TypeDef {
    /// What stands in front of the members when Rust makes one or takes it apart.
    pub fn constructor(&self) -> &str {
        if self.path.starts_with('(') {
            ""
        } else {
            // Without what a range is made of.
            let name = self.path.split('<').next().unwrap_or_default();
            name.trim_end_matches("::")
        }
    }

    /// Everything that it's made of.
    pub fn holds(&self) -> Vec<&Ty> {
        let mut all: Vec<&Ty> = match &self.shape {
            Shape::Struct(members) => members.iter().map(|member| &member.ty).collect(),
            Shape::Wrapper(ty) => vec![ty],
            Shape::Leaf(_) | Shape::Words(_) => Vec::new(),
            Shape::Variants(variants) => variants
                .iter()
                .flat_map(|variant| &variant.members)
                .map(|member| &member.ty)
                .collect(),
        };
        all.extend(self.key.as_ref().map(|(_, ty)| ty));
        all
    }
}

impl Ty {
    pub fn names(&self, into: &mut Vec<Id>) {
        match self {
            Self::Named(id) | Self::Rows(id) => into.push(*id),
            Self::Maybe(ty)
            | Self::List(ty, _)
            | Self::Allowed(ty)
            | Self::Held(ty)
            | Self::CrossesAs(_, ty) => ty.names(into),
            Self::Pair(first, second) | Self::Map(first, second) => {
                first.names(into);
                second.names(into);
            }
            _ => {}
        }
    }

    /// Without what only Rust sees.
    pub fn bare(&self) -> &Self {
        match self {
            Self::Held(ty) | Self::CrossesAs(_, ty) => ty.bare(),
            _ => self,
        }
    }
}

/// Whether something can be missing where the bytes have no place to say so: an item of a list, or what is there already only perhaps.
fn hides_a_gap(ty: &Ty, is_inside: bool) -> bool {
    match ty {
        Ty::Maybe(inner) | Ty::Allowed(inner) => is_inside || hides_a_gap(inner, true),
        Ty::List(inner, _) => hides_a_gap(inner, true),
        Ty::Held(inner) | Ty::CrossesAs(_, inner) => hides_a_gap(inner, is_inside),
        Ty::Pair(first, second) | Ty::Map(first, second) => {
            hides_a_gap(first, false) || hides_a_gap(second, false)
        }
        _ => false,
    }
}

fn has_a_list_in_a_list(ty: &Ty) -> bool {
    let is_a_list = |ty: &Ty| matches!(ty.bare(), Ty::List(..) | Ty::Map(..));
    match ty {
        Ty::List(inner, _) => is_a_list(inner) || has_a_list_in_a_list(inner),
        Ty::Held(inner) | Ty::Maybe(inner) | Ty::Allowed(inner) => has_a_list_in_a_list(inner),
        _ => false,
    }
}

/// Whether it's an `Arc`, or an `Option` with one.
fn is_shared(ty: &Type) -> bool {
    let Type::Path(path) = ty else { return false };
    match way(&path.path).last().map(String::as_str) {
        Some("Arc") => true,
        Some("Option") => only_argument(&path.path).is_some_and(is_shared),
        _ => false,
    }
}

fn way(path: &syn::Path) -> Vec<String> {
    path.segments
        .iter()
        .map(|segment| segment.ident.to_string())
        .collect()
}

/// The one type between the angle brackets of a path.
fn only_argument(path: &syn::Path) -> Option<&Type> {
    let PathArguments::AngleBracketed(arguments) = &path.segments.last()?.arguments else {
        return None;
    };
    match arguments.args.iter().collect::<Vec<_>>().as_slice() {
        [GenericArgument::Type(only)] => Some(only),
        _ => None,
    }
}

fn is_named(ty: &Type, name: &str) -> bool {
    matches!(ty, Type::Path(path) if path.path.is_ident(name))
}

fn is_bytes(ty: &Type) -> bool {
    let Type::Path(path) = ty else { return false };
    path.path.segments.last().is_some_and(|last| {
        let PathArguments::AngleBracketed(arguments) = &last.arguments else { return false };
        last.ident == "Vec" && matches!(arguments.args.first(), Some(GenericArgument::Type(inner)) if is_named(inner, "u8"))
    })
}

/// `HomeRow` becomes `home_row`.
pub fn small(name: &str) -> String {
    let mut small = String::new();
    for (place, letter) in name.chars().enumerate() {
        if letter.is_uppercase() && place > 0 {
            small.push('_');
        }
        small.extend(letter.to_lowercase());
    }
    small
}

/// `home_row` becomes `homeRow`.
pub fn camel(name: &str) -> String {
    let mut camel = String::new();
    let mut is_next_large = false;
    for letter in name.chars() {
        if letter == '_' {
            is_next_large = true;
        } else if std::mem::take(&mut is_next_large) {
            camel.extend(letter.to_uppercase());
        } else {
            camel.push(letter);
        }
    }
    camel
}
