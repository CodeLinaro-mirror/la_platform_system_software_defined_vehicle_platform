<!-- Copyright 2024 Google LLC -->

# Sample SDV DICE handover test

The `create_sample_dice_handover_test` creates a sample SDV DICE handover in the
format that SDV's `init_open_dice` binary is expecting it in the
`/dev/open-dice0` device, verifies it, and writes it to a
`/data/local/tmp/sample_sdv_dice_handover.raw` file.

## Usage

Run the `create_sample_dice_handover_test`:

```bash
atest create_sample_dice_handover_test
```

Download the file containing the sample DICE handover from the device into your
console's working directory:

```bash
adb pull /data/local/tmp/sample_sdv_dice_handover.raw
```
