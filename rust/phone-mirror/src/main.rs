//! Writes everything between Rust and Kotlin from the types of `phone-core` and `phone-all`. No part of the app: `scripts/mirror.sh` runs it, and what it
//! writes is in the repository.

mod choices;
mod crates;
mod docs;
mod kotlin_bytes;
mod kotlin_pages;
mod kotlin_types;
mod model;
mod rust_side;
mod schema;
mod source;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crates::{Crates, dependencies_of_bytes};
use model::Model;
use source::Sources;

/// The first line of each file. `{from}` is what it was made from.
const MADE_BY: &str = "// Made by rust/phone-mirror from {from}. To change it, change the type there and run scripts/mirror.sh.\n";

/// What is wrong, for whoever has changed a type. It names the type.
type Trouble = String;

/// Writes one file below the folder of the repository.
fn write(root: &Path, name: &str, text: &str) -> Result<(), Trouble> {
    // The crate that gets the code can't call itself by its name.
    let text = if name.ends_with(".rs") {
        text.replace("phone_bytes::", "crate::")
    } else {
        text.to_owned()
    };
    let file = root.join(name);
    let folder = file.parent().unwrap_or(root);
    fs::create_dir_all(folder)
        .and_then(|()| fs::write(&file, text))
        .map_err(|error| format!("{}: {error}", file.display()))
}

