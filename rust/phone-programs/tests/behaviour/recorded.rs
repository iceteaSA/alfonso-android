//! Every recorded file, and what the phone makes of it.

use std::{collections::BTreeSet, fs, path::Path};

use crate::support::*;

const INSTALL: &str = "thalamus-harness-install-v1.6";
const PHONE: &str = "thalamus-harness-install-phone-v1.1";
const SWITCHED_OFF: &str = "thalamus-harness-switched-off-v1";
const WITH_CAUSES: &str = "thalamus-causes-health-v1";
const NOT_INSTALLED: &str = "thalamus-harness-not-installed-v1.1/";

fn sample(file: &str) -> Vec<u8> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    fs::read(root.join(file)).expect("a sample")
}

/// The files that have a checksum, and that is all of them.
fn files() -> Vec<String> {
    let list = String::from_utf8(sample("SHA256SUMS")).expect("a text");
    list.lines().map(|line| line[66..].to_owned()).collect()
}

/// A page in short, with the words of the computer.
fn told(sheet: &Sheet) -> String {
    let words = |words: &Option<TheirWords>| {
        let words = words.as_ref().map(TheirWords::as_str);
        words.unwrap_or("no reason").to_owned()
    };
    let page = match &sheet.page {
        Page::Asks { size } => {
            let size = size.map_or("no size".into(), |size| size.to_string());
            match &sheet.kind {
                InstallKind::Install => format!("asks, {size}"),
                InstallKind::SetUp { version } => {
                    assert_eq!(sheet.buttons, [Button::NotNow, Button::SetUp]);
                    format!(
                        "set up {}, {size}",
                        version.as_deref().unwrap_or("no version")
                    )
                }
                InstallKind::Beside(Broken { version, reason })
                | InstallKind::BesideOpenCode1(Broken { version, reason }) => {
                    assert_eq!(sheet.buttons, [Button::NotNow, Button::Install]);
                    let version = version.as_deref().unwrap_or("no version");
                    let beside = match &sheet.kind {
                        InstallKind::BesideOpenCode1(_) => "beside OpenCode 1",
                        _ => "beside a broken copy",
                    };
                    format!("{beside}, {size}, for {version}: {}", words(reason))
                }
            }
        }
        Page::Failed {
            why: FailedWhy::Message(message),
            reason: None,
        } => {
            format!("failed, from the computer: {}", message.as_str())
        }
        Page::Failed { why, reason } => format!("failed {why:?}: {}", words(reason)),
        Page::Refused(Refusal::Message(message)) => {
            format!("refused, from the computer: {}", message.as_str())
        }
        Page::Refused(Refusal::NamedInSettings { reason }) => {
            format!("refused, named in the settings: {}", words(reason))
        }
        Page::Refused(refusal) => format!("refused {refusal:?}"),
        Page::NoInstall(NoInstall::NamedInSettings { reason }) => {
            format!("named in the settings: {}", words(reason))
        }
        Page::NoInstall(NoInstall::Broken(Broken { version, reason })) => {
            assert_eq!(sheet.buttons, [Button::Close]);
            format!(
                "broken {}: {}",
                version.as_deref().unwrap_or("no version"),
                words(reason)
            )
        }
        Page::NoInstall(why) => format!("no install: {why:?}"),
        Page::Runs(Bar::Loading { received, total }) => format!("runs, {received} of {total:?}"),
        Page::Runs(bar) => format!("runs, {bar:?}"),
        Page::SwitchedOff { progress } => match progress {
            None => "SwitchedOff".into(),
            Some(bar) => format!("SwitchedOff, runs, {bar:?}"),
        },
        page => format!("{page:?}"),
    };
    let page = match (&sheet.kind, &sheet.page) {
        (InstallKind::SetUp { .. }, Page::Runs(_) | Page::Ready | Page::Failed { .. }) => {
            format!("set up: {page}")
        }
        _ => page,
    };
    match sheet.buttons.contains(&Button::TryAgain) {
        true => format!("{page} | again"),
        false => page,
    }
}

/// What the sheet says after a reading.
fn read(body: &[u8], program: Program) -> String {
    let mut phone = Phone::new();
    phone.opens(program);
    phone.read(Came::Answer(body.to_vec()));
    assert_eq!(phone.notes, 0);
    told(phone.sheet())
}

