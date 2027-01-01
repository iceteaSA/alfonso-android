//! The panel with the model of a Fonso: what it says, and another model through the app's own driver.

use std::sync::{Arc, Mutex};

use phone_net::fakes::{Asked, Offer, Reply};
use serde_json::{Value, json};

use crate::script::Folder;
use crate::talk::{Talk, paired};
use crate::world::World;

/// `route.head_choices` of Model Routing, the reply: two models with four efforts and two speeds each.
const LIST: &str =
    include_str!("../../../phone-panel/fixtures/route-head-choices-v1/with-tiers.json");
const REFUSED: &str = include_str!(
    "../../../phone-panel/fixtures/runner-head-set-model-v1/refused-unsupported-model.json"
);

struct Runs {
    model: Value,
    sent: Vec<Value>,
    refuses: bool,
}

fn params(asked: &Asked) -> Value {
    let body: Value = serde_json::from_slice(&asked.body).expect("it's JSON");
    body["params"].clone()
}

fn body(of: &Value) -> Reply {
    Reply::Body(json!({ "result": of }).to_string().into_bytes())
}

fn runs_a_model(world: &World) -> Arc<Mutex<Runs>> {
    let computer = &world.computer;
    computer.offers_also(&[
        Offer::Reads("prefrontal", "agent.details"),
        Offer::Changes("prefrontal", "runner_head.set_model"),
        Offer::Reads("striatum", "route.head_choices"),
    ]);
    let runs = Arc::new(Mutex::new(Runs {
        model: json!({"provider": "openai", "model": "a-head", "variant": "high"}),
        sent: Vec::new(),
        refuses: false,
    }));
    let its = runs.clone();
    computer.answers("agent.details", move |asked| {
        assert_eq!(params(asked), json!({"agentId": "agent-ada"}));
        let model = its.lock().expect("no test panics here").model.clone();
        body(&json!({"runnerHeadModel": model, "runnerModule": "thalamus-harness"}))
    });
    computer.answers("route.head_choices", |asked| {
        assert_eq!(params(asked), json!({"runner_module": "thalamus-harness"}));
        let sample: Value = serde_json::from_str(LIST).expect("it's JSON");
        body(&sample["reply"]["result"])
    });
    let its = runs.clone();
    computer.answers("runner_head.set_model", move |asked| {
        let mut runs = its.lock().expect("no test panics here");
        let model = params(asked)["model"].clone();
        runs.sent.push(model.clone());
        if runs.refuses {
            let sample: Value = serde_json::from_str(REFUSED).expect("it's JSON");
            return Reply::Refused("invalid_params", sample["reply"]["detail"].clone());
        }
        runs.model = model;
        body(&json!({"agent_id": "agent-ada", "changed": true, "refresh": null}))
    });
    runs
}

#[test]
fn a_script_sees_the_model_and_chooses_another_one() {
    let (world, folder) = Folder::with_world(World::new());
    let _talk = Talk::begins(&world);
    let runs = runs_a_model(&world);
    let mut script = paired(&world, &folder);
    let ada = json!({ "fonso": "Ada" });
    let page = script.does("model", ada.clone());
    let line = json!({"provider": "openai", "model": "a-head", "name": "openai/a-head", "effort": "high", "speed": "standard"});
    assert_eq!(
        (&page["line"], &page["can_change"], &page["list"]),
        (&line, &json!(true), &json!("here"))
    );
    assert_eq!(
        page["models"][0]["efforts"],
        json!(["low", "medium", "high", "xhigh"])
    );

    let chooses = |model: &str, effort: Option<&str>, speed: Option<&str>| json!({"fonso": "Ada", "provider": "openai", "model": model, "effort": effort, "speed": speed});
    let page = script.does("choose_model", chooses("pinned", Some("low"), Some("fast")));
    let line = json!({"provider": "openai", "model": "pinned", "name": "openai/pinned", "effort": "low", "speed": "fast"});
    assert_eq!(page["line"], line);
    let sent = || runs.lock().expect("no test panics here").sent.len();
    assert_eq!(sent(), 2, "one for each tap");
    // It has all of it already.
    script.does("choose_model", chooses("pinned", None, Some("fast")));
    assert_eq!(sent(), 2);
    assert_eq!(
        script
            .fails("choose_model", chooses("nobody", None, None))
            .0,
        "no_such_model"
    );
    assert_eq!(
        script
            .fails("choose_model", chooses("pinned", Some("wild"), None))
            .0,
        "no_such_effort"
    );

    runs.lock().expect("no test panics here").refuses = true;
    assert_eq!(
        script
            .fails("choose_model", chooses("a-head", None, None))
            .0,
        "no_such_model"
    );
    assert_eq!((sent(), &script.does("model", ada)["line"]), (3, &line));
    script.ends();
}
