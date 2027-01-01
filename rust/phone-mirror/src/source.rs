//! Reads the sources of our crates and finds what a name means in them, as far as types need it.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use syn::parse::{Parse, ParseStream};
use syn::{Attribute, Fields, Item, Path as RustPath, UseTree, Visibility};

use crate::Trouble;
use crate::choices::{FOREIGN, REEXPORTED_BY, SHOWN_BY};
use crate::crates::Crates;

/// A module by its crate and its own name in it, for example `["phone_core", "joining", "said"]`.
pub type ModuleName = Vec<String>;

/// A type as it stands in a source file.
#[derive(Clone, Debug)]
pub struct Found {
    pub module: ModuleName,
    pub name: String,
    /// The crate of ours that shows it. That's its own one, except for a word list of a foreign crate.
    pub home: String,
    /// As the code that is made from it names it, see [`Sources::shown`].
    pub file: PathBuf,
    pub docs: String,
    /// It hides something from logs: its `Debug` was written by hand, or it has none.
    pub is_quiet: bool,
    /// The names of its types that are left open, such as `T`.
    pub parameters: Vec<String>,
    pub body: Body,
}

#[derive(Clone, Debug)]
pub enum Body {
    Struct(Fields, bool),
    Enum(Vec<syn::Variant>),
    Alias(Box<syn::Type>),
    /// Made by a small macro that holds one text, as all ids are.
    Id,
}

/// How a row is known: the way to the key, if it's simply a member, and its type.
#[derive(Clone, Debug)]
pub struct RowKey {
    pub way: Option<Vec<String>>,
    pub ty: syn::Type,
}

/// What the code of a type offers to whoever wants to read or make one, for a type that hides what it holds.
#[derive(Clone, Debug, Default)]
pub struct Ways {
    /// It shows its text with `as_str`.
    pub shows_text: bool,
    /// Makes one from the text `{}`, a `&str`. The type itself is `Self`.
    pub from_text: Option<String>,
    /// The same, but only for tests.
    pub for_tests: Option<String>,
    /// Its public functions that somebody who has one can ask, with what they want to know.
    pub functions: Vec<String>,
}

/// A line in the list of the features.
struct Line {
    module: ModuleName,
    name: syn::Ident,
    feature: Vec<String>,
}

#[derive(Default)]
struct Module {
    types: BTreeMap<String, Found>,
    /// The names of the types as they follow each other in the file.
    order: Vec<String>,
    /// What `use` brings in, by the name it has here.
    imports: BTreeMap<String, Vec<String>>,
    /// Which of the imports are only for the module itself.
    private: BTreeSet<String>,
    /// The modules whose names are all here.
    globs: Vec<Vec<String>>,
    keys: BTreeMap<String, RowKey>,
    /// What each `impl Feature for ..` says about its three types, by the name of the feature's own type.
    features: BTreeMap<String, BTreeMap<String, syn::Type>>,
    /// The other `impl`s for a type, which can be of another module.
    impls: Vec<(Vec<String>, syn::ItemImpl)>,
}

impl Module {
    fn add(&mut self, found: Found) {
        self.order.push(found.name.clone());
        self.types.insert(found.name.clone(), found);
    }
}

#[derive(Default)]
pub struct Sources {
    root: PathBuf,
    /// Each crate with its folder.
    crates: BTreeMap<String, PathBuf>,
    modules: BTreeMap<ModuleName, Module>,
    list: Vec<Line>,
    ways: BTreeMap<(ModuleName, String), Ways>,
    /// The modules that others can name.
    open: BTreeSet<ModuleName>,
}

impl Sources {
    /// Reads these crates, each with the modules that its `lib.rs` leads to.
    pub fn read(root: &Path, crates: &Crates) -> Result<Self, Trouble> {
        let mut sources = Self {
            root: root.to_owned(),
            crates: crates.all.clone(),
            ..Self::default()
        };
        for (name, folder) in &crates.all {
            let folder = folder.join("src");
            sources.file(&folder.join("lib.rs"), &folder, vec![name.clone()])?;
        }
        sources.foreign();
        sources.features()?;
        sources.ways();
        Ok(sources)
    }

