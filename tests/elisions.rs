// SPDX-License-Identifier: Apache-2.0 OR MIT

#![allow(
    dead_code,
    unknown_lints,
    renamed_and_removed_lints,
    elided_named_lifetimes,
    mismatched_lifetime_syntaxes,
    clippy::needless_pass_by_value
)]
#![feature(coroutines)]

use std::pin::{Pin, pin};

use futures::{
    future::Future,
    stream::{Stream, StreamExt as _},
    task::{Context, Poll, noop_waker},
};
use futures_async_stream::{stream, try_stream};

fn run<F: Future>(f: F) -> F::Output {
    let w = noop_waker();
    let cx = &mut Context::from_waker(&w);
    let mut f = pin!(f);
    loop {
        if let Poll::Ready(x) = f.as_mut().poll(cx) {
            return x;
        }
    }
}

pub struct Ref<'a, T>(&'a T);

#[stream(item = i32)]
pub async fn references(x: &i32) {
    yield *x;
}

#[stream(item = i32)]
pub async fn new_types(x: Ref<'_, i32>) {
    yield *x.0;
}

pub struct Foo(i32);

impl Foo {
    #[stream(item = &i32)]
    pub async fn foo(&self) {
        yield &self.0;
    }
}

#[stream(item = &i32)]
pub async fn single_ref(x: &i32) {
    yield x;
}

#[stream(item = ())]
pub async fn multi_ref<T>(_x: &T, _y: &i32) {
    yield;
}

#[stream(item = ())]
pub async fn pat_ref<T>(_x: &T, _y: (&i32, &i8)) {
    yield;
}

// The stream holds references with unrelated lifetimes across `yield`.

#[stream(item = i32)]
pub async fn multi_ref_captured(x: &mut i32, y: &i32) {
    *x += *y;
    yield *x;
    *x += *y;
    yield *x;
}

#[try_stream(ok = i32, error = ())]
pub async fn multi_ref_captured_try(x: &mut i32, y: Ref<'_, i32>) {
    *x += *y.0;
    yield *x;
    *x += *y.0;
}

#[stream(item = &'a T)]
pub async fn multi_ref_captured_explicit<'a, 'b, T>(x: &'a [T], indices: &'b [usize]) {
    for &i in indices {
        yield &x[i];
    }
}

impl Foo {
    #[stream(item = i32)]
    pub async fn multi_ref_captured_method(&mut self, x: &i32) {
        self.0 += *x;
        yield self.0;
    }

    // The return type can still be used where a common lifetime is required.
    pub fn multi_ref_captured_boxed<'a>(
        &'a mut self,
        x: &'a i32,
    ) -> Pin<Box<dyn Stream<Item = i32> + Send + 'a>> {
        Box::pin(self.multi_ref_captured_method(x))
    }
}

#[test]
fn multi_ref_captured_lifetimes() {
    let mut x = 1;
    {
        let y = 2;
        assert_eq!(run(multi_ref_captured(&mut x, &y).collect::<Vec<_>>()), [3, 5]);
        assert_eq!(run(multi_ref_captured_try(&mut x, Ref(&y)).collect::<Vec<_>>()), [Ok(7)]);
    }
    assert_eq!(x, 9);

    // Items may outlive the other reference.
    let data = [1, 2, 3];
    let items = {
        let indices = [2, 0];
        run(multi_ref_captured_explicit(&data, &indices).collect::<Vec<&i32>>())
    };
    assert_eq!(items, [&3, &1]);

    let mut foo = Foo(1);
    assert_eq!(run(foo.multi_ref_captured_boxed(&2).collect::<Vec<_>>()), [3]);
}

#[allow(single_use_lifetimes)]
#[stream(item = ())]
pub async fn check_for_name_collision<'_async0, T>(_x: &T, _y: &'_async0 i32) {
    yield;
}

pub trait A<'a> {}

#[allow(single_use_lifetimes)]
#[stream(item = ())]
pub async fn check_for_name_collision2<T>(_x: &T)
where
    for<'_async0> &'_async0 T: Unpin,
    T: for<'_async0> A<'_async0>,
{
    yield;
}
