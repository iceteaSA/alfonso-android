//! Writes the types that a screen sees: one Kotlin type for each type of Rust, with its name and its comment.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use crate::choices;
use crate::docs;
use crate::model::{Id, List, Member, Model, Shape, Ty, TypeDef, Variant, camel};

pub const PACKAGE: &str = "io.cortexkit.alfonso.bridge";
/// The longest line.
pub const WIDTH: usize = 120;

/// What was written by hand in Kotlin, because it stands for something that Rust has built in.
const BY_HAND: &[&str] = &[
    "FeaturePage",
    "Page",
    "Pages",
    "Rows",
    "Allowed",
    "Bytes",
    "Change",
    "Keyed",
    "ListChange",
    "Rgb",
];

/// Names of Kotlin that the generated code uses. A type of ours with one of them keeps it, and everywhere but in its own package it
/// stands with its whole name.
const OF_KOTLIN: &[&str] = &[
    "Boolean", "Double", "Float", "List", "Long", "Map", "Pair", "Set", "String",
];

/// Where a type is written, which decides what its name means there.
pub struct Scope<'a> {
    pub package: Option<&'static str>,
    /// Names that mean something else here: the variants of the type around it.
    pub taken: BTreeSet<&'a str>,
    pub imports: BTreeSet<String>,
}

impl<'a> Scope<'a> {
    pub fn new(package: Option<&'static str>) -> Self {
        Self {
            package,
            taken: BTreeSet::new(),
            imports: BTreeSet::new(),
        }
    }

    fn by_hand(&mut self, name: &str) -> String {
        if self.taken.contains(name) {
            return format!("{PACKAGE}.{name}");
        }
        if self.package.is_some() {
            self.imports.insert(format!("{PACKAGE}.{name}"));
        }
        name.to_owned()
    }

    /// A type of Kotlin itself, also where a variant or one of our types is called the same.
    fn kotlins(&self, model: &Model, name: &str) -> String {
        let is_ours = |ty: &TypeDef| ty.package == self.package && ty.kotlin == name;
        let end = format!(".{name}");
        let is_unclear = self.taken.contains(name)
            || model.types.iter().any(is_ours)
            || self.imports.iter().any(|import| import.ends_with(&end));
        match name {
            _ if !is_unclear => name.to_owned(),
            "List" | "Map" | "Set" => format!("kotlin.collections.{name}"),
            _ => format!("kotlin.{name}"),
        }
    }

    /// The name of a type, and an import if it needs one.
    pub fn name(&mut self, model: &Model, id: Id) -> String {
        let ty = &model.types[id];
        let full = full_name(ty);
        let is_here = ty.package == self.package;
        // The same name in this package goes before one from another, and two imports can't have the same one.
        let is_unclear = |name: &str| {
            self.taken.contains(name)
                || !is_here && OF_KOTLIN.contains(&name)
                || !is_here
                    && (model
                        .types
                        .iter()
                        .any(|other| other.package == self.package && other.kotlin == name)
                        || self
                            .imports
                            .iter()
                            .any(|import| *import != full && import.ends_with(&format!(".{name}"))))
        };
        if is_unclear(&ty.kotlin) {
            return full;
        }
        if !is_here {
            self.imports.insert(full);
        }
        ty.kotlin.clone()
    }

    pub fn ty(&mut self, model: &Model, ty: &Ty) -> String {
        match ty {
            Ty::Bool => self.kotlins(model, "Boolean"),
            Ty::Whole(_) => self.kotlins(model, "Long"),
            Ty::Fraction => self.kotlins(model, "Double"),
            Ty::SmallFraction => self.kotlins(model, "Float"),
            Ty::Text(_) => self.kotlins(model, "String"),
            Ty::Bytes(_) => self.by_hand("Bytes"),
            Ty::Color => self.by_hand("Rgb"),
            Ty::Named(id) => self.name(model, *id),
            Ty::Maybe(inner) => format!("{}?", self.ty(model, inner)),
            Ty::List(inner, List::InOrder | List::Exactly(_) | List::Fixed) => {
                format!("{}<{}>", self.kotlins(model, "List"), self.ty(model, inner))
            }
            Ty::List(inner, List::Set) => {
                format!("{}<{}>", self.kotlins(model, "Set"), self.ty(model, inner))
            }
            Ty::Pair(first, second) => format!(
                "{}<{}, {}>",
                self.kotlins(model, "Pair"),
                self.ty(model, first),
                self.ty(model, second)
            ),
            Ty::Map(key, value) => format!(
                "{}<{}, {}>",
                self.kotlins(model, "Map"),
                self.ty(model, key),
                self.ty(model, value)
            ),
            Ty::Allowed(why) => format!("{}<{}>", self.by_hand("Allowed"), self.ty(model, why)),
            Ty::Rows(row) => format!("{}<{}>", self.by_hand("ListChange"), self.name(model, *row)),
            Ty::Held(inner) | Ty::CrossesAs(_, inner) => self.ty(model, inner),
        }
    }
}

