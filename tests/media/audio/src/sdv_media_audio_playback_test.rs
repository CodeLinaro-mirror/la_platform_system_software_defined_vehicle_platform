// Copyright 2024 Google LLC

#[test]
fn test_playback() {
    const WAV_FILE: &str = "res/ring_sound.wav";
    // On failure, tinyplay2 will exit with a error status code and make expect() fail
    let status = std::process::Command::new("tinyplay2")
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
