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
    // Different `skip`.
    let cargo_args = std::env::args().skip(2).collect::<Vec<_>>();
    // New call.
    rustc_tools::cargo_integration(&cargo_args, |args| {
        // `args` is all we need to give to `with_lints` as it includes
        // arguments to build with dependencies and all `rustc_driver` needs.
        with_lints(args, vec![], |store: &mut LintStore| {
            store.register_late_pass(|_| Box::new(unwrap_call::UnwrapCall));
        }).expect("with_lints failed");
    }).expect("cargo_integration failed");
}