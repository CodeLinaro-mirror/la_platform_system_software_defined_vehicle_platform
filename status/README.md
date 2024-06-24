<!-- Copyright 2024 Google LLC -->

# SDV Error APIs

This repo provides the SDV Error APIs in the following languages:
* C: `ASDV_Status`;
* C++: `SdvStatus`, `SdvStatusOr`;
* Rust: `SdvStatus`, `SdvResult`.

The C APIs are ABI-stable; and the C++ and Rust APIs are ABI-unstable wrappers
of the C APIs.