    /// Makes what the macro `features!` in phone-all makes: one type each for what is opened, for the inputs and for the pages, with a
    /// variant for each feature. The types in them are those that the features name in their `impl Feature`.
    fn features(&mut self) -> Result<(), Trouble> {
        let mut made: BTreeMap<&str, Vec<syn::Variant>> = BTreeMap::new();
        for line in std::mem::take(&mut self.list) {
            let Line {
                module,
                name,
                feature,
            } = &line;
            let of = format!("{} in the list of the features", feature.join("::"));
            let found = (self.find(module, feature)).ok_or_else(|| format!("{of} isn't there"))?;
            let (its_module, its_name, file) =
                (found.module.clone(), found.name.clone(), found.file.clone());
            let its = self
                .modules
                .get_mut(&its_module)
                .ok_or("a type without a module")?;
            let types = (its.features.get(&its_name).cloned())
                .ok_or_else(|| format!("{of} has no `impl Feature` beside it"))?;
            for kind in ["Open", "Input", "Page"] {
                let ty = types
                    .get(kind)
                    .ok_or_else(|| format!("{of} names no {kind}"))?;
                // Its names mean what they mean where the `impl` stands.
                let alias = format!("{kind}Of{name}");
                its.add(Found {
                    module: its_module.clone(),
                    name: alias.clone(),
                    home: its_module[0].clone(),
                    file: file.clone(),
                    docs: String::new(),
                    is_quiet: false,
                    parameters: Vec::new(),
                    body: Body::Alias(Box::new(ty.clone())),
                });
                let way = [&["crate".to_owned()], &its_module[1..], &[alias]].concat();
                let variant = format!(
                    "/// Of `pages.{}`.\n{name}({})",
                    crate::kotlin_types::small_first(&name.to_string()),
                    way.join("::")
                );
                let variant = syn::parse_str(&variant).map_err(|error| error.to_string())?;
                made.entry(kind).or_default().push(variant);
            }
        }
        for (name, variants) in made {
            let docs = match name {
                "Open" => {
                    "Opens the page of a feature: a page that the core carries without knowing it."
                }
                "Input" => "What the person does on the page of a feature.",
                _ => "The page of a feature, always whole.",
            };
            let module = vec!["phone_all".to_owned()];
            let file = self.shown(&self.root.join("phone-all/src/lib.rs"));
            let list = (self.modules.get_mut(&module)).ok_or("phone_all isn't read")?;
            list.add(Found {
                module,
                name: name.to_owned(),
                home: "phone_all".to_owned(),
                file,
                docs: docs.to_owned(),
                is_quiet: false,
                parameters: Vec::new(),
                body: Body::Enum(variants),
            });
        }
        Ok(())
    }

    /// Collects what the code of each type offers.
    fn ways(&mut self) {
        let mut all: BTreeMap<(ModuleName, String), Ways> = BTreeMap::new();
        for (module, its) in &self.modules {
            for (of, code) in &its.impls {
                if let Some(found) = self.find(module, of) {
                    let ways = all
                        .entry((found.module.clone(), found.name.clone()))
                        .or_default();
                    ways.add(code);
                }
            }
        }
        self.ways = all;
    }

    /// What the code of this type offers.
    pub fn ways_of(&self, found: &Found) -> Ways {
        let its = (found.module.clone(), found.name.clone());
        self.ways.get(&its).cloned().unwrap_or_default()
    }

    fn foreign(&mut self) {
        for it in FOREIGN {
            let Some((of, name)) = it.name.split_once("::") else {
                continue;
            };
            let variants = it.words.iter().map(|name| word(quoted(name)));
            let module = vec![of.to_owned()];
            let its = self.crates.get(it.shown_by).unwrap_or(&self.root);
            let file = self.shown(&its.join("src/lib.rs"));
            self.modules.entry(module.clone()).or_default().add(Found {
                module,
                name: name.to_owned(),
                home: it.shown_by.to_owned(),
                file,
                docs: it.docs.to_owned(),
                is_quiet: false,
                parameters: Vec::new(),
                body: Body::Enum(variants.collect()),
            });
        }
    }

    /// What a file is called in the code that is made from it. Cargo's checkout path differs between computers, so use the
    /// shared repository's own crate folder.
    fn shown(&self, file: &Path) -> PathBuf {
        if let Ok(below) = file.strip_prefix(&self.root) {
            return Path::new("rust").join(below);
        }
        let its = |folder: &PathBuf| {
            let crates = Path::new("alfonso-rules/crates");
            Some(
                crates
                    .join(folder.file_name()?)
                    .join(file.strip_prefix(folder).ok()?),
            )
        };
        self.crates
            .values()
            .find_map(its)
            .unwrap_or_else(|| file.to_owned())
    }

