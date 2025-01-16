<!-- Copyright 2024 Google LLC -->

# Sample SDV DICE handover test

The test methods in the `sample_dice_handover_test` construct a sample SDV DICE
handover in the format that SDV's `init_open_dice` binary is expecting it in the
`/dev/open-dice0` device and writes it to a
`/data/local/tmp/sample_sdv_dice_handover.raw` file.

## Usage

Run the `sample_dice_handover_test` test which includes the
`construct_and_save_sample_dice_handover` test method:

```bash
atest sample_dice_handover_test
```

Download the file containing the sample DICE handover from the device into your
command line's working directory:

```bash
adb pull /data/local/tmp/sample_sdv_dice_handover.raw
```
