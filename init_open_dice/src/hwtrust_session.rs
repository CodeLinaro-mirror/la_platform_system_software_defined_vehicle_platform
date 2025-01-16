// Copyright 2025 Google LLC

use hwtrust::{
    dice,
    session::{DiceProfileRange, Options, Session},
};

/// Returns a Session object containing the SDV specific DICE chain verification options which can
/// be used with Chain::from_cbor().
pub fn hwtrust_session() -> Session {
    let mut session = Session {
        options: Options {
            // Accepting the profile versions from android.15 until the latest, WIP, android.16.
            dice_profile_range: DiceProfileRange::new(
                dice::ProfileVersion::Android15,
                dice::ProfileVersion::Android16,
            ),
            ..Default::default()
        },
    };
    // SDV profile for DICE allows any Open Profile for DICE Mode Value, not just Normal.
    session.set_allow_any_mode(true);

    session
}