pub fn package_name(package: Option<&str>) -> String {
    package.map_or_else(
        || PACKAGE.to_owned(),
        |package| format!("{PACKAGE}.{package}"),
    )
}

pub fn full_name(ty: &TypeDef) -> String {
    format!("{}.{}", package_name(ty.package), ty.kotlin)
}

/// Words that can't be names in Kotlin.
const KEYWORDS: &[&str] = &[
    "as",
    "break",
    "class",
    "continue",
    "do",
    "else",
    "false",
    "for",
    "fun",
    "if",
    "in",
    "is",
    "null",
    "object",
    "package",
    "return",
    "super",
    "this",
    "throw",
    "true",
    "try",
    "typealias",
    "val",
    "var",
    "when",
    "while",
];

pub fn member_name(member: &Member) -> String {
    let name = camel(&member.name);
    if KEYWORDS.contains(&name.as_str()) {
        format!("`{name}`")
    } else {
        name
    }
}

/// `HomeRow` becomes `homeRow`.
pub fn small_first(name: &str) -> String {
    let mut letters = name.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_lowercase().chain(letters).collect()
    })
}

/// What the one member of a wrapper is called.
pub fn wrapped_name(model: &Model, ty: &TypeDef) -> &'static str {
    let Shape::Wrapper(inner) = &ty.shape else {
        return "text";
    };
    match inner.bare() {
        Ty::Text(_) => "text",
        Ty::Named(id) => wrapped_name(model, &model.types[*id]),
        Ty::Bytes(_) => "bytes",
        Ty::List(..) => "list",
        _ => "number",
    }
}