fn run() -> Result<(), Trouble> {
    let mut arguments = std::env::args().skip(1).map(PathBuf::from);
    let (Some(from), Some(to)) = (arguments.next(), arguments.next()) else {
        return Err(
            "phone-mirror <the folder with all crates> <the folder of a repository to write into>"
                .to_owned(),
        );
    };
    let crates = Crates::find(&from)?;
    let model = Model::new(Sources::read(&from, &crates)?, &crates)?;
    kotlin_types::are_free(&model)?;
    let for_tests = "bridge/src/generatedTest/kotlin/io/cortexkit/alfonso/bridge/bytes";
    let (down, up) = (
        model.reached_from(&model.down),
        model.reached_from(&model.up),
    );
    let only_up = &up - &down;
    if let Some(id) = down
        .iter()
        .find(|id| model.types[**id].has_fewer_variants())
    {
        return Err(format!(
            "{} goes down to Kotlin, so all of its variants have to cross",
            model.types[*id].path
        ));
    }

    write(&to, "rust/phone-flat/bridge.fbs", &model.schema()?)?;
    let rust = "rust/phone-bytes/src/generated";
    write(
        &to,
        &format!("{rust}/write.rs"),
        &rust_side::writers(&model, &down, "the types that go down", ""),
    )?;
    write(
        &to,
        &format!("{rust}/read.rs"),
        &rust_side::readers(&model, &up, "the types that come up")?,
    )?;
    write(
        &to,
        &format!("{rust}/write_up.rs"),
        &rust_side::writers(
            &model,
            &only_up,
            "the types that only come up, for tests",
            "use crate::generated::write::*;\n",
        ),
    )?;
    write(
        &to,
        &format!("{rust}/examples.rs"),
        &rust_side::examples(&model),
    )?;

    let kotlin = "bridge/src/generated/kotlin/io/cortexkit/alfonso/bridge";
    for (name, text) in kotlin_types::files(&model) {
        write(&to, &format!("{kotlin}/{name}"), &text)?;
    }
    let pages = kotlin_pages::pages(&model)?;
    write(&to, &format!("{kotlin}/Pages.kt"), &pages)?;
    // The bridge also reads a stored file by itself and peeks at the view of a batch.
    let mut down_roots = model.down.clone();
    down_roots.extend(down.iter().copied().filter(|&id| {
        matches!(
            model.types[id].path.as_str(),
            "phone_documents::Stored" | "phone_core::View"
        )
    }));
    let bytes = format!("{kotlin}/bytes");
    for (ids, roots, class, suffix, folder, from, writes) in [
        (
            &down,
            &down_roots,
            "DownReader",
            "Reader",
            bytes.as_str(),
            "the types that go down",
            false,
        ),
        (
            &up,
            &model.up,
            "UpWriter",
            "Writer",
            bytes.as_str(),
            "the types that come up",
            true,
        ),
        (
            &up,
            &model.up,
            "UpReader",
            "UpReader",
            for_tests,
            "the types that come up, for tests",
            false,
        ),
        (
            &down,
            &down_roots,
            "DownWriter",
            "DownWriter",
            for_tests,
            "the types that go down, for tests",
            true,
        ),
    ] {
        for (name, text) in kotlin_bytes::codecs(&model, ids, roots, class, suffix, from, writes)? {
            write(&to, &format!("{folder}/{name}"), &text)?;
        }
    }
    // The generated code names the types by their crates, so phone-bytes has to have exactly these.
    let used = (model.types.iter()).filter_map(|ty| ty.path.split("::").next());
    let used = used.filter(|its| crates.all.contains_key(*its) && *its != "phone_bytes");
    let used = used.map(Into::into).collect();
    let (manifest, lock) = dependencies_of_bytes(&from, &crates, &used)?;
    write(&to, "rust/phone-bytes/Cargo.toml", &manifest)?;
    write(&to, "rust/Cargo.lock", &lock)?;
    for note in &model.notes {
        println!("  {note}");
    }
    let can = model.can_be_made();
    for (id, ty) in model.types.iter().enumerate() {
        if !can.contains(&id) {
            println!(
                "  the tests can't make a {}: with `pub fn for_tests` in its crate they could",
                ty.path
            );
        }
    }
    println!(
        "{} types, {} of them go down and {} come up",
        model.types.len(),
        down.len(),
        up.len()
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(trouble) => {
            eprintln!("phone-mirror: {trouble}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Shape, Ty};

    #[test]
    fn phone_leaving_actions_and_facts_cross_with_their_numbers() -> Result<(), Trouble> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let crates = Crates::find(root)?;
        let model = Model::new(Sources::read(root, &crates)?, &crates)?;
        let ty = |name| &model.types[model.with_path(name).expect("crossing type")];
        let variant = |ty: &'static str, name| {
            let Shape::Variants(variants) = &ty_of(&model, ty).shape else {
                panic!("expected data variants in {ty}");
            };
            variants
                .iter()
                .find(|variant| variant.name == name)
                .expect("crossing variant")
        };
        let review = Ty::Whole("u64");
        for (of, name) in [
            ("phone_core::Kind", "RemovePhone"),
            ("phone_core::OnLeaving", "Anyway"),
        ] {
            let members = &variant(of, name).members;
            assert_eq!(members.len(), 1);
            assert_eq!((&*members[0].name, &members[0].ty), ("review", &review));
        }
        for name in ["Leave", "Unpair"] {
            assert_eq!(
                variant("phone_core::Kind", name).members[0].ty,
                Ty::Named(model.with_path("phone_core::OnLeaving").unwrap())
            );
        }
        for name in ["Ask", "Yes", "Keep"] {
            assert!(variant("phone_core::OnLeaving", name).members.is_empty());
        }
        let checked = &variant("phone_core::LeavingStep", "Reviewed").members;
        assert_eq!(
            checked
                .iter()
                .map(|member| (&*member.name, &member.ty))
                .collect::<Vec<_>>(),
            [("review", &review), ("warned", &Ty::Bool)]
        );
        let Shape::Struct(facts) = &ty("phone_core::LeavingFacts").shape else {
            panic!("expected leaving facts");
        };
        assert_eq!(
            facts
                .iter()
                .find(|member| member.name == "anyway")
                .unwrap()
                .ty,
            Ty::Maybe(Box::new(review))
        );
        Ok(())
    }

    fn ty_of<'a>(model: &'a Model, name: &str) -> &'a model::TypeDef {
        &model.types[model.with_path(name).expect("crossing type")]
    }
}
