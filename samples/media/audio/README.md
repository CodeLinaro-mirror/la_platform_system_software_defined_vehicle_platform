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