    fn file(&mut self, file: &Path, folder: &Path, name: ModuleName) -> Result<(), Trouble> {
        let text =
            fs::read_to_string(file).map_err(|error| format!("{}: {error}", file.display()))?;
        let parsed =
            syn::parse_file(&text).map_err(|error| format!("{}: {error}", file.display()))?;
        self.items(parsed.items, file, folder, name)
    }

    fn items(
        &mut self,
        items: Vec<Item>,
        file: &Path,
        folder: &Path,
        name: ModuleName,
    ) -> Result<(), Trouble> {
        let mut module = Module::default();
        let shown = self.shown(file);
        let found = |ident: &syn::Ident, attrs: &[Attribute], body| Found {
            module: name.clone(),
            name: ident.to_string(),
            home: shown_by(&name[0]),
            file: shown.clone(),
            docs: docs(attrs),
            is_quiet: !derives_debug(attrs),
            parameters: Vec::new(),
            body,
        };
        for item in items {
            match item {
                // What the tool itself has written isn't there yet the first time, and it may be out of date.
                Item::Mod(inner) if inner.ident == "generated" => {}
                Item::Mod(inner) if !is_for_tests(&inner.attrs) => {
                    let mut its_name = name.clone();
                    its_name.push(inner.ident.to_string());
                    if is_public(&inner.vis) {
                        self.open.insert(its_name.clone());
                    }
                    let its_folder = folder.join(inner.ident.to_string());
                    if let Some((_, items)) = inner.content {
                        self.items(items, file, &its_folder, its_name)?;
                        continue;
                    }
                    let beside = folder.join(format!("{}.rs", inner.ident));
                    let inside = its_folder.join("mod.rs");
                    let its_file = if beside.exists() { beside } else { inside };
                    self.file(&its_file, &its_folder, its_name)?;
                }
                Item::Struct(it) => {
                    let is_generic = !it.generics.params.is_empty();
                    let parameters = open_types(&it.generics);
                    let mut of = found(&it.ident, &it.attrs, Body::Struct(it.fields, is_generic));
                    of.parameters = parameters;
                    module.add(of);
                }
                Item::Enum(it) => {
                    let parameters = open_types(&it.generics);
                    let variants = it.variants.into_iter().collect();
                    let mut of = found(&it.ident, &it.attrs, Body::Enum(variants));
                    of.parameters = parameters;
                    module.add(of);
                }
                Item::Type(it) => {
                    let of = found(&it.ident, &it.attrs, Body::Alias(it.ty));
                    module.add(of);
                }
                Item::Use(it) => {
                    let before: BTreeSet<String> = module.imports.keys().cloned().collect();
                    bring_in(&it.tree, &mut Vec::new(), &mut module);
                    if matches!(it.vis, Visibility::Inherited) {
                        let new = module.imports.keys().filter(|name| !before.contains(*name));
                        module.private.extend(new.cloned());
                    }
                }
                Item::Macro(it) if it.ident.is_none() => {
                    if let Ok(id) = syn::parse2::<MadeId>(it.mac.tokens.clone()) {
                        let of = found(&id.name, &id.attrs, Body::Id);
                        module.add(of);
                    } else if let Ok(words) = syn::parse2::<OpenWords>(it.mac.tokens.clone()) {
                        let mut of = found(&words.name, &words.attrs, Body::Enum(words.variants));
                        of.is_quiet = false;
                        module.add(of);
                    } else if it.mac.path.is_ident("codes") && name[0] == "phone_recovery" {
                        let words = it.mac.parse_body_with(open_words);
                        let words = words
                            .map_err(|error| format!("{}: the codes: {error}", file.display()))?;
                        let mut of = found(&quoted("Code"), &[], Body::Enum(words));
                        of.docs = "The word with which a vault refuses.".to_owned();
                        of.is_quiet = false;
                        module.add(of);
                    } else if it.mac.path.is_ident("signs") {
                        // The signs of a chat's rows, by their names alone.
                        let names = it.mac.parse_body_with(
                            syn::punctuated::Punctuated::<syn::Ident, syn::Token![,]>::parse_terminated,
                        );
                        let names = names
                            .map_err(|error| format!("{}: the signs: {error}", file.display()))?;
                        let variants = names.into_iter().map(word).collect();
                        let mut of = found(&quoted("Sign"), &[], Body::Enum(variants));
                        of.docs = "What stands before a call or a line in the chat.".to_owned();
                        of.is_quiet = false;
                        module.add(of);
                    } else if it.mac.path.is_ident("features") && name == ["phone_all"] {
                        let list = syn::parse2::<FeatureList>(it.mac.tokens)
                            .map_err(|error| format!("{}: the list: {error}", file.display()))?;
                        self.list
                            .extend(list.0.into_iter().map(|(its, feature)| Line {
                                module: name.clone(),
                                name: its,
                                feature,
                            }));
                    } else if it.mac.path.is_ident("table") && name[0] == "phone_changes" {
                        // The table of taps in phone-changes. Its macro makes two types of it: one with what a tap holds, and
                        // one with the names alone.
                        let table = syn::parse2::<Table>(it.mac.tokens)
                            .map_err(|error| format!("{}: the table: {error}", file.display()))?;
                        for of in table.types(&name, &shown) {
                            module.add(of);
                        }
                    }
                }
                Item::Impl(it) if !is_for_tests(&it.attrs) => {
                    let syn::Type::Path(of) = &*it.self_ty else {
                        continue;
                    };
                    let of = names(&of.path);
                    let its_trait = it
                        .trait_
                        .as_ref()
                        .and_then(|(_, path, _)| names(path).pop());
                    match (its_trait.as_deref(), of.as_slice()) {
                        (Some("Keyed"), [row]) => {
                            let key = row_key(&it)
                                .ok_or_else(|| format!("the key of {row} has no type"))?;
                            module.keys.insert(row.clone(), key);
                        }
                        (Some("Feature"), [feature]) => {
                            let types = it.items.iter().filter_map(|item| match item {
                                syn::ImplItem::Type(ty) => {
                                    Some((ty.ident.to_string(), ty.ty.clone()))
                                }
                                _ => None,
                            });
                            module.features.insert(feature.clone(), types.collect());
                        }
                        (None | Some("From"), _) => module.impls.push((of, it)),
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        self.modules.insert(name, module);
        Ok(())
    }

    /// The type that this path means in this module. `None` when it's none of our crates' types.
    pub fn find(&self, module: &[String], path: &[String]) -> Option<&Found> {
        self.follow(module, path, 0)
    }

    fn follow(&self, module: &[String], path: &[String], depth: usize) -> Option<&Found> {
        // Names that lead to each other in a circle don't compile, so this is only for mistakes in here.
        if depth > 20 {
            return None;
        }
        let (first, rest) = path.split_first()?;
        let at = |module: &[String]| self.follow(module, rest, depth + 1);
        match first.as_str() {
            "crate" => return at(&module[..1]),
            "self" => return at(module),
            "super" => return at(&module[..module.len() - 1]),
            _ => {}
        }
        let here = self.modules.get(module)?;
        if rest.is_empty()
            && let Some(found) = here.types.get(first)
        {
            return Some(found);
        }
        let mut inner = module.to_vec();
        inner.push(first.clone());
        if self.modules.contains_key(&inner) {
            return self.follow(&inner, rest, depth + 1);
        }
        if let Some(import) = here.imports.get(first) {
            let whole: Vec<String> = import.iter().chain(rest).cloned().collect();
            // `use phone_x;` brings in the name of a crate, which leads to itself.
            if whole != path {
                return self.follow(module, &whole, depth + 1);
            }
        }
        let its_crate = std::slice::from_ref(first);
        if !rest.is_empty() && self.modules.contains_key(its_crate) {
            return self.follow(its_crate, rest, depth + 1);
        }
        here.globs.iter().find_map(|glob| {
            let its_module = self.modules.get(&[module, glob].concat());
            if its_module.is_some_and(|its| its.private.contains(first)) {
                return None;
            }
            let whole: Vec<String> = glob.iter().chain(path).cloned().collect();
            self.follow(module, &whole, depth + 1)
        })
    }

    /// The place of a type among those of its module.
    pub fn position(&self, module: &ModuleName, name: &str) -> usize {
        let order = self
            .modules
            .get(module)
            .map(|module| module.order.as_slice());
        order
            .and_then(|order| order.iter().position(|its| its == name))
            .unwrap_or_default()
    }

    /// How rows of this type are known.
    pub fn key(&self, row: &Found) -> Option<&RowKey> {
        self.modules.get(&row.module)?.keys.get(&row.name)
    }

    /// Under which name everybody can use it. `None` when nobody outside its crate can.
    pub fn public_path(&self, found: &Found) -> Option<String> {
        let its_crate = &found.home;
        if let Some(name) = self.name_in(its_crate, found) {
            return Some(format!("{its_crate}::{name}"));
        }
        let mut modules = (2..=found.module.len()).map(|end| &found.module[..end]);
        let is_open = modules.all(|module| self.open.contains(module));
        // A public module can show the contents of a private child without exporting that child.
        if !is_open {
            for end in 2..found.module.len() {
                let module = &found.module[..end];
                if !self.open.contains(module) {
                    break;
                }
                if let Some(name) = self.name_in_module(module, found) {
                    return Some(format!("{}::{name}", module.join("::")));
                }
            }
        }
        if let Some((_, facade)) = REEXPORTED_BY.iter().find(|(of, _)| *of == found.module[0]) {
            let path = [&found.module[1..], std::slice::from_ref(&found.name)].concat();
            return self
                .find(&[facade.to_string()], &path)
                .filter(|other| other.module == found.module && other.name == found.name && is_open)
                .map(|_| format!("{facade}::{}", path.join("::")));
        }
        is_open.then(|| format!("{}::{}", found.module.join("::"), found.name))
    }

    /// The name that this crate shows a type under.
    pub fn name_in(&self, its_crate: &str, found: &Found) -> Option<String> {
        self.name_in_module(&[its_crate.to_owned()], found)
    }

    fn name_in_module(&self, path: &[String], found: &Found) -> Option<String> {
        let root = self.modules.get(path)?;
        let is_it = |name: &&String| {
            self.find(path, &[(*name).clone()])
                .is_some_and(|other| other.module == found.module && other.name == found.name)
        };
        // The name that it has at home goes before all others.
        if is_it(&&found.name) {
            return Some(found.name.clone());
        }
        let mut all = vec![root];
        for glob in &root.globs {
            let module = [path, glob].concat();
            all.extend(self.modules.get(&module));
        }
        all.iter()
            .flat_map(|module| module.types.keys().chain(module.imports.keys()))
            .find(is_it)
            .cloned()
    }
}

fn open_types(generics: &syn::Generics) -> Vec<String> {
    let types = generics.type_params();
    types.map(|ty| ty.ident.to_string()).collect()
}

fn names(path: &RustPath) -> Vec<String> {
    let segments = path.segments.iter();
    segments.map(|segment| segment.ident.to_string()).collect()
}

impl Ways {
    fn add(&mut self, code: &syn::ItemImpl) {
        // For `impl<T: Into<Arc<str>>> From<T>`: whatever becomes a text.
        let is_open = |ty: &syn::Type| {
            let name = match ty {
                syn::Type::Path(ty) => ty.path.get_ident(),
                _ => None,
            };
            (code.generics.type_params()).any(|parameter| Some(&parameter.ident) == name)
        };
        if let Some((_, path, _)) = &code.trait_ {
            if let Some(syn::PathArguments::AngleBracketed(of)) =
                path.segments.last().map(|last| &last.arguments)
                && let Some(syn::GenericArgument::Type(from)) = of.args.first()
                && let Some(text) = from_str(from, is_open(from))
            {
                self.from_text = Some(format!("Self::from({text})"));
            }
            return;
        }
        for item in &code.items {
            let syn::ImplItem::Fn(function) = item else {
                continue;
            };
            if !is_public(&function.vis) {
                continue;
            }
            let (name, inputs) = (function.sig.ident.to_string(), &function.sig.inputs);
            let gives = match &function.sig.output {
                syn::ReturnType::Type(_, ty) => tokens(ty),
                syn::ReturnType::Default => String::new(),
            };
            if let Some(syn::FnArg::Receiver(this)) = inputs.first() {
                if this.mutability.is_none() || this.reference.is_none() {
                    let others = inputs.iter().skip(1).filter_map(|input| match input {
                        syn::FnArg::Typed(input) => Some(tokens(&input.ty)),
                        syn::FnArg::Receiver(_) => None,
                    });
                    let others = others.collect::<Vec<_>>().join(", ");
                    self.shows_text |= name == "as_str" && gives == "& str";
                    self.functions.push(format!("{name}({others})"));
                }
            } else if let [syn::FnArg::Typed(only)] = inputs.iter().collect::<Vec<_>>().as_slice()
                && gives == "Self"
                && let Some(text) = from_str(&only.ty, false)
            {
                let way = Some(format!("Self::{name}({text})"));
                match name.as_str() {
                    "new" if self.from_text.is_none() => self.from_text = way,
                    "for_tests" => self.for_tests = way,
                    _ => {}
                }
            }
        }
    }
}

fn tokens(of: &impl quote::ToTokens) -> String {
    of.to_token_stream().to_string()
}

/// How the text `{}`, a `&str`, becomes a value of this type. `None` when it's no sort of text.
fn from_str(ty: &syn::Type, is_open: bool) -> Option<&'static str> {
    if is_open || matches!(ty, syn::Type::ImplTrait(_)) {
        return Some("{}");
    }
    match tokens(ty).as_str() {
        "& str" => Some("{}"),
        "String" => Some("String::from({})"),
        "Arc < str >" => Some("std::sync::Arc::<str>::from({})"),
        "Box < str >" => Some("Box::<str>::from({})"),
        _ => None,
    }
}

/// `Name: a::Type;` for each feature. A line with a condition is for something that isn't the app, such as the example for its tests.
struct FeatureList(Vec<(syn::Ident, Vec<String>)>);

impl Parse for FeatureList {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let mut lines = Vec::new();
        while !input.is_empty() {
            let attrs = input.call(Attribute::parse_outer)?;
            let name = input.parse()?;
            input.parse::<syn::Token![:]>()?;
            let feature: RustPath = input.parse()?;
            input.parse::<syn::Token![;]>()?;
            if !attrs.iter().any(|attr| attr.path().is_ident("cfg")) {
                lines.push((name, names(&feature)));
            }
        }
        Ok(Self(lines))
    }
}

/// What a macro for ids is called with: comments and a name.
struct MadeId {
    attrs: Vec<Attribute>,
    name: syn::Ident,
}

impl Parse for MadeId {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        Ok(Self {
            attrs: input.call(Attribute::parse_outer)?,
            name: input.parse()?,
        })
    }
}

/// Words that a service may add to: `Name { Known => "word", .. }`. The macro in phone-wire puts `Other` behind them.
struct OpenWords {
    attrs: Vec<Attribute>,
    name: syn::Ident,
    variants: Vec<syn::Variant>,
}

impl Parse for OpenWords {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let attrs = input.call(Attribute::parse_outer)?;
        let name = input.parse()?;
        let inside;
        syn::braced!(inside in input);
        Ok(Self {
            attrs,
            name,
            variants: open_words(&inside)?,
        })
    }
}

