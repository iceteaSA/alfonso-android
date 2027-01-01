//! A page of the web that a Fonso made, the whole way: the program, the driver and a computer.

use std::fs;

use serde_json::json;

use crate::script::{Folder, Script};
use crate::world::{PAGE, World};

#[test]
fn a_page_says_its_files_and_gives_them_by_their_paths() {
    let (world, folder) = Folder::with_world(World::new());
    world.has_a_page();
    let mut script = Script::starts(&folder);
    script.does("open", json!({"folder": folder.path(), "check": "yes"}));
    script.does("join", world.sign_in());
    world.pairs(&mut script);
    let ask = json!({"path": "/index.html"});
    assert_eq!(script.fails("page_file", ask).0, "not_shown");

    let page = script.does("web_page", json!({"fonso": "Ada", "path": PAGE}));
    let is = json!({
        "address": "/index.html", "network": true, "runs_fully": false,
        "files": [
            {"path": "index.html", "mime": "text/html", "size": 14},
            {"path": "my app.js", "mime": "text/javascript", "size": 6},
        ],
        "left_out": [{"path": "gone.css", "reason": "missing"}],
    });
    assert_eq!(page, is);
    let mut read = |path: &str| {
        let file = script.does("page_file", json!({ "path": path }))["file"].clone();
        fs::read(file.as_str().expect("a path")).expect("it's there")
    };
    assert_eq!(read("/index.html"), b"<p>Numbers</p>");
    assert_eq!(read("/my%20app.js?v=2"), b"draw()");
    // Android empties the folder, and the file comes once more.
    fs::remove_dir_all(folder.path().join("cache/documents")).expect("it was there");
    assert_eq!(read("/my%20app.js"), b"draw()");
    for path in ["/gone.css", "/../index.html", "index.html"] {
        let (code, _) = script.fails("page_file", json!({ "path": path }));
        assert_eq!(code, "not_in_the_page", "{path}");
    }
    let gone = json!({"fonso": "Ada", "path": "/home/ada/site/other.html"});
    assert_eq!(script.fails("web_page", gone).0, "gone");
    script.ends();
}