const STATUS: &[(&str, Program, &str)] = {
    use Program::{Antigravity, ClaudeCode, OpenCode, Pi};
    &[
        ("status-not-installed", ClaudeCode, "asks, 4"),
        ("status-not-installed", Antigravity, "asks, no size"),
        ("status-not-installed", OpenCode, "no install: NoVersion"),
        ("status-not-installed", Pi, "no install: NoPi"),
        ("status-ready", ClaudeCode, "Ready"),
        ("status-ready", Antigravity, "Ready"),
        ("status-no-list", ClaudeCode, "no install: NoList"),
        ("status-list-expired", ClaudeCode, "no install: NoList"),
        (
            "explicit-missing",
            ClaudeCode,
            "named in the settings: /fixture/explicit/missing: No such file or directory (os error 2)",
        ),
        (
            "explicit-not-a-file",
            ClaudeCode,
            "named in the settings: /fixture/explicit is not a regular file",
        ),
        (
            "explicit-probe-failed",
            ClaudeCode,
            "named in the settings: --version exited unsuccessfully: exit status: 4",
        ),
        (
            "explicit-known-broken",
            ClaudeCode,
            "named in the settings: Stalls before the first reply",
        ),
        ("download-before-headers", ClaudeCode, "runs, Starting"),
        ("download-in-progress", ClaudeCode, "runs, 2 of Some(4)"),
        (
            "download-failed",
            ClaudeCode,
            "failed WrongFile: downloaded artifact SHA-256 does not match the list | again",
        ),
        (
            "download-failed-poll",
            ClaudeCode,
            "failed WrongFile: downloaded artifact SHA-256 does not match the list | again",
        ),
        (
            "download-failed-before-transfer",
            ClaudeCode,
            "failed Download: artifact request returned 503 Service Unavailable | again",
        ),
        (
            "download-too-long",
            ClaudeCode,
            "failed WrongFile: artifact body is longer than the size it may have | again",
        ),
        ("opencode-before", OpenCode, "asks, 145000000"),
        (
            "opencode-in-progress",
            OpenCode,
            "runs, 4196 of Some(145000000)",
        ),
        (
            "opencode-failed",
            OpenCode,
            "failed WrongFile: package \"@cortexkit/opencode-anthropic-auth\": downloaded artifact SHA-256 does not match the list | again",
        ),
        ("opencode-ready", OpenCode, "Ready"),
        ("opencode-update-available", OpenCode, "Ready"),
        ("opencode-too-new", OpenCode, "no install: NoVersion"),
        ("opencode-own-found", OpenCode, "set up 2.6.7, 16000000"),
        (
            "opencode-own-installing",
            OpenCode,
            "set up: runs, 100 of Some(16000000)",
        ),
        ("opencode-own-ready", OpenCode, "set up: Ready"),
        (
            "opencode-1-only",
            OpenCode,
            "beside OpenCode 1, 145000000, for 1.19.5: OpenCode 1.19.5 is too old for CortexKit. It needs OpenCode 2.",
        ),
        ("pi-found", Pi, "set up 1.11.0, 16000000"),
        ("pi-in-progress", Pi, "set up: runs, 100 of Some(16000000)"),
        (
            "pi-failed",
            Pi,
            "set up: failed WrongFile: package \"@cortexkit/pi-anthropic-auth\": downloaded artifact SHA-256 does not match the list | again",
        ),
        ("pi-ready", Pi, "set up: Ready"),
        (
            "pi-too-old",
            Pi,
            "broken 1.5.2: Pi 1.5.2 is too old for CortexKit. It needs Pi 1.6.0 or newer.",
        ),
        (
            "pi-changed-while-copied",
            Pi,
            "set up: failed, from the computer: Pi was changed while CortexKit copied it, which an update does. Try again.",
        ),
        (
            "pi-needs-newer-node",
            Pi,
            "set up: failed, from the computer: Pi 1.11.0 needs Node.js 99.0.0 or newer, and this computer has Node.js 24.1.0.",
        ),
    ]
};

