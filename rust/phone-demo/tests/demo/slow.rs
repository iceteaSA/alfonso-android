//! The card of a running worker on a phone on which every thread comes late.

use phone_all as all;
use phone_all::worker::OpenWorker;
use phone_core::phone_details::{WorkKey, WorkKind};
use phone_core::{Kind, OnDetails, OnFeature, Signal, View};
use phone_demo::{Player, World};

use crate::alfonso::NOW;
use crate::app::{App, Dice};

const OPENINGS: usize = 25;

#[derive(Debug, Default)]
struct Count {
    openings: usize,
    /// Pages that keep the place free and have no action yet.
    empty_first: usize,
    /// Openings in which the buttons were there before everything came to rest.
    early: usize,
    missing: Vec<String>,
    missing_after_the_back: usize,
}

fn opens(app: &mut App, open: all::Open) -> u64 {
    let (feature, what) = open.addressed();
    app.command(None, Kind::Feature(OnFeature::Open { feature, what }))
}

fn pages(app: &App, number: u64) -> Vec<(i64, all::worker::WorkerPage)> {
    let pages = app
        .feature_pages
        .iter()
        .filter(|(_, its, _)| *its == number);
    pages
        .map(
            |(at, _, page)| match all::Page::of("worker", page.clone()) {
                Some(all::Page::Worker(page)) => (*at, page),
                _ => panic!("no page of the worker"),
            },
        )
        .collect()
}

fn has_buttons(app: &App, number: u64) -> bool {
    pages(app, number)
        .last()
        .is_some_and(|(_, page)| page.controls.actions.len() == 2)
}

fn run(seed: u64, count: &mut Count) {
    let mut dice = Dice(seed);
    let mut app = App::demo_with_features(Player::new(World::demo(NOW)));
    app.run_until(3_000 + dice.below(60_000) as i64);
    let juniper = app.home_by_name()["Juniper"].fonso.clone();
    let work = WorkKey {
        id: "wi_demo_lower_loop".into(),
        kind: WorkKind::Mason,
    };
    // How often each thread gets its turn is one phone's, and stays so.
    let mut weights = [0; 5];
    for weight in &mut weights {
        *weight = [1, 3, 10, 40][dice.below(4) as usize];
    }
    app.command(None, Kind::Show(View::Details(juniper.clone())));
    opens(
        &mut app,
        all::Open::Shells(all::shells::OpenShells {
            fonso: juniper.clone(),
        }),
    );
    let mut old: Option<u64> = None;
    let open = |app: &mut App| {
        opens(
            app,
            all::Open::Worker(OpenWorker {
                fonso: juniper.clone(),
                work: work.clone(),
            }),
        )
    };
    let card = |app: &mut App, work: Option<WorkKey>| {
        app.command(
            None,
            Kind::OnDetails(juniper.clone(), OnDetails::Card(work)),
        );
    };
    for at in 0..OPENINGS {
        let mut others = Vec::new();
        for other in [
            all::Open::Quotas(all::OpenQuotas { account: None }),
            all::Open::Budgets(()),
        ] {
            if dice.below(4) == 0 {
                others.push(opens(&mut app, other));
            }
        }
        if dice.below(4) == 0 {
            app.command(None, Kind::OnDetails(juniper.clone(), OnDetails::ReadAnew));
        }
        let pauses = |app: &mut App, dice: &mut Dice| {
            let time = [0, 5, 100, 700, 3_000][dice.below(5) as usize];
            if time > 0 {
                let end = app.now() + dice.below(time) as i64 + 1;
                app.stumbles(end, weights, dice);
            }
        };
        // The old page can go before its card or after it, and also after the new page is there.
        let order = dice.below(4);
        if order == 0
            && let Some(old) = old.take()
        {
            app.command(None, Kind::Feature(OnFeature::Close(old)));
            pauses(&mut app, &mut dice);
        }
        if order != 3 {
            card(&mut app, None);
            pauses(&mut app, &mut dice);
        }
        if order == 1
            && let Some(old) = old.take()
        {
            app.command(None, Kind::Feature(OnFeature::Close(old)));
            pauses(&mut app, &mut dice);
        }
        let number = if dice.below(5) == 0 {
            let number = open(&mut app);
            pauses(&mut app, &mut dice);
            card(&mut app, Some(work.clone()));
            number
        } else {
            card(&mut app, Some(work.clone()));
            pauses(&mut app, &mut dice);
            open(&mut app)
        };
        if let Some(old) = old.take() {
            pauses(&mut app, &mut dice);
            app.command(None, Kind::Feature(OnFeature::Close(old)));
        }
        if dice.below(6) == 0 {
            pauses(&mut app, &mut dice);
            app.signal(Signal::Back);
            pauses(&mut app, &mut dice);
            app.signal(Signal::Front(Vec::new()));
        }
        let end = app.now() + 3_000;
        app.stumbles(end, weights, &mut dice);
        count.early += usize::from(has_buttons(&app, number));
        app.run_until(app.now() + 35_000);
        count.openings += 1;
        count.empty_first += usize::from(
            pages(&app, number)
                .iter()
                .any(|(_, page)| page.controls.reserves && page.controls.actions.is_empty()),
        );
        if !has_buttons(&app, number) {
            count.missing.push(format!(
                "seed {seed} opening {at} order {order} number {number} now {}: {:?}\n{:#?}",
                app.now(),
                pages(&app, number),
                app.taken
                    .iter()
                    .rev()
                    .filter(|line| line.contains("Feature"))
                    .take(20)
                    .collect::<Vec<_>>()
            ));
            app.signal(Signal::Back);
            app.run_until(app.now() + 4_000);
            app.signal(Signal::Front(Vec::new()));
            app.run_until(app.now() + 35_000);
            count.missing_after_the_back += usize::from(!has_buttons(&app, number));
        }
        for other in others {
            app.command(None, Kind::Feature(OnFeature::Close(other)));
        }
        old = Some(number);
    }
}

#[test]
fn every_opening_of_a_running_workers_card_gets_its_buttons() {
    let seeds: u64 = std::env::var("N4_SEEDS").map_or(4, |seeds| seeds.parse().expect("a number"));
    let mut count = Count::default();
    for seed in 0..seeds {
        run(seed, &mut count);
    }
    println!(
        "openings {} · empty first {} · early {} · missing {} · still missing after the back {}",
        count.openings,
        count.empty_first,
        count.early,
        count.missing.len(),
        count.missing_after_the_back
    );
    for one in count.missing.iter().take(4) {
        println!("{one}");
    }
    assert!(
        count.missing.is_empty(),
        "{} are missing",
        count.missing.len()
    );
}
