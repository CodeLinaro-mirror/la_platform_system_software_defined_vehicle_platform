// Copyright 2024 Google LLC

use std::path::Path;
use std::process::Command;

#[test]
fn test_playback() {
    const WAV_FILE: &str = "res/ring_sound.wav";
    const PLAYBACK_DEVICE: (i32, i32) = (1, 0);

    // Verify successful execution of ALSA audio playback APIs by recording a second of audio with
    // tinyplay2. This doesn't verify the audio data gets to the host; we handle this with a
    // separate end-to-end test.
    //
    // On failure, tinyplay2 will exit with a error status code and make expect() fail
    let status = Command::new("tinyplay2")
        .arg("-D")
        .arg(PLAYBACK_DEVICE.0.to_string())
        .arg("-d")
        .arg(PLAYBACK_DEVICE.1.to_string())
        .arg(WAV_FILE)
        .status()
        .expect("failed to start tinyplay2");
    assert!(
        status.success(),
        "failed to play WAV file {}, exit code: {:?}",
        WAV_FILE,
        status.code()
    );
}

#[test]
fn test_record() {
    const WAV_FILE: &str = "test.wav";
    const CAPTURE_DEVICE: (i32, i32) = (0, 0);
    const PLAYBACK_DEVICE: (i32, i32) = (1, 0);

    // Verify successful execution of ALSA audio capture APIs by recording a second of audio with
    // tinycap2. Captured audio contents are not verified, this will be handled by a separate
    // end-to-end test.
    //
    // On failure, tinycap2 will exit with a error status code and make expect() fail.
    let status = Command::new("tinycap2")
        .arg(WAV_FILE)
        .arg("-D")
        .arg(CAPTURE_DEVICE.0.to_string())
        .arg("-d")
        .arg(CAPTURE_DEVICE.1.to_string())
        .arg("-t")
        .arg("1")
        .status()
        .expect("failed to start tinycap2");
    assert!(
        status.success(),
        "failed to record WAV file {}, exit code: {:?}",
        WAV_FILE,
        status.code()
    );

    // Check that the recording exists and can be played.
    assert!(Path::new(WAV_FILE).exists());

    let status = Command::new("tinyplay2")
        .arg("-D")
        .arg(PLAYBACK_DEVICE.0.to_string())
        .arg("-d")
        .arg(PLAYBACK_DEVICE.1.to_string())
        .arg(WAV_FILE)
        .status()
        .expect("failed to start tinyplay2");
    assert!(
        status.success(),
        "failed to play recorded WAV file {}, exit code: {:?}",
        WAV_FILE,
        status.code()
    );
}
