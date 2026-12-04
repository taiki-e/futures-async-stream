// SPDX-License-Identifier: Apache-2.0 OR MIT

#![cfg(not(miri))]

#[test]
fn ui() {
    if build_context::RUSTC_MINOR_VERSION < 102 {
        return;
    }
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/ui/**/*.rs");
    t.pass("tests/run-pass/**/*.rs");
}
