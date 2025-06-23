<!-- Copyright 2025 Google LLC -->

# SDV uds_certs provisioner sample

A sample that showcases setting up the SELinux policies for a service that
provisions the `uds_certs` file on the `/vvmtruststore` partition. See
[sdv_uds_certs_provisioner_sample.te] for the sample policy.

## Executing the sample

1.  Use either the `sdv_core_cf` or the `sdv_ivi_cf` target.

2.  Create a VM with a writable `/vvmtruststore` partition which means booting
    in `unlocked` SDV mesh mode:

    ```bash
    cvd create --default_vvmtruststore_file_name=vvmtruststore.img --extra_kernel_cmdline='androidboot.sdv.boot_mode=unlocked androidboot.sdv.preprovisioned_vvmtruststore='
    ```

3.  Root the shell:

    ```bash
    adb root
    ```

4.  (Optional) Verify that there's no `uds_certs` file provisioned:

    ```bash
    adb shell ls -lZ /vvmtruststore/uds_certs
    ```

    Which outputs:

    ```bash
    ls: /vvmtruststore/uds_certs: No such file or directory
    ```

5.  Trigger `init` to launch the `sdv_uds_certs_provisioner_sample` `service`:

    ```bash
    adb shell start sdv_uds_certs_provisioner_sample
    ```

6.  Observe that the `uds_certs` file was created and has the expected SELinux
    label:

    ```bash
    adb shell ls -lZ /vvmtruststore/uds_certs
    ```

    Which outputs:

    ```bash
    -rw------- 1 system system u:object_r:uds_certs_file:s0  5 xxxx-xx-xx xx:xx /vvmtruststore/uds_certs
    ```

[sdv_uds_certs_provisioner_sample.te]: /device/google/sdv/sdv_base/sepolicy/samples/vendor/sdv_uds_certs_provisioner_sample.te
