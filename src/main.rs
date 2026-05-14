#![feature(rustc_private)]

extern crate rustc_hir;
extern crate rustc_lint;
extern crate rustc_middle;
extern crate rustc_session;
extern crate rustc_span;

use rustc_lint::LintStore;
use rustc_tools::with_lints;

mod unwrap_call;

fn main() {
    let mut args = vec!["rustc".to_string()];
    args.extend(std::env::args().skip(1));

    with_lints(&args, vec![], |store: &mut LintStore| {
        store.register_late_pass(|_| Box::new(unwrap_call::UnwrapCall));
    })
    .expect("with_lints failed");
}