/// `Known => "word", ..`, and `Other` behind them.
fn open_words(from: ParseStream<'_>) -> syn::Result<Vec<syn::Variant>> {
    let mut variants = Vec::new();
    while !from.is_empty() {
        let attrs = from.call(Attribute::parse_outer)?;
        let ident = from.parse()?;
        from.parse::<syn::Token![=>]>()?;
        from.parse::<syn::LitStr>()?;
        from.parse::<Option<syn::Token![,]>>()?;
        variants.push(syn::Variant {
            attrs,
            ident,
            fields: Fields::Unit,
            discriminant: None,
        });
    }
    variants.push(syn::parse_str(
        "/// A word that this app doesn't know, as it came.
        Other(String)",
    )?);
    Ok(variants)
}

fn quoted(name: &str) -> syn::Ident {
    syn::Ident::new(name, proc_macro2::Span::call_site())
}

/// A variant that holds nothing.
fn word(ident: syn::Ident) -> syn::Variant {
    syn::Variant {
        attrs: Vec::new(),
        ident,
        fields: Fields::Unit,
        discriminant: None,
    }
}

struct Table(Vec<syn::Variant>);

impl Parse for Table {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let mut lines = Vec::new();
        while !input.is_empty() {
            let attrs = input.call(Attribute::parse_outer)?;
            let ident = input.parse()?;
            let fields = Fields::Unnamed(input.parse()?);
            input.parse::<syn::Token![=]>()?;
            input.parse::<syn::Expr>()?;
            input.parse::<syn::Token![;]>()?;
            lines.push(syn::Variant {
                attrs,
                ident,
                fields,
                discriminant: None,
            });
        }
        Ok(Self(lines))
    }
}

