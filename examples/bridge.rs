//! Headless UI test adapter. No network or production IPC listener.
use std::io::{self, BufRead};
use vale_browser::{Browser, Profile, SHELL};

fn main() {
    if std::env::args().any(|s| s == "--html") {
        print!("{SHELL}");
        return;
    }
    let mut browser = Browser::new(Profile::default(), false);
    for line in io::stdin().lock().lines().map_while(Result::ok) {
        let msg = serde_json::from_str(&line).unwrap();
        let effect = browser.act(&msg);
        println!("{}", serde_json::json!({"state":browser,"effect":effect}));
    }
}
