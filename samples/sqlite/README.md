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

2.  Start the Rust SQLite sample Service Bundle

    ```bash
    adb shell sdv_service_bundle start local-vm:com.sdv.google.sample.sqlite.SQliteRustSampleServiceBundle/instance-1
    ```

3.  Observe the logs in logcat:

    ```bash
    adb logcat -s com_sdv_google_sample_sqlite_SQliteRustSampleServiceBundle_instance-1 -d
    ```

    Output:

    ```
    I com_sdv_google_sample_sqlite_SQliteRustSampleServiceBundle_instance-1: sqlite_rust_sample_service_bundle::sqlite_sample_service_bundle: Creating or opening database at "/data/service_bundle_data/com.sdv.google.sample.sqlite/SQliteRustSampleServiceBundle/sqlite.db"...
    I com_sdv_google_sample_sqlite_SQliteRustSampleServiceBundle_instance-1: sqlite_rust_sample_service_bundle::sqlite_sample_service_bundle: Users stored in the database: [User { id: 1, name: "Monsieur Durand" }, User { id: 2, name: "Erika Mustermann" }, User { id: 3, name: "John Doe" }]
    ```

4.  Start the C++ SQLite sample Service Bundle

    ```bash
    adb shell sdv_service_bundle start local-vm:com.sdv.google.sample.sqlite.SQliteCppSampleServiceBundle/instance-1
    ```

5.  Observe the logs in logcat:

    ```bash
    adb logcat -s com_sdv_google_sample_sqlite_SQliteCppSampleServiceBundle_instance-1 -d
    ```

    Output:

    ```
    I com_sdv_google_sample_sqlite_SQliteCppSampleServiceBundle_instance-1: SQLiteSampleServiceBundle - creating or opening database
    I com_sdv_google_sample_sqlite_SQliteCppSampleServiceBundle_instance-1: user ID: 1, user name: Monsieur Durand
    I com_sdv_google_sample_sqlite_SQliteCppSampleServiceBundle_instance-1: user ID: 2, user name: Erika Mustermann
    I com_sdv_google_sample_sqlite_SQliteCppSampleServiceBundle_instance-1: user ID: 3, user name: John Doe
    ```