impl Table {
    fn types(self, module: &ModuleName, file: &Path) -> [Found; 2] {
        let found = |name: &str, docs: &str, is_quiet, variants| Found {
            module: module.clone(),
            name: name.to_owned(),
            home: module[0].clone(),
            file: file.to_owned(),
            docs: docs.to_owned(),
            is_quiet,
            parameters: Vec::new(),
            body: Body::Enum(variants),
        };
        let names = self.0.iter().cloned().map(|mut line| {
            line.fields = Fields::Unit;
            line
        });
        [
            found(
                "Kind",
                "A kind of tap, without what it holds.",
                false,
                names.collect(),
            ),
            found("Tap", "What the person has tapped.", true, self.0),
        ]
    }
}

fn shown_by(its_crate: &str) -> String {
    let other = SHOWN_BY.iter().find(|(of, _)| *of == its_crate);
    other.map_or(its_crate, |(_, shown_by)| shown_by).to_owned()
}

fn row_key(of: &syn::ItemImpl) -> Option<RowKey> {
    let ty = of.items.iter().find_map(|item| match item {
        syn::ImplItem::Type(ty) if ty.ident == "Key" => Some(ty.ty.clone()),
        _ => None,
    })?;
    let body = of.items.iter().find_map(|item| match item {
        syn::ImplItem::Fn(key) if key.sig.ident == "key" => key.block.stmts.first().cloned(),
        _ => None,
    })?;
    let way = match body {
        syn::Stmt::Expr(body, None) => member_of_self(body),
        _ => None,
    };
    Some(RowKey { way, ty })
}