const FAILED: [(&str, &str); 10] = [
    (
        "failed-took-too-long",
        "failed TookTooLong: --version did not finish within 120 seconds | again",
    ),
    (
        "failed-tls-untrusted",
        "failed Connection(TlsUntrusted): artifact request failed: this computer doesn't trust the server's certificate | again",
    ),
    (
        "failed-tls-expired",
        "failed Connection(TlsExpired): artifact request failed: the server's certificate has expired or isn't valid yet | again",
    ),
    (
        "failed-tls-wrong-host",
        "failed Connection(TlsWrongHost): artifact request failed: the server's certificate belongs to another address | again",
    ),
    (
        "failed-proxy-unreachable",
        "failed Connection(ProxyUnreachable): artifact request failed: The proxy http://proxy.example:3128 from the environment variables didn't answer. | again",
    ),
    (
        "failed-proxy-refused",
        "failed Connection(ProxyRefused): artifact request failed: The proxy http://proxy.example:3128 from the environment variables refused the connection to this server (403). | again",
    ),
    (
        "failed-proxy-wants-sign-in",
        "failed Connection(ProxyWantsSignIn): artifact request failed: The proxy http://proxy.example:3128 from the environment variables wants a name and password. | again",
    ),
    (
        "failed-disk-full",
        "failed DiskFull: cannot rewind artifact: No space left on device (os error 28) | again",
    ),
    (
        "failed-unsafe-path",
        "failed UnsafePath: /fixture/harnesses/claude-code/2.1.401/package/claude: not a real directory or regular file",
    ),
    (
        "failed-internal",
        "failed Internal: /fixture/harnesses/claude-code/.install-state.json: expected value at line 1 column 1 | again",
    ),
];

/// What the computer has answered to a request for a program. The last three are answers to `harness.remove`: such a row
/// doesn't say that anything has begun, so a reading has to decide.
const ROWS: [(&str, &str); 14] = [
    ("failed-tls-untrusted-start", "runs, Starting"),
    ("download-start", "runs, Starting"),
    ("download-joined", "runs, Starting"),
    ("download-retry", "runs, Starting"),
    ("download-too-long-start", "runs, Starting"),
    ("opencode-install", "runs, Starting"),
    ("opencode-install-kept", "Ready"),
    ("opencode-update", "runs, Starting"),
    ("remove-recorded", "Asked"),
    ("remove-nothing-recorded", "Asked"),
    ("opencode-remove", "Asked"),
    ("opencode-own-install", "set up: runs, Starting"),
    ("pi-install", "set up: runs, Starting"),
    ("pi-install-kept", "set up: Ready"),
];

const REFUSALS: [(&str, &str); 15] = [
    (
        "refusal-list-expired",
        "refused, from the computer: CortexKit's list of tested versions ran out on 2 January 2040, and no newer one could be fetched. If your internet connection works, it isn't your computer's fault: try again later. | again",
    ),
    (
        "refusal-clock-wrong",
        "refused, from the computer: This computer's clock seems to be wrong: it says 5 December 2039. | again",
    ),
    ("refusal-already-asking", "refused AlreadyAsking | again"),
    ("opencode-refusal-update-required", "refused UpdateRequired"),
    ("refusal-busy", "refused Busy | again"),
    (
        "refusal-harness-broken",
        "refused, named in the settings: Stalls before the first reply",
    ),
    ("refusal-install-state-damaged", "refused StateDamaged"),
    ("refusal-invalid-params", "refused Invalid | again"),
    ("refusal-list-damaged", "refused ListDamaged"),
    ("refusal-no-list", "refused NoList | again"),
    ("refusal-not-listed", "refused NotListed | again"),
    ("refusal-unsafe-path", "refused UnsafePath"),
    ("refusal-harness-not-installed", "refused NotInstalled"),
    (
        "refusal-unsupported-platform",
        "refused UnsupportedPlatform",
    ),
    ("refusal-update-required", "refused UpdateRequired"),
];

/// Which program a file is about.
fn about(file: &str) -> Program {
    if file.starts_with("opencode") {
        Program::OpenCode
    } else if file.starts_with("pi") || file == "refusal-harness-not-installed" {
        Program::Pi
    } else {
        Program::ClaudeCode
    }
}

