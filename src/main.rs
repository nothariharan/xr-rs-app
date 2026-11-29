mod helper;

use xr_rs_kit::{kit_trim, Kit};

fn run_fn(s: &str) -> String { kit_trim(s) }
fn run_new() -> Kit { Kit::new('.') }
fn run_method(k: &Kit, s: &str) -> String { k.kit_pad(s, 8) }
fn run_path(s: &str) -> String { xr_rs_kit::pad::kit_wrap(s) }
fn local_call(s: &str) -> String { helper::help_one(s) }
fn local_plain(s: &str) -> String { local_call(s) }

fn main() {
    let k = run_new();
    println!("{} {} {} {}", run_fn(" a "), run_method(&k, "b"), run_path("c"), local_plain("d"));
}