/// The way to a member of `self`, or to a member of a member.
fn member_of_self(mut at: syn::Expr) -> Option<Vec<String>> {
    let mut way = Vec::new();
    loop {
        at = match at {
            syn::Expr::Reference(of) => *of.expr,
            syn::Expr::MethodCall(call) if call.method == "clone" => *call.receiver,
            syn::Expr::Field(field) => {
                way.insert(
                    0,
                    match field.member {
                        syn::Member::Named(name) => name.to_string(),
                        syn::Member::Unnamed(place) => place.index.to_string(),
                    },
                );
                *field.base
            }
            syn::Expr::Path(path) if path.path.is_ident("self") => return Some(way),
            _ => return None,
        };
    }
}

fn bring_in(tree: &UseTree, before: &mut Vec<String>, module: &mut Module) {
    match tree {
        UseTree::Path(path) => {
            before.push(path.ident.to_string());
            bring_in(&path.tree, before, module);
            before.pop();
        }
        UseTree::Name(name) => {
            let name = name.ident.to_string();
            let (known_as, way) = if name == "self" {
                (before.last().cloned().unwrap_or_default(), before.clone())
            } else {
                let mut way = before.clone();
                way.push(name.clone());
                (name, way)
            };
            module.imports.insert(known_as, way);
        }
        UseTree::Rename(rename) => {
            let mut way = before.clone();
            way.push(rename.ident.to_string());
            module.imports.insert(rename.rename.to_string(), way);
        }
        UseTree::Glob(_) => module.globs.push(before.clone()),
        UseTree::Group(group) => {
            for tree in &group.items {
                bring_in(tree, before, module);
            }
        }
    }
}

