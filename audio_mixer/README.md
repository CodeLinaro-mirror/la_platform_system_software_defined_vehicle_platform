<!-- Copyright 2024 Google LLC -->

# SDV ALSA mixer

A service that captures audio from multiple PCM capture devices, mixes them
and forwards to a single PCM playback device.

It is built specifically to work with Cuttlefish virtual device which provides a
single PCM audio playback device.

## Configuration

It can be configured with a JSON file, either:

* read from `ro.boot.sdv.audio_mixer_config` system property set to a file path,
* passed with a `-c`/`--config` command line argument,
* otherwise, a hard-coded `/system_ext/etc/sdv_audio_mixer.conf` file gets used.

For the full list of available configuration options, run
`sdv_audio_mixer --print-config`.

## Limitations

* Resampling is not supported. All inputs and outputs must use the same rate.
* Only 16-bit, little-endian sample format is supported.
