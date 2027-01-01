use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};

use phone_all::{OnRestore, OpenRestore, Restore, RestorePage};
use phone_feature::world::{Dice, Said, Toy, run};
use phone_feature::{Call, ComputerKey, Facts};
use phone_restore::{READ, TODO_SET, WATCH};
use serde_json::{Value, json};

#[derive(Default)]
struct Computer {
    run: u32,
    finished: bool,
    done: [bool; 2],
    asked_for: BTreeSet<(String, bool)>,
}

impl Computer {
    fn id(&self, slot: usize) -> String {
        format!("run_{}_todo_{slot}", self.run)
    }

    fn status(&self) -> Vec<u8> {
        let run = format!("run_{}", self.run);
        let mut status = json!({"recent": []});
        if !self.finished {
            status["run"] = json!({"run": run, "state": "running", "alive": true});
        }
        if !self.done.iter().all(|done| *done) {
            let rows = [0, 1].map(|slot| {
                json!({
                    "id": self.id(slot), "done": self.done[slot], "code": "switch_on",
                    "group": "settings", "module": "example",
                })
            });
            status["todo"] = json!({"run": run, "rows": rows});
        }
        status.to_string().into_bytes()
    }
}

#[derive(Default)]
struct Seen {
    pages: Cell<usize>,
    sent: Cell<usize>,
    replaced: Cell<usize>,
    finished: Cell<usize>,
    stale: Cell<usize>,
}

struct World<'a> {
    computers: BTreeMap<ComputerKey, Computer>,
    seen: &'a Seen,
}

impl Toy for World<'_> {
    type Feature = Restore;

    fn opens(&mut self, facts: &Facts, dice: &mut Dice) -> Option<OpenRestore> {
        let computer = dice.one_of(&facts.computers)?.key.clone();
        self.computers.entry(computer.clone()).or_default();
        Some(OpenRestore { computer })
    }

    fn does(&mut self, page: &RestorePage, dice: &mut Dice) -> Option<OnRestore> {
        let checklist = page.checklist.as_ref()?;
        let row = dice.one_of(&checklist.rows)?;
        if !row.can_tick {
            return None;
        }
        let run = checklist.run.clone()?;
        let id = row.id.clone()?;
        let done = !row.done?;
        self.computers
            .get_mut(&page.computer)?
            .asked_for
            .insert((id.clone(), done));
        Some(OnRestore::SetDone { run, id, done })
    }

    fn answers(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        assert_eq!(call.operation, READ);
        Said::Body(self.computers.entry(computer.clone()).or_default().status())
    }

    fn frame(&mut self, computer: &ComputerKey, call: &Call) -> Option<Vec<u8>> {
        assert_eq!(call.operation, WATCH);
        Some(self.computers.entry(computer.clone()).or_default().status())
    }

    fn changes(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        assert_eq!(call.operation, TODO_SET);
        let params: Value = serde_json::from_str(&call.params).unwrap();
        let id = params["id"].as_str().unwrap();
        let done = params["done"].as_bool().unwrap();
        let its = self.computers.get_mut(computer).unwrap();
        assert!(its.asked_for.contains(&(id.to_owned(), done)));
        let Some(slot) = (0..2).find(|slot| its.id(*slot) == id) else {
            self.seen.stale.set(self.seen.stale.get() + 1);
            return Said::Refused("run_unknown");
        };
        if its.done == [true; 2] {
            return Said::Refused("todo_not_found");
        }
        its.done[slot] = done;
        self.seen.sent.set(self.seen.sent.get() + 1);
        Said::Body(b"{}".to_vec())
    }

    fn moves(&mut self, dice: &mut Dice) {
        if self.computers.is_empty() {
            return;
        }
        let index = dice.below(self.computers.len());
        let computer = self.computers.values_mut().nth(index).unwrap();
        if computer.finished {
            computer.run += 1;
            computer.finished = false;
            computer.done = [false; 2];
            self.seen.replaced.set(self.seen.replaced.get() + 1);
        } else {
            computer.finished = true;
            self.seen.finished.set(self.seen.finished.get() + 1);
        }
    }

    fn holds(&self, page: Option<&RestorePage>, _: &Facts) -> Result<(), String> {
        let Some(page) = page else { return Ok(()) };
        let Some(checklist) = &page.checklist else {
            return Ok(());
        };
        let computer = &self.computers[&page.computer];
        for row in &checklist.rows {
            let id = row.id.as_ref().unwrap();
            let Some(slot) = (0..2).find(|slot| computer.id(*slot) == *id) else {
                continue; // An older run can still be on screen until its replacement arrives.
            };
            let done = row.done.unwrap();
            if done != computer.done[slot]
                && !(row.pending && computer.asked_for.contains(&(id.clone(), done)))
            {
                return Err(format!(
                    "{id} shows {done}, computer has {}, pending={}",
                    computer.done[slot], row.pending
                ));
            }
        }
        Ok(())
    }

    fn is_right(
        &self,
        open: &OpenRestore,
        page: &RestorePage,
        facts: &Facts,
    ) -> Result<(), String> {
        if page.computer != open.computer {
            return Err("a page for another computer".into());
        }
        if facts.computer_with_key(&open.computer).is_none() {
            return Ok(());
        }
        let computer = &self.computers[&open.computer];
        let rows: Vec<_> = page.checklist.iter().flat_map(|list| &list.rows).collect();
        if (computer.done != [true; 2] && rows.len() != 2)
            || rows.iter().enumerate().any(|(slot, row)| {
                slot >= 2
                    || row.id.as_ref() != Some(&computer.id(slot))
                    || row.done != Some(computer.done[slot])
                    || row.pending
            })
        {
            return Err(format!(
                "the settled restore page doesn't match the computer: {rows:?}"
            ));
        }
        self.seen.pages.set(self.seen.pages.get() + 1);
        Ok(())
    }
}

#[test]
fn restore_ticks_match_the_computer_or_are_on_their_way() {
    let seen = Seen::default();
    run(
        |_| World {
            computers: BTreeMap::new(),
            seen: &seen,
        },
        0..1_000,
    );
    assert!(seen.pages.get() > 200 && seen.sent.get() > 50);
    assert!(seen.replaced.get() > 0 && seen.finished.get() > 0 && seen.stale.get() > 0);
}