fn is_for_tests(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path().is_ident("cfg")
            && attr
                .parse_args::<syn::Ident>()
                .is_ok_and(|what| what == "test")
    })
}

fn derives_debug(attrs: &[Attribute]) -> bool {
    let mut derives = false;
    for attr in attrs.iter().filter(|attr| attr.path().is_ident("derive")) {
        let _ = attr.parse_nested_meta(|meta| {
            derives |= meta.path.is_ident("Debug");
            Ok(())
        });
    }
    derives
}

/// The comment in front of something, one line below the other.
pub fn docs(attrs: &[Attribute]) -> String {
    let mut lines = Vec::new();
    for attr in attrs.iter().filter(|attr| attr.path().is_ident("doc")) {
        if let syn::Meta::NameValue(doc) = &attr.meta
            && let syn::Expr::Lit(text) = &doc.value
            && let syn::Lit::Str(text) = &text.lit
        {
            let text = text.value();
            // An empty line begins a paragraph.
            for line in text.lines().chain(text.is_empty().then_some("")) {
                lines.push(line.strip_prefix(' ').unwrap_or(line).to_owned());
            }
        }
    }
    lines.join("\n").trim().to_owned()
}

/// Whether other crates can see a member.
pub fn is_public(visibility: &Visibility) -> bool {
    matches!(visibility, Visibility::Public(_))
}
