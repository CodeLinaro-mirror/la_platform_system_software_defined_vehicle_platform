<!-- Copyright 2024 Google LLC -->

# `sdv_screencap` - screenshotting utility

`sdv_screencap` is a debugging utility that captures screenshots screenshots by
grabbing them directly from DRM framebuffers.

This approach is similar to what ffmpeg's "kmsgrab" [1] does.

## Usage

```bash
# capture contents of all displays connected to /dev/dri/card0 and store them in
# /data/local/tmp/
sdv_screencap

# show available options
sdv_screencap --help
```

## Limitations

* `sdv_screencap` *must* run with sufficient permissions to access
  /dev/dri/card0. To ensure this, run it as root.
* It is possible for a rendering application to use a pixel format that
  `sdv_screencap` can't yet convert to a bitmap file. Please file a
  go/sdv-media-bug if needed.
* The output filename is hard-coded to `screenshot_$DEVICE_$ID_$TIMESTAMP.bmp`, where
  `$DEVICE` is the filename of the DRM device (for example, `card0`), and `$ID`
  is a zero-based framebuffer index.
* In case an application renders in some multiplanar format, only plane 0 is
  captured.
