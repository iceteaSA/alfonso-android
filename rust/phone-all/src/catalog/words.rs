//! Prepares the shared words when the facts change, not when a row comes into view.

use std::{collections::HashMap, sync::Arc};

use package_words::{App, CheckBy, Device, Language, Line, Sentence, catalog, install};
use phone_catalog::{ComputerName, Filter, Kind, List, Names, Row, Used, View};
use phone_feature::{ComputerKey, ComputerName as AppName, Facts};
use phone_install::Computer;

use super::{CatalogPage, Made};

/// Words around the package facts, in the same order as the corresponding facts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogWords {
    /// Words around the list.
    pub list: Arc<catalog::PageSays>,
    /// The filters in the order of the catalog's filter control.
    pub filters: Arc<[Sentence]>,
    /// One member per row, in the order of the list.
    pub rows: Arc<[RowWords]>,
    /// Categories with rows, on the unsearched Plugins page.
    pub topics: Arc<[PluginTopic]>,
    /// The open package, if it's known.
    pub package: Option<Arc<catalog::PackageSays>>,
    /// What can be said if the open package isn't known.
    pub missing: Vec<Sentence>,
    /// The requests that aren't over, in the order of the open package's requests.
    pub under_way: Vec<install::UnderWaySays>,
    /// The moving parts of the installation sheet.
    pub install: Option<Arc<install::PageSays>>,
    /// What was disclosed in the review, unchanged by a tick or a new answer about the installation.
    pub review: Option<Arc<install::ReviewSays>>,
    /// The headings and notes of the program or file comparison.
    pub text: Option<Arc<install::TextSays>>,
}

/// The words and the placement of a list row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowWords {
    /// What is shown in the list, or inside a plugin category.
    pub row: catalog::RowSays,
    /// The shorter words under "In use", when the plugin is in use.
    pub in_use: Option<catalog::RowSays>,
    /// The plugin's category, which only helps to find it.
    pub topic: Option<catalog::Category>,
}

/// A category with at least one result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginTopic {
    /// Stable identity for retaining the open category.
    pub category: catalog::Category,
    /// Stable key for saving its scroll position.
    pub code: &'static str,
    /// Localized category heading.
    pub label: Sentence,
    /// Examples in the order in which the person sees the plugins.
    pub examples: Option<Line>,
}

