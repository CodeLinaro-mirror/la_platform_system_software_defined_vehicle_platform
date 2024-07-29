<!-- Copyright 2024 Google LLC -->

# SDV SQLite sample

A sample about using SQLite for storing data in Service Bundles implemented in
Rust and C++.

## Usage

1.  Restart `adbd` with root permissions, if you haven't already, to be able to
    use the `sdv_service_bundle` tool.

    ```bash
    adb root
    ```

2.  Launch the Rust SQLite sample Service Bundle

    ```bash
    adb shell sdv_service_bundle launch local-vm:com.sdv.google.sample.sqlite.SQliteRustSampleServiceBundle/instance-1
    ```

3.  Observe the logs in logcat:

    ```bash
    adb logcat -d | grep sqlite_rust
    ```

    Output:

    ```
    I sqlite_rust_sample_se..: Creating or opening database at /data/service_bundle_data/rust.sqlite.db...
    I sqlite_rust_sample_se..: Users stored in the database: [User { id: 1, name: "Monsieur Durand" }, User { id: 2, name: "Erika Mustermann" }, User { id: 3, name: "John Doe" }]
    ```

4.  Launch the C++ SQLite sample Service Bundle

    ```bash
    adb shell sdv_service_bundle launch local-vm:com.sdv.google.sample.sqlite.SQliteCppSampleServiceBundle/instance-1
    ```

5.  Observe the logs in logcat:

    ```bash
    adb logcat -d | grep lifecycle_service_bundle_runner
    ```

    Output:

    ```
    I lifecycle_service_bundle_runner: SQLiteSampleServiceBundle::constructor
    I lifecycle_service_bundle_runner: SQLiteSampleServiceBundle - creating or opening database
    I lifecycle_service_bundle_runner: user ID: 1, user name: Monsieur Durand
    I lifecycle_service_bundle_runner: user ID: 2, user name: Erika Mustermann
    I lifecycle_service_bundle_runner: user ID: 3, user name: John Doe
    ```
