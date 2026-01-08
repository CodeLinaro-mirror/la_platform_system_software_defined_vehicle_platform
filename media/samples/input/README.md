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

# SDV Media input samples

SDV Media provides support for input devices through virtio-input, exposed with
Linux [evdev API][evdev]. Each virtual device is represented as a
`/dev/input/event*` file.

[evdev] https://docs.kernel.org/input/input.html#evdev

## Interacting with input devices

The `getevent` executable, whose code can be found at
`system/core/toolbox/getevent.c`.

To print the details of all input devices available in the system:

```
# List all available devices
adb shell getevent -p

# Example output from Cuttlefish:
add device 1: /dev/input/event5
  name:     "Crosvm Virtio Switches 0"
  events:
    SW  (0005): 0000  0001  0002  0003  0004  0005  0006  0007
                0008  0009  000a  000b  000c  000d  000e  000f
                0010
  input props:
    <none>
# ... more devices below ...
```

To receive events from a particular `/dev/input/event*` device on Cuttlefish SDV
VM:

* In one terminal, run a rendering sample to make the display element show up in
  Cuttlefish web UI and let it run:

  ```
  adb shell sdv_multi_display_sample_rust
  ```

* In another terminal, run `getevent` to receive the input events.

  Verify which `event*` device node represents which virtual device using
  `getevent -p`. Cuttlefish exposes, among others:

  * Virtual keyboard ("Crosvm Virtio Keyboard 0")

    To test it, first start listening for keyboard events:

    ```
    # For virtual keyboard input, the device is typically /dev/input/event4
    adb shell getevent -l /dev/input/event4
    ```

    The command will hang waiting for events to print.

    Then, open Cuttlefish web UI (https://localhost:8443 when starting it
    locally) and open the device window in the left panel.

    Click on the rendering area (for `sdv_multi_display_sample_rust` - the
    flashing rectangle) to focus it, then press keyboard keys.

    The `getevent -l /dev/input/event4` command should start printing output
    similar to:

    ```
    EV_KEY       KEY_A                DOWN
    EV_SYN       SYN_REPORT           00000000
    EV_KEY       KEY_A                UP
    EV_SYN       SYN_REPORT           00000000
    EV_KEY       KEY_S                DOWN
    EV_SYN       SYN_REPORT           00000000
    EV_KEY       KEY_S                UP
    EV_SYN       SYN_REPORT           00000000
    ```

  * Virtual touchscreen

    To test it, first start listening for keyboard events:

    ```
    # For virtual touchscreen, the device is typically /dev/input/event2
    adb shell getevent -l /dev/input/event2
    ```

    The command will hang waiting for events to print.

    Then, open Cuttlefish web UI (https://localhost:8443 when starting it
    locally) and open the device window in the left panel.

    Click and drag on the rendering area (for
    `sdv_multi_display_sample_rust` - the flashing rectangle).

    The `getevent -l /dev/input/event2` command should start printing output
    similar to:

    ```
    EV_KEY       BTN_TOUCH            DOWN
    EV_ABS       ABS_MT_TRACKING_ID   00000001
    EV_ABS       ABS_MT_POSITION_X    00000198
    EV_ABS       ABS_MT_POSITION_Y    00000273
    EV_SYN       SYN_REPORT           00000000
    ```
