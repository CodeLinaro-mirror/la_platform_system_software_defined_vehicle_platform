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

  See the [Virtualized Vulkan](#virtualized-vulkan) section for more information
  about using this mode with Cuttlefish and known limitations of the reference
  implementation.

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

## Virtualized Vulkan

The reference implementation of SDV Media provides **experimental** support for
virtualized Vulkan. To enable it, start `sdv_media_cf` target with an extra
`--gpu_mode=gfxstream_guest_angle` command line argument:

```bash
cvd start --gpu_mode=gfxstream_guest_angle
```

This makes SDV Media provide support for virtualized Vulkan, and translate EGL /
OpenGL ES calls to Vulkan using the [ANGLE] library.

[ANGLE]: https://github.com/google/angle

### Known limitations

The behavior on the SDV reference target varies depending on the host GPU.

* NVIDIA graphics cards (including Google Cloud machines) are not supported yet.

* Intel graphics cards require applications to allocate their GPU buffers with
  [`GBM_BO_USE_LINEAR`][gbm-bo-linear] flag to avoid incorrect rendering.
  When using the `sdv_multi_display_sample_rust`, set the `GBM_USE_LINEAR`
  environment variable to force the sample to use this flag:

  ```bash
  GBM_USE_LINEAR=1 sdv_multi_display_sample_rust
  ```

* AMD graphics cards are not supported yet due to an open [kernel bug][AMD-bug].

[gbm-bo-linear]: https://cs.android.com/android/platform/superproject/main/+/main:external/minigbm/gbm.h;l=242;drc=fd19358a2502c68e6894188f09a6c93ab64b0806
[AMD-bug]: https://lore.kernel.org/all/20240229025759.1187910-1-stevensd@google.com/
