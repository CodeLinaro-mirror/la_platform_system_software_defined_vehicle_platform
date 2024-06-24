<!-- Copyright 2024 Google LLC -->

# SDV Media OpenGL

This document describes how to create a sample that uses SDV Media APIs to
render graphics to a screen.

## Prerequisites

### Kernel boot command line parameters

* If the device supports `gfxstream` protocol over virtio-gpu:

  ```
  androidboot.hardware.egl=angle
  androidboot.hardware.vulkan=ranchu
  ```

* If the device supports `virgl` protocol over virtio-gpu:

  ```
  androidboot.hardware.egl=mesa
  ```

## Running the samples

Note: all the samples require the permission to access `/dev/dri/card0` device.
Use  `adb root` before starting them with `adb shell`.

### Basic C DRM/GBM sample

1. Get the sample code from https://chromium.googlesource.com/chromiumos/platform/drm-tests
2. Apply add-android-bp.patch from this directory to add Android.bp files.
3. Put the `null_platform_test` on a device running SDV Media, either by:

   a. Including `null_platform_test` in `PRODUCT_PACKAGES`, building and
      flashing the image,

   b. `adb push` to an existing SDV Media device.

```
# Note: run from the directory containing this README and the .patch files!
# get sample sources
git clone https://chromium.googlesource.com/chromiumos/platform/drm-tests
cd drm-tests
git am ../*.patch

# build and run the sample by itself
m null_platform_test
adb push "$(find $ANDROID_PRODUCT_OUT/obj/EXECUTABLES -name null_platform_test)" /data/local/tmp/
# run in a root shell to ensure the sample has permissions to access
# /dev/dri/card0
adb root
adb shell /data/local/tmp/null_platform_test
```

### Multi-display Rust sample

See `multi_display/` subdirectory for the sources.

To build the sample:

```
m sdv_multi_display_sample_rust
```

The multi display sample is included by default in
`sdv_media_cf`/`sdv_media_arm64` targets.

The sample detects all virtual displays available to the system and renders a
flashing pattern on each.

To start up Cuttlefish target (`sdv_media_cf`) with 3 virtual screens, use:

```
cvd start --display{0,1,2}=width=800,height=600
```

To run the sample (make sure to run in a root shell - use `adb root` first):

```
sdv_multi_display_sample_rust
```

Then visit https://localhost:8443 to access Cuttlefish web UI to see the output.

## An outline of the rendering flow

See the `null_platform_sample` code for details.

1. Open a DRM device (`/dev/dri/card*`) and use Linux DRM APIs (e.g. through
   `libdrm`) on its file descriptor to select the display and its mode.

2. Allocate front and back buffers with Linux DRM API.

   It's recommended to use `minigbm`'s `gbm_bo_create()` and get the DMA-BUF
   file descriptor with `gbm_bo_get_fd()`.

3. Create GL framebuffers backed by the allocated buffers.

   a. Create an `EGLImage` out of the DRM buffer with `eglCreateImageKHR` with
      `EGL_LINUX_DMA_BUF_EXT` (from `EGL_EXT_image_dma_buf_import` extension).

   b. Create a GL texture and use `glEGLImageTargetTexture2DOES` (from
      `GL_OES_EGL_image` extension) to set the texture's storage to the
      `EGLImage` from previous step.

   c. Create a GL framebuffer and use `glFramebufferTexture2D` to set its backing
      texture to the one created in the previous step.

4. To render a frame:

   a. Bind one of the created GL framebuffers.

   b. Draw a frame with usual GLES APIs.

   c. Display the frame on a screen: use Linux DRM API (`drmModeAtomicCommit()`)
      to send a `DRM_MODE_PAGE_FLIP_EVENT` with the DMA-BUF file descriptor used
      by the currently bound GL framebuffer.
