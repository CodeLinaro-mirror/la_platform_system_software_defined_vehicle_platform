<!-- Copyright 2024 Google LLC -->

This sample implements a v4l2 camera renderer. To run the sample please do the following:

1) ensure `sdv_draw_camera_rust` target is added to `/device/google/sdv/sdv_media_common/sdv_media_common.mk` via `PRODUCT_PACKAGES += sdv_draw_camera_rust`
2) ensure you have `lunch`ed the `sdv_media_cf-trunk_staging-userdebug` target
3) `cvd start`
4) Read the comments in `sendmp4tocamera.sh`. Some data must be setup for testing.
5) run the `sendmp4tocamera.sh` script on the host to stream an .mp4 file to the VM
6) `adb shell` into the VM and run `sdv_draw_camera_rust`
7) Verify result: a backup camera video should play fullscreen