/// The sheet with "Install" just pressed.
fn pressed(program: Program, own: bool) -> Phone {
    let mut phone = Phone::new();
    let (before, button) = match (&program, own) {
        (Program::Pi, _) => ("pi-found", Button::SetUp),
        (Program::OpenCode, true) => ("opencode-own-found", Button::SetUp),
        _ => ("opencode-before", Button::Install),
    };
    let before = sample(&format!("{INSTALL}/{before}.reply.json"));
    phone.opens(program);
    phone.read(Came::Answer(before));
    phone.presses(button);
    assert_eq!(phone.page(), &Page::Asked);
    phone
}

fn answer(body: &[u8]) -> End {
    let body: Value = serde_json::from_slice(body).expect("JSON");
    match body["code"].as_str() {
        None => End::Answer(body.to_string().into()),
        Some(code) => End::Refused {
            code: code.into(),
            message: body["message"].as_str().map(Into::into),
            detail: body
                .get("detail")
                .map(|detail| detail.to_string().into_bytes()),
        },
    }
}

#[test]
fn every_answer_about_an_install_has_its_page() {
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let folder = INSTALL;
    let failed = FAILED.map(|(file, says)| (file, Program::ClaudeCode, says));
    for (file, program, says) in STATUS.iter().cloned().chain(failed) {
        let name = format!("{folder}/{file}");
        let body = sample(&format!("{name}.reply.json"));
        assert_eq!(read(&body, program), says, "{file}");
        let params = sample(&format!("{name}.params.json"));
        let params: Value = serde_json::from_slice(&params).expect("JSON");
        assert_eq!(params, json!({}));
        seen.insert(name);
    }
    for (file, says) in ROWS.into_iter().chain(REFUSALS) {
        let name = format!("{folder}/{file}");
        let mut phone = pressed(about(file), file.starts_with("opencode-own"));
        let params = sample(&format!("{name}.params.json"));
        let params: Value = serde_json::from_slice(&params).expect("JSON");
        // The invalid-params recording was asked for by a caller that can name an unknown program.
        if params["harness"] != "unknown" {
            let sent: Value = serde_json::from_str(&phone.installs[0].2).expect("JSON");
            assert_eq!(sent, params, "{file}");
        }
        phone.ended(answer(&sample(&format!("{name}.reply.json"))));
        assert_eq!(phone.notes, 0);
        assert_eq!(told(phone.sheet()), says, "{file}");
        assert_eq!(phone.installs.len(), 1);
        seen.insert(name);
    }
    for (file, program, found) in [
        (
            "opencode-own-remove",
            Program::OpenCode,
            "set up 2.6.7, 16000000",
        ),
        ("pi-remove", Program::Pi, "set up 1.11.0, 16000000"),
    ] {
        let name = format!("{folder}/{file}");
        let params: Value =
            serde_json::from_slice(&sample(&format!("{name}.params.json"))).unwrap();
        let body: Value = serde_json::from_slice(&sample(&format!("{name}.reply.json"))).unwrap();
        assert_eq!(body["result"]["harness"], params["harness"]);
        // A removal leaves the person's executable in place. The same row on the next reading offers set-up again.
        assert_eq!(
            read(&status(&[body["result"].clone()]), program),
            found,
            "{file}"
        );
        seen.insert(name);
    }
    let name = format!("{folder}/opencode-1-only-import");
    let params: Value = serde_json::from_slice(&sample(&format!("{name}.params.json"))).unwrap();
    let refusal: Value = serde_json::from_slice(&sample(&format!("{name}.reply.json"))).unwrap();
    assert_eq!(refusal["code"], "harness_not_installed");
    let harness = refusal["detail"]["subject"]["harness"].as_str().unwrap();
    assert_eq!(params["source"]["harness"], harness);
    let mut phone = Phone::new();
    phone.is_refused("m", harness, false);
    phone.sees("m");
    phone.read(Came::Answer(sample(&format!(
        "{folder}/opencode-1-only.reply.json"
    ))));
    let line = phone.card("m").line;
    assert_eq!(
        (line.program, line.button),
        (Program::OpenCode, Some(OpenWith::Install))
    );
    assert!(matches!(line.kind, InstallKind::BesideOpenCode1(_)));
    seen.insert(name);
    assert_eq!(seen, recorded_replies(folder));
}

