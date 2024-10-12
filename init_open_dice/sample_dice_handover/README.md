<!-- Copyright 2024 Google LLC -->

# Sample SDV DICE handover test

The test methods in the `sample_dice_handover_test` construct a sample SDV DICE
handover in the format that SDV's `init_open_dice` binary is expecting it in the
`/dev/open-dice0` device and writes it to a
`/data/local/tmp/sample_sdv_dice_handover.raw` file.

## Prerequsite: modify the open-dice library locally

The DICE chain in the handover constructed by the test is not a fully valid SDV
DICE chain, because the `profileName` field of the certificates within the DICE
chain is not set to `"android.15"`. To set the `profileName`, and thus make the
test construct a valid SDV DICE chain, modify the
`include/dice/config/boringssl_ed25519/dice/config.h` header within the
`external/open-dice` library locally, and set the `DICE_PROFILE_NAME` define to
`"android.15"`.

## Usage

Run the `sample_dice_handover_test` test which includes the
`construct_and_save_sample_dice_handover` test method:

```bash
atest sample_dice_handover_test
```

> TIP: The only enabled test method in the `sample_dice_handover_test` test,
> `construct_and_save_sample_dice_handover`, doesn't verify the DICE chain
> within the constructed SDV DICE handover, because it would fail the
> verification unless the `open-dice` library is modified locally as it's
> described in the prerequisite section. The disabled
> `constructed_sample_dice_chain_is_a_valid_sdv_dice_chain` test method verifies
> that the constructed DICE chain is valid. To run the disabled test methods as
> well with `atest`, execute:
>
> ```bash
> atest sample_dice_handover_test -- --test-arg \
>     com.android.tradefed.testtype.rust.RustBinaryTest:native-test-flag:--include-ignored
> ```

Download the file containing the sample DICE handover from the device into your
command line's working directory:

```bash
adb pull /data/local/tmp/sample_sdv_dice_handover.raw
```