/// The files with all types: the path below the folder of the generated Kotlin, and the text.
pub fn files(model: &Model) -> BTreeMap<String, String> {
    let mut by_file: BTreeMap<(String, Option<&'static str>), Vec<Id>> = BTreeMap::new();
    for (id, ty) in model.types.iter().enumerate().filter(|(_, ty)| !ty.is_twin) {
        by_file
            .entry((ty.file.clone(), ty.package))
            .or_default()
            .push(id);
    }
    let mut files = BTreeMap::new();
    for ((file, package), mut ids) in by_file {
        // As in the Rust file, so that both can be read beside each other.
        ids.sort_by_key(|id| model.position(*id));
        let mut scope = Scope::new(package);
        let mut body = String::new();
        for id in ids {
            write_type(model, id, &mut scope, &mut body);
        }
        let folder = package
            .map(|package| format!("{package}/"))
            .unwrap_or_default();
        let mut text = crate::MADE_BY.replace("{from}", &file);
        let _ = write!(text, "package {}\n\n", package_name(package));
        for import in &scope.imports {
            let _ = writeln!(text, "import {import}");
        }
        if !scope.imports.is_empty() {
            text.push('\n');
        }
        text.push_str(body.trim_start());
        let name = format!("{}{folder}{}.kt", "", file_name(&file));
        assert!(
            files.insert(name.clone(), text).is_none(),
            "two files are called {name}"
        );
    }
    files
}

/// `rust/phone-views/src/home.rs` becomes `ViewsHome`. What stands before the crate's own folder doesn't count, so the file keeps its name when
/// the crate moves into another repository.
fn file_name(file: &str) -> String {
    if file.ends_with("/card-words/src/filed.rs") {
        return "CausesFiled".to_owned();
    }
    let parts: Vec<&str> = file.trim_end_matches(".rs").split('/').collect();
    let source = parts.iter().position(|part| *part == "src");
    let from = source.map_or(0, |at| at.saturating_sub(1));
    let words = parts[from..]
        .iter()
        .filter(|part| !["src", "lib", "mod"].contains(part))
        .flat_map(|part| part.split(['-', '_']))
        .filter(|word| *word != "phone");
    words.map(crate::schema::large).collect()
}

fn is_internal(path: &str) -> bool {
    choices::INTERNAL.contains(&path)
}

/// Kotlin has nothing `internal` in an interface. So a type of which the screens may see only a part is a class.
fn is_class(ty: &TypeDef) -> bool {
    let Shape::Variants(variants) = &ty.shape else {
        return false;
    };
    (variants.iter()).any(|variant| is_internal(&format!("{}::{}", ty.path, variant.name)))
}

/// Behind the types whose `Debug` was written by hand in Rust.
const HIDES: &str =
    "Its text says nothing about what it holds, because that belongs into no record.";

fn write_type<'a>(model: &'a Model, id: Id, scope: &mut Scope<'a>, out: &mut String) {
    let ty = &model.types[id];
    let modifier = if is_internal(&ty.path) {
        "internal "
    } else {
        ""
    };
    let is_given_back = choices::GIVEN_BACK.contains(&ty.path.as_str());
    out.push('\n');
    let docs = if ty.is_quiet {
        format!("{}\n\n{HIDES}", ty.docs)
    } else {
        ty.docs.clone()
    };
    docs::write(model, id, &ty.module, &docs, "", out);
    match &ty.shape {
        Shape::Wrapper(_) | Shape::Leaf(_) => {
            let inner = match &ty.shape {
                Shape::Wrapper(inner) => scope.ty(model, inner),
                _ => "String".to_owned(),
            };
            let _ = write!(
                out,
                "@JvmInline\n{modifier}value class {}{}(val {}: {inner})",
                ty.kotlin,
                if is_given_back {
                    " internal constructor"
                } else {
                    ""
                },
                wrapped_name(model, ty)
            );
            if ty.is_quiet {
                let _ = write!(
                    out,
                    " {{\n    override fun toString() = \"{}(..)\"\n}}",
                    ty.kotlin
                );
            }
            out.push('\n');
        }
        Shape::Words(variants) => {
            let _ = write!(out, "{modifier}enum class {} {{", ty.kotlin);
            let names: Vec<&str> = variants
                .iter()
                .map(|variant| variant.name.as_str())
                .collect();
            let on_one_line = format!(" {} }}\n", names.join(", "));
            if variants.iter().all(|variant| variant.docs.is_empty())
                && ty.kotlin.len() + on_one_line.len() < WIDTH - 30
            {
                out.push_str(&on_one_line);
                return;
            }
            out.push('\n');
            for (place, variant) in variants.iter().enumerate() {
                if place > 0 && !variant.docs.is_empty() {
                    out.push('\n');
                }
                docs::write(model, id, &variant.docs_in, &variant.docs, "    ", out);
                let _ = writeln!(out, "    {},", variant.name);
            }
            out.push_str("}\n");
        }
        Shape::Struct(members) => {
            let mut inside = Vec::new();
            let mut parents = Vec::new();
            let mut overridden = None;
            if let Some((way, key)) = &ty.key {
                parents.push(scope.by_hand("Keyed"));
                if way == "key" {
                    overridden = Some("key");
                } else {
                    inside.push(format!(
                        "override val key: {} get() = {way}",
                        scope.ty(model, key)
                    ));
                }
            }
            if ty.is_quiet {
                inside.push(format!("override fun toString() = \"{}(..)\"", ty.kotlin));
            }
            write_class(
                model,
                id,
                scope,
                out,
                &Class {
                    head: if is_given_back {
                        // With the annotation, `copy` can be called by nobody who can't call the constructor.
                        format!(
                            "@ConsistentCopyVisibility\ndata class {} internal constructor",
                            ty.kotlin
                        )
                    } else {
                        format!("{modifier}data class {}", ty.kotlin)
                    },
                    members,
                    parents,
                    inside,
                    overridden,
                    indent: "",
                },
            );
        }
        Shape::Variants(variants) => {
            let parent = match &ty.key {
                Some(_) => format!(" : {}", scope.by_hand("Keyed")),
                None => String::new(),
            };
            let _ = writeln!(
                out,
                "{modifier}sealed {} {}{parent} {{",
                if is_class(ty) { "class" } else { "interface" },
                ty.kotlin
            );
            scope.taken = variants
                .iter()
                .map(|variant| variant.name.as_str())
                .collect();
            if let Some((way, key)) = &ty.key {
                let _ = writeln!(
                    out,
                    "    override val key: {} get() = {way}\n",
                    scope.ty(model, key)
                );
            }
            for (place, variant) in variants.iter().enumerate() {
                write_variant(model, id, scope, out, variant, place == 0);
            }
            scope.taken.clear();
            out.push_str("}\n");
        }
    }
}