/// The program state and the buttons still go by the codes that the computer used before it sent causes.
#[test]
fn an_answer_that_names_its_cause_keeps_the_same_page_facts() {
    let own: Vec<String> = files()
        .into_iter()
        .filter(|file| file.starts_with(WITH_CAUSES))
        .collect();
    let mut pages = BTreeSet::new();
    for file in &own {
        let body: Value = serde_json::from_slice(&sample(file)).expect("JSON");
        let mut without = body.clone();
        let is_row = file.ends_with(".row.json");
        let at = if is_row { "" } else { "/detail" };
        let place = without.pointer_mut(at).and_then(Value::as_object_mut);
        assert!(
            place.expect("an object").remove("causes").is_some(),
            "{file}"
        );
        let page = |body: &Value| {
            if is_row {
                return read(&status(std::slice::from_ref(body)), Program::ClaudeCode);
            }
            let mut phone = pressed(Program::ClaudeCode, false);
            phone.ended(answer(body.to_string().as_bytes()));
            assert_eq!(phone.notes, 0);
            told(phone.sheet())
        };
        assert_eq!(page(&body), page(&without), "{file}");
        pages.insert(page(&body));
    }
    assert_eq!(own.len(), 7);
    assert!(pages.len() > 4, "{pages:?}");
}

fn cause_view(language: &str) -> phone_causes::View<'static> {
    phone_causes::View {
        module: "thalamus-harness",
        computer: "studio",
        computer_id: Some("computer-1"),
        clock_ahead: None,
        app_version: "1",
        language: phone_causes::app_language(language),
        names: &(),
        fonso: None,
        may_unlock: false,
        may_install: true,
        changes: false,
        same_again: false,
    }
}

#[test]
fn program_causes_keep_the_same_fault_on_the_model_line_sign_in_and_sheet() {
    let bytes = sample(&format!("{WITH_CAUSES}/program-has-fault.row.json"));
    let row: Value = serde_json::from_slice(&bytes).unwrap();
    let program = Program::ClaudeCode;
    let view = cause_view("en");
    let response = status(std::slice::from_ref(&row));
    let model = |view| {
        let Some(ProgramStatus::Needs(line)) =
            status_line(&response, key("studio"), &program, Some(OPEN), view)
        else {
            panic!("a program line");
        };
        *line
    };
    let mut line = model(Some(&view));
    let cause = line
        .explanation
        .take()
        .expect("a known fault on the model line");
    assert_eq!(line, model(None));
    assert_eq!(cause.place, phone_programs::ExplanationPlace::Reason);
    assert!(cause.trouble.help.is_none());
    assert!(
        cause
            .trouble
            .details
            .as_ref()
            .unwrap()
            .contains("Exits while reading café")
    );
    let cached =
        phone_programs::CatalogOfPrograms::read(key("studio"), &response, Some(OPEN)).unwrap();
    let saved = cached.needs("oauth:anthropic", &view);
    assert_eq!(saved.lines[0].explanation.as_ref(), Some(&cause));
    assert_ne!(
        cached.needs("oauth:anthropic", &cause_view("de")).lines[0]
            .explanation
            .as_ref()
            .unwrap()
            .trouble
            .says,
        cause.trouble.says
    );
    let mut phone = Phone::new();
    phone.opens(program);
    phone.hears(&[row]);
    let mut sheet = phone.sheet().clone();
    phone.programs.explain_sheet(&mut sheet, &view);
    assert_eq!(sheet.explanation.take(), Some(cause));
    assert_eq!(&sheet, phone.sheet());
}

#[test]
fn program_causes_replace_the_clocks_refusal_without_changing_the_sheet_buttons() {
    let body = sample(&format!("{WITH_CAUSES}/clock-wrong.refusal.json"));
    let mut phone = pressed(Program::ClaudeCode, false);
    phone.ended(answer(&body));
    let mut sheet = phone.sheet().clone();
    phone.programs.explain_sheet(&mut sheet, &cause_view("en"));
    let cause = sheet.explanation.take().expect("the known refusal");
    assert_eq!(cause.place, phone_programs::ExplanationPlace::Heading);
    assert!(cause.trouble.details.unwrap().contains("5 December 2039"));
    assert_eq!(&sheet, phone.sheet());
}

