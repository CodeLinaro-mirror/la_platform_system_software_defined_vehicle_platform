#!/bin/bash
# Copyright (C) 2026 The Android Open Source Project
#
# Licensed under the Apache License, Version 2.0 (the "License");
# you may not use this file except in compliance with the License.
# You may obtain a copy of the License at
#
#     http://www.apache.org/licenses/LICENSE-2.0
#
# Unless required by applicable law or agreed to in writing, software
# distributed under the License is distributed on an "AS IS" BASIS,
# WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
# See the License for the specific language governing permissions and
# limitations under the License.

# This is a script to aid with testing this sample.
#
# for Googlers please visit go/sdv-v4l2-binutils for data used by this script
# for others please visit ffmpeg.org to download binary, and obtain a .mp4 file
# for testing.
# Be sure all data is saved at the paths referenced below.

adb root
adb push ./binutils/x86_64/ffmpeg /data/local/tmp/
adb push ./testdata/camera_emulation.mp4 /data/local/tmp/
adb shell /data/local/tmp/ffmpeg -nostdin -stream_loop -1 \
    -re -i /data/local/tmp/camera_emulation.mp4 -f v4l2 \
    -vcodec rawvideo -pix_fmt bgra -vf scale=640:360 /dev/video0