fn write_variant<'a>(
    model: &'a Model,
    id: Id,
    scope: &mut Scope<'a>,
    out: &mut String,
    variant: &Variant,
    is_first: bool,
) {
    let ty = &model.types[id];
    if !is_first && !variant.docs.is_empty() {
        out.push('\n');
    }
    docs::write(model, id, &variant.docs_in, &variant.docs, "    ", out);
    let modifier = if is_internal(&format!("{}::{}", ty.path, variant.name)) {
        "internal "
    } else {
        ""
    };
    let end = if is_class(ty) { "()" } else { "" };
    let parents = vec![format!("{}{end}", scope.name(model, id))];
    if variant.members.is_empty() {
        let _ = writeln!(
            out,
            "    {modifier}data object {} : {}",
            variant.name, parents[0]
        );
        return;
    }
    let mut inside = Vec::new();
    if ty.is_quiet {
        inside.push(format!(
            "override fun toString() = \"{}(..)\"",
            variant.name
        ));
    }
    let head = format!("{modifier}data class {}", variant.name);
    write_class(
        model,
        id,
        scope,
        out,
        &Class {
            head,
            members: &variant.members,
            parents,
            inside,
            overridden: None,
            indent: "    ",
        },
    );
}

struct Class<'a> {
    head: String,
    members: &'a [Member],
    parents: Vec<String>,
    /// What stands between the braces.
    inside: Vec<String>,
    /// The member that the parent asks for.
    overridden: Option<&'static str>,
    indent: &'static str,
}

fn write_class<'a>(
    model: &'a Model,
    id: Id,
    scope: &mut Scope<'a>,
    out: &mut String,
    class: &Class<'_>,
) {
    let Class {
        head,
        members,
        parents,
        inside,
        overridden,
        indent,
    } = class;
    let mut end = String::new();
    if !parents.is_empty() {
        let _ = write!(end, " : {}", parents.join(", "));
    }
    if inside.is_empty() {
        end.push('\n');
    } else {
        let _ = write!(
            end,
            " {{\n{indent}    {}\n{indent}}}\n",
            inside.join(&format!("\n\n{indent}    "))
        );
    }
    let lines: Vec<String> = (members.iter())
        .map(|member| {
            let modifier = if *overridden == Some(member.name.as_str()) {
                "override "
            } else {
                ""
            };
            format!(
                "{modifier}val {}: {}",
                member_name(member),
                scope.ty(model, &member.ty)
            )
        })
        .collect();
    let on_one_line = format!("{indent}{head}({})", lines.join(", "));
    let has_docs = members.iter().any(|member| !member.docs.is_empty());
    if !has_docs && on_one_line.len() + end.lines().next().map_or(0, str::len) <= WIDTH {
        let _ = write!(out, "{on_one_line}{end}");
        return;
    }
    let _ = writeln!(out, "{indent}{head}(");
    for (member, line) in members.iter().zip(lines) {
        docs::write(
            model,
            id,
            &model.types[id].module,
            &member.docs,
            &format!("{indent}    "),
            out,
        );
        let _ = writeln!(out, "{indent}    {line},");
    }
    let _ = write!(out, "{indent}){end}");
}

/// The names that nobody may give to a type in the package of the bridge.
pub fn are_free(model: &Model) -> Result<(), crate::Trouble> {
    let mut names = BTreeSet::new();
    for ty in model.types.iter().filter(|ty| !ty.is_twin) {
        let is_by_hand = ty.package.is_none() && BY_HAND.contains(&ty.kotlin.as_str());
        if is_by_hand || !names.insert(full_name(ty)) {
            return Err(format!(
                "two types would be called {}: give the package or the name a line in the choices",
                full_name(ty)
            ));
        }
    }
    Ok(())
}