fn recorded_replies(folder: &str) -> BTreeSet<String> {
    files()
        .into_iter()
        .filter(|file| file.starts_with(folder))
        .filter_map(|file| Some(file.strip_suffix(".reply.json")?.to_owned()))
        .collect()
}

#[test]
fn a_program_that_is_switched_off_keeps_only_install_progress() {
    let folder = SWITCHED_OFF;
    let mut seen = BTreeSet::new();
    for (file, says) in [
        ("ready", "SwitchedOff"),
        ("installing", "SwitchedOff, runs, Starting"),
        ("install", "SwitchedOff, runs, Starting"),
        ("install-ready", "SwitchedOff"),
        ("remove", "SwitchedOff"),
        ("remove-ready", "SwitchedOff"),
    ] {
        let name = format!("{folder}/{file}");
        let body = sample(&format!("{name}.reply.json"));
        let params: Value =
            serde_json::from_slice(&sample(&format!("{name}.params.json"))).unwrap();
        let told = if params == json!({}) {
            read(&body, Program::ClaudeCode)
        } else {
            let mut phone = pressed(Program::ClaudeCode, false);
            phone.ended(answer(&body));
            told(phone.sheet())
        };
        assert_eq!(told, says, "{file}");
        seen.insert(name);
    }
    assert_eq!(seen, recorded_replies(folder));
}

#[test]
fn a_recorded_switched_off_program_is_not_offered_by_cards_or_model_pickers() {
    let bytes = sample(&format!("{SWITCHED_OFF}/ready.reply.json"));
    let mut phone = Phone::new();
    phone.is_refused("m", "claude-code", true);
    phone.sees("m");
    phone.read(Came::Answer(bytes.clone()));
    let card = phone.card("m");
    assert_eq!(card.line.says, Says::SwitchedOff { progress: None });
    assert_eq!(card.line.button, None);
    assert!(!card.send_again);
    assert!(matches!(
        status_line(
            &bytes,
            key("studio"),
            &Program::ClaudeCode,
            Some(OPEN),
            None
        ),
        Some(ProgramStatus::Needs(line)) if matches!(line.says, Says::SwitchedOff { .. }) && line.button.is_none()
    ));
    let needs = phone.needs(CLAUDE);
    assert_eq!(needs.lines, [card.line]);
}

#[test]
fn a_recorded_download_only_uses_known_connection_codes_for_download_failures() {
    let bytes = sample(&format!("{INSTALL}/failed-proxy-refused.reply.json"));
    let mut body: Value = serde_json::from_slice(&bytes).unwrap();
    let index = body["result"]["harnesses"]
        .as_array()
        .unwrap()
        .iter()
        .position(|row| row["harness"] == "claude-code")
        .unwrap();
    let why = |body: &Value| {
        let mut phone = Phone::new();
        phone.opens(Program::ClaudeCode);
        phone.read(Came::Answer(body.to_string().into_bytes()));
        let Page::Failed { why, .. } = phone.page() else {
            panic!("expected a failure");
        };
        why.clone()
    };
    body["result"]["harnesses"][index]["connection"] = json!("future_code");
    assert_eq!(why(&body), FailedWhy::Download);
    body["result"]["harnesses"][index]["connection"] = json!("proxy_refused");
    body["result"]["harnesses"][index]["reason_code"] = json!("disk_full");
    assert_eq!(why(&body), FailedWhy::DiskFull);
}

#[test]
fn recorded_install_confirmation_refusals_have_their_own_retryable_explanation() {
    for (code, reason, expected) in [
        ("busy", "too_many_questions", Refusal::TooManyQuestions),
        (
            "operator_presence_unavailable",
            "not_answered_in_time",
            Refusal::NobodyAnswered,
        ),
        ("busy", "future_code", Refusal::Busy),
    ] {
        let mut phone = pressed(Program::ClaudeCode, false);
        phone.ended(answer(
            json!({"code": code, "detail": {"reason": reason}})
                .to_string()
                .as_bytes(),
        ));
        assert_eq!(phone.page(), &Page::Refused(expected));
        assert_eq!(phone.sheet().buttons, &[Button::Close, Button::TryAgain]);
    }
}

