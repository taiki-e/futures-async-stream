// SPDX-License-Identifier: Apache-2.0 OR MIT

#![allow(clippy::wildcard_imports)]

use test_helper::{
    assert_value,
    marker::{NotSend, NotSendSync, NotSync, NotUnpin},
};

use crate::*;

// TODO: generate this with codegen
assert_value!(future::GenFuture<()>: Send & Sync);
assert_value!(future::GenFuture<NotSend>: !Send & Sync);
assert_value!(future::GenFuture<NotSync>: Send & !Sync);
assert_value!(future::GenFuture<NotSendSync>: !Send & !Sync);
assert_value!(future::GenFuture<()>: Unpin);
assert_value!(future::GenFuture<NotUnpin>: !Unpin);

assert_value!(stream::GenStream<()>: Send & Sync);
assert_value!(stream::GenStream<NotSend>: !Send & Sync);
assert_value!(stream::GenStream<NotSync>: Send & !Sync);
assert_value!(stream::GenStream<NotSendSync>: !Send & !Sync);
assert_value!(stream::GenStream<()>: Unpin);
assert_value!(stream::GenStream<NotUnpin>: !Unpin);

assert_value!(stream::Next<'_, ()>: Send & Sync);
assert_value!(stream::Next<'_, NotSend>: !Send & Sync);
assert_value!(stream::Next<'_, NotSync>: Send & !Sync);
assert_value!(stream::Next<'_, NotSendSync>: !Send & !Sync);
assert_value!(stream::Next<'_, NotUnpin>: Unpin);

assert_value!(try_stream::GenTryStream<()>: Send & Sync);
assert_value!(try_stream::GenTryStream<NotSend>: !Send & Sync);
assert_value!(try_stream::GenTryStream<NotSync>: Send & !Sync);
assert_value!(try_stream::GenTryStream<NotSendSync>: !Send & !Sync);
assert_value!(try_stream::GenTryStream<()>: Unpin);
assert_value!(try_stream::GenTryStream<NotUnpin>: !Unpin);
