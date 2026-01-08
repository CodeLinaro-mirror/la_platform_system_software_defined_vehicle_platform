// Copyright (C) 2026 The Android Open Source Project
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use hwtrust::{
    dice,
    session::{DiceProfileRange, Options, Session},
};

/// Returns a Session object containing the SDV specific DICE chain verification options which can
/// be used with Chain::from_cbor().
pub fn hwtrust_session() -> Session {
    Session {
        options: Options {
            // Accepting the profile versions from android.15 until the latest, WIP, android.16.
            dice_profile_range: DiceProfileRange::new(
                dice::ProfileVersion::Android15,
                dice::ProfileVersion::Android16,
            ),
            // SDV profile for DICE allows any Open Profile for DICE Mode Value, not just Normal.
            allow_any_mode: true,
            ..Default::default()
        },
    }
}