/// The same handlers, asked by a phone. A phone gets what a program on the computer gets, and the ends of the check beside it.
#[test]
fn a_phone_gets_these_answers() {
    let folder = PHONE;
    let mut seen = BTreeSet::from([format!("{folder}/status")]);
    let body = |name: &str| sample(&format!("{folder}/{name}.reply.json"));
    let params = |name: &str| -> Value {
        serde_json::from_slice(&sample(&format!("{folder}/{name}.params.json"))).unwrap()
    };
    assert_eq!(params("status"), json!({}));
    assert_eq!(read(&body("status"), Program::ClaudeCode), "asks, 4");
    assert_eq!(
        read(&body("status"), Program::OpenCode),
        "no install: NoVersion"
    );
    let mut phone = Phone::new();
    phone.opens(Program::OpenCode);
    phone.read(Came::Answer(body("status")));
    assert_eq!(
        phone.needs("apikey:opencode-zen"),
        Needs {
            is_known: true,
            lines: vec![]
        }
    );
    for (name, says) in [
        ("install", "runs, Starting"),
        ("install-again", "runs, Starting"),
        ("install-declined", "refused NotVerified | again"),
        ("install-unconfirmed", "refused NotVerified | again"),
    ] {
        let mut phone = pressed(Program::ClaudeCode, false);
        let sent: Value = serde_json::from_str(&phone.installs[0].2).expect("JSON");
        assert_eq!(sent, params(name), "{name}");
        phone.ended(answer(&body(name)));
        assert_eq!(told(phone.sheet()), says, "{name}");
        assert_eq!((phone.notes, phone.installs.len()), (0, 1));
        seen.insert(format!("{folder}/{name}"));
    }
    assert_eq!(params("remove-refused"), json!({"harness": "claude-code"}));
    let refused: Value = serde_json::from_slice(&body("remove-refused")).unwrap();
    assert_eq!(refused["code"], "caller_forbidden");
    seen.insert(format!("{folder}/remove-refused"));
    assert_eq!(seen, recorded_replies(folder));
}

#[test]
fn every_refusal_of_a_message_names_a_program() {
    let folder = NOT_INSTALLED;
    let mut seen = 0;
    for file in files() {
        let Some(name) = file.strip_prefix(folder) else {
            continue;
        };
        let Some(name) = name.strip_suffix(".json") else {
            continue;
        };
        seen += 1;
        let body = sample(&file);
        let whole: Value = serde_json::from_slice(&body).expect("JSON");
        let Some(code) = whole["code"].as_str() else {
            // It isn't an answer about programs, so nothing may be read into it.
            let mut phone = Phone::new();
            phone.opens(Program::ClaudeCode);
            phone.read(Came::Answer(body));
            assert_eq!(
                (phone.page(), phone.notes),
                (&Page::NotReached, 1),
                "{name}"
            );
            continue;
        };
        let harness = whole["detail"]["subject"]["harness"].as_str();
        let mut phone = Phone::new();
        phone.is_refused("m", harness.expect("a name"), code == "harness_broken");
        let card = phone.card("m");
        let program = match name.starts_with("import") {
            true => Program::OpenCode,
            false => Program::ClaudeCode,
        };
        assert_eq!(card.line.program, program, "{name}");
        assert_eq!(card.line.button, Some(OpenWith::Install));
        let is_broken = matches!(card.line.says, Says::Broken { .. });
        assert_eq!(is_broken, name.contains("broken"), "{name}");
    }
    assert_eq!(seen, 9);
}

/// The words of a computer can be long, and one of them could try to look like something else.
#[test]
fn the_words_of_a_computer_stay_on_their_line() {
    let words = format!("one\ntwo\u{202e}three {}", "x".repeat(600));
    let row = with(
        claude("failed"),
        json!({"reason": words, "reason_code": "new"}),
    );
    let phone = Phone::with_sheet(row);
    let Page::Failed { why, reason } = phone.page() else {
        panic!("{:?}", phone.page());
    };
    let reason = reason.as_ref().expect("a reason");
    assert_eq!(*why, FailedWhy::Other);
    assert!(reason.as_str().starts_with("one two three xxx") && reason.as_str().ends_with("x…"));
    assert_eq!(reason.as_str().chars().count(), 501);
    assert_eq!(format!("{reason:?}"), "TheirWords(503 bytes)");
}
