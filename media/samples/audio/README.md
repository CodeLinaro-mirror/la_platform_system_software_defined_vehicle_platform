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

# SDV Media audio samples

## Playback

Upload a WAV file to the device, then use `tinyplay2` from
`external/tinyalsa_new` to play WAV files. `tinyplay2` is installed by default
on SDV Media.

```
# upload a test audio file
adb push frameworks/base/data/sounds/newwavelabs/Road_Trip.wav /data/local/tmp/
adb shell 'tinyplay2 /data/local/tmp/Road_Trip.wav'
```

### Multi-client playback

The number of parallel clients (usually applications) able to use the same
playback device created by `virtio-sound` (for example, `/dev/snd/pcmC0D0`)
depends on the host configuration. Clients exceeding the limit will fail to open
the device with EBUSY error.

For the QNX host, the limit of clients that can share the same playback device
is equal to the number of `stream playback` sections with the same `nid` defined
in the VM config. See QNX documentation [1] for details on configuring the
device.

```
# upload test audio files
adb push frameworks/base/data/sounds/newwavelabs/Road_Trip.wav /data/local/tmp/
adb push frameworks/base/data/sounds/newwavelabs/No_Limits.wav /data/local/tmp/
# start 2 processes playing the audio through the same device
adb shell <<EOF
tinyplay2 /data/local/tmp/Road_Trip.wav &
tinyplay2 /data/local/tmp/No_Limits.wav
EOF
```

Alternatively:
* Configure the host to expose multiple virtual playback devices to the guest
  system and mix the outputs,
* Make each client use a separate playback device.

[1] https://www.qnx.com/developers/docs/7.1/#com.qnx.doc.qavf.overview/topic/vdev_virtio-snd.html

### Recording

Use `tinycap2` from `external/tinyalsa_new` to record WAV files. `tinycap2` is
installed by default on SDV Media.

```
# record audio from /dev/snd/pcmC0D0c device for 10 seconds, save it to
# /data/local/tmp/test.wav, then exit
tinycap2 /data/local/tmp/test.wav -t 10
```

Note: interrupting `tinycap2` with Ctrl+C may create a malformed WAV file that
can't be played by `tinyplay2` later.

Note: Cuttlefish web UI only captures the microphone input when its microphone
icon is held down (it does not function as a toggle).

### Troubleshooting

If tinyplay2 fails with an error similar to

```
failed to open for pcm 0,0. cannot set hw params: Invalid argument
```

It may mean the host platform doesn't correctly support playing the WAV file
with specific parameters. To work around this:

- Try building `tinypcminfo2` and running it on the device to discover supported
  parameters, and convert the wav file appropriately, for example with `ffmpeg`.
- Some platforms have been observed to require a specific period size of 3072,
  only indicated in the host-side logs. Try adding `-p 3072` to the `tinyplay2`
  command.


## Audio controls

Use `tinymix2` preinstalled in SDV Media to inspect or change the audio
controls.

Note: currently not supported on Cuttlefish.

```
# show available audio controls and current values
adb shell 'tinymix2 contents'
# set volume on two separate channels of "mixerC1D0 Volume" control
adb shell 'tinymix2 set "mixerC1D0 Volume" 10 100'
```
