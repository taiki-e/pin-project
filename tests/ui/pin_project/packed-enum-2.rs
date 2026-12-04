// SPDX-License-Identifier: Apache-2.0 OR MIT

use pin_project::pin_project;

// #[repr(packed)] cannot be apply on enums and will be rejected by rustc.
// However, we should not rely on the behavior of rustc that rejects this.
// https://github.com/taiki-e/pin-project/pull/324#discussion_r612388001

#[pin_project]
#[repr(packed)] //~ attribute cannot be used on enums
enum E2 {
    V(()),
}

fn main() {}
