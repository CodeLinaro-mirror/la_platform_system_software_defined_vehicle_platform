<!--
  Copyright (C) 2026 The Android Open Source Project

  Licensed under the Apache License, Version 2.0 (the "License");
  you may not use this file except in compliance with the License.
  You may obtain a copy of the License at

      http://www.apache.org/licenses/LICENSE-2.0

  Unless required by applicable law or agreed to in writing, software
  distributed under the License is distributed on an "AS IS" BASIS,
  WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
  See the License for the specific language governing permissions and
  limitations under the License.
-->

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

## Channel mapping

To adjust how individual channels are mapped to outputs set the "channel_map"
property of an PCM input to a 6x6 matrix of values between 0 and 255
(inclusive). Each row describes a single output channel, and the values are the
volumes of respective input channels. For example:

    "channel_map": [
        // output channel 0 =
        //   255/255 * input channel 0
        // + 128/255 * input channel 1
        [255, 128, 0, 0, 0, 0],
        // output channel 1 = 50/255 * each input channel
        [50, 50, 50, 50, 50, 50],
        // rest of the output channels = silence
        [0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0]
    ]

Note that the number of significant rows is determined by the number of output
channels. For example, on Cuttlefish only first 2 rows matter, as the backend
audio device only supports 2 channel audio.

## Limitations

* Resampling is not supported. All inputs and outputs must use the same rate.
* Only 16-bit, little-endian sample format is supported.