pub(crate) fn with_app<T>(facts: &Facts, make: impl FnOnce(&App<'_>) -> T) -> T {
    make(&App {
        language: facts.language,
        check: facts.check_by,
        device: Device::AndroidPhone,
        computer: &|id| {
            let computer = facts.computers.iter().find(|its| its.key.as_str() == id)?;
            Some(computer.name.name.to_string())
        },
        fonso: &|id| {
            let fonso = facts.fonsos.iter().find(|its| its.id.as_str() == id)?;
            fonso.name.as_deref().map(str::to_owned)
        },
        project: &|id| facts.projects.get(id).map(ToString::to_string),
        workspace: &|_| None,
        provider: &|_| None,
        saved: &|_| None,
    })
}

pub(crate) fn computer(key: &ComputerKey, facts: &Facts) -> Option<Arc<ComputerName>> {
    let computer = facts.computers.iter().find(|its| &its.key == key)?;
    Some(Arc::new(ComputerName {
        key: key.clone(),
        name: computer.name.name.clone(),
        mark: computer.name.mark.clone(),
    }))
}

/// The inputs to words that aren't already on the page.
#[derive(Debug, Default)]
pub(super) struct Inputs {
    language: Option<Language>,
    check: Option<CheckBy>,
    search: String,
    grouped: bool,
    names: Names,
}

fn same<T>(one: &Option<Arc<T>>, two: &Option<Arc<T>>) -> bool {
    match (one, two) {
        (Some(one), Some(two)) => Arc::ptr_eq(one, two),
        (None, None) => true,
        _ => false,
    }
}

impl Inputs {
    pub(super) fn make(
        &mut self,
        made: &Made,
        view: &View,
        facts: &Facts,
        names: &Names,
        computers: &[(ComputerKey, Arc<AppName>)],
        before: Option<&CatalogPage>,
    ) -> Arc<CatalogWords> {
        let lang = facts.language;
        let grouped = view.filter == Filter::Plugins && view.search.trim().is_empty();
        let old = before.filter(|_| self.language == Some(lang));
        let list = &made.list;
        let old_rows = old.filter(|old| {
            self.grouped == grouped
                && old.list.rows.len() == list.rows.len()
                && old
                    .list
                    .rows
                    .iter()
                    .zip(&list.rows)
                    .all(|(a, b)| Arc::ptr_eq(a, b))
        });
        let old_list =
            old.filter(|old| self.search == view.search && same_list_words(&old.list, list));
        let old_names = old.filter(|old| self.names == *names && &*old.computers == computers);
        let old_package = old_names.filter(|old| same(&old.package, &made.package));
        let old_install = old_names
            .filter(|old| self.check == Some(facts.check_by) && same(&old.sheet, &made.sheet));
        let old_review = old_names.filter(|old| match (&old.sheet, &made.sheet) {
            (Some(a), Some(b)) => {
                a.asked == b.asked && a.computer == b.computer && same(&a.review, &b.review)
            }
            (None, None) => true,
            _ => false,
        });
        let old_text = old_install.filter(|old| same(&old.text, &made.text));
        let (rows, topics) = old_rows.map_or_else(
            || rows(list, grouped, lang),
            |old| (old.words.rows.clone(), old.words.topics.clone()),
        );
        let words = with_app(facts, |app| {
            let around = install::Around {
                app,
                computer: &|id| {
                    let (key, name) = computers.iter().find(|(key, _)| key.as_str() == id)?;
                    Some(Arc::new(ComputerName {
                        key: key.clone(),
                        name: name.name.clone(),
                        mark: name.mark.clone(),
                    }))
                },
            };
            CatalogWords {
                list: old_list.map_or_else(
                    || Arc::new(catalog::page(list, view, app)),
                    |old| old.words.list.clone(),
                ),
                filters: old.map_or_else(|| filters(lang), |old| old.words.filters.clone()),
                rows,
                topics,
                package: old_package.map_or_else(
                    || {
                        Some(Arc::new(catalog::package(
                            made.package.as_ref()?.its.as_ref()?,
                            app,
                        )))
                    },
                    |old| old.words.package.clone(),
                ),
                missing: made
                    .package
                    .as_ref()
                    .filter(|one| one.its.is_none())
                    .map_or_else(Vec::new, |_| catalog::missing(&list.public, lang)),
                under_way: old_package.map_or_else(
                    || under_way(made, &around),
                    |old| old.words.under_way.clone(),
                ),
                install: old_install.map_or_else(
                    || {
                        made.sheet
                            .as_ref()
                            .map(|one| Arc::new(install::page(one, &around)))
                    },
                    |old| old.words.install.clone(),
                ),
                review: old_review.map_or_else(
                    || install::review(made.sheet.as_deref()?, &around).map(Arc::new),
                    |old| old.words.review.clone(),
                ),
                text: old_text.map_or_else(
                    || {
                        Some(Arc::new(install::text(
                            made.sheet.as_ref()?.text.as_ref()?,
                            made.text.as_deref(),
                            &around,
                        )))
                    },
                    |old| old.words.text.clone(),
                ),
            }
        });
        self.language = Some(lang);
        self.check = Some(facts.check_by);
        self.search.clone_from(&view.search);
        self.grouped = grouped;
        if self.names != *names {
            self.names.clone_from(names);
        }
        match old.filter(|old| *old.words == words) {
            Some(old) => old.words.clone(),
            None => Arc::new(words),
        }
    }
}

fn same_list_words(a: &List, b: &List) -> bool {
    a.public == b.public
        && a.notes == b.notes
        && a.switch == b.switch
        && a.is_surely_empty == b.is_surely_empty
}

fn filters(lang: Language) -> Arc<[Sentence]> {
    [
        Filter::All,
        Filter::Plugins,
        Filter::Skills,
        Filter::Flows,
        Filter::Personas,
        Filter::MemoryPacks,
        Filter::Abilities,
    ]
    .map(|one| catalog::filter(one, lang))
    .into()
}

fn rows(list: &List, grouped: bool, lang: Language) -> (Arc<[RowWords]>, Arc<[PluginTopic]>) {
    let mut groups = HashMap::<_, Vec<&Row>>::new();
    let rows = list
        .rows
        .iter()
        .map(|row| {
            let topic = (grouped && row.kind == Kind::Plugin).then(|| catalog::Category::of(row));
            if let Some(topic) = topic {
                groups.entry(topic).or_default().push(row);
            }
            let used = matches!(&row.used, Used::By { fonsos, projects, computers, .. }
            if *fonsos > 0 || *projects > 0 || !computers.is_empty());
            RowWords {
                row: catalog::row(
                    row,
                    if topic.is_some() {
                        catalog::Place::Category
                    } else {
                        catalog::Place::List
                    },
                    lang,
                ),
                in_use: (topic.is_some() && used)
                    .then(|| catalog::row(row, catalog::Place::InUse, lang)),
                topic,
            }
        })
        .collect();
    let topics = catalog::Category::ALL
        .into_iter()
        .filter_map(|category| {
            let rows = groups.get(&category)?;
            Some(PluginTopic {
                category,
                code: category.code(),
                label: category.label(lang),
                examples: catalog::examples(rows.iter().copied(), lang),
            })
        })
        .collect();
    (rows, topics)
}

fn under_way(made: &Made, around: &install::Around<'_>) -> Vec<install::UnderWaySays> {
    made.package
        .iter()
        .flat_map(|package| &package.under_way)
        .map(|run| {
            let computer = Computer {
                id: run.asked.computer.clone(),
                name: String::new(),
                shares_its_name: false,
            };
            install::under_way(run, &computer, around)
        })
        .collect()
